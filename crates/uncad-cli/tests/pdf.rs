//! A PDF page read through the verbs: `file.pdf` is page 1, `file.pdf#page=N` is page N (the fragment
//! RFC 8118 defines for a PDF). The file is written by the test, byte for byte the same every run.

use serde_json::Value;
use std::process::{Command, Output};

const EXE: &str = env!("CARGO_BIN_EXE_uncad");

fn run(args: &[&str]) -> Output {
    Command::new(EXE)
        .args(args)
        .output()
        .expect("the test binary should be runnable")
}

/// A two-page PDF: page 1 has one stroked line, page 2 has two.
fn two_pages() -> Vec<u8> {
    let objects: Vec<(u32, Vec<u8>)> = vec![
        (1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()),
        (
            2,
            b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".to_vec(),
        ),
        (
            3,
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents 5 0 R >>".to_vec(),
        ),
        (
            4,
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 150] /Contents 6 0 R >>".to_vec(),
        ),
        (5, stream(b"1 w 10 10 m 90 90 l S")),
        (6, stream(b"1 w 10 10 m 90 90 l S 20 20 m 120 20 l S")),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = [0usize; 7];
    for (id, body) in &objects {
        offsets[*id as usize] = out.len();
        out.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(b"xref\n0 7\n0000000000 65535 f \n");
    for at in &offsets[1..] {
        out.extend_from_slice(format!("{at:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size 7 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
    );
    out
}

fn stream(data: &[u8]) -> Vec<u8> {
    let mut body = format!("<< /Length {} >>\nstream\n", data.len()).into_bytes();
    body.extend_from_slice(data);
    body.extend_from_slice(b"\nendstream");
    body
}

fn summary(input: &str) -> Value {
    let out = run(&["summarize", input]);
    assert!(
        out.status.success(),
        "{input}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("the answer is JSON")
}

fn count_of_lines(v: &Value) -> u64 {
    v["entity_count"].as_u64().expect("an entity count")
}

#[test]
fn a_pdf_is_read_as_its_first_page_and_a_page_fragment_names_another() {
    let path = std::env::temp_dir().join(format!("uncad-cli-pdf-{}.pdf", std::process::id()));
    std::fs::write(&path, two_pages()).unwrap();
    let file = path.to_str().unwrap();

    assert_eq!(
        count_of_lines(&summary(file)),
        1,
        "the first page has one line"
    );
    assert_eq!(count_of_lines(&summary(&format!("{file}#page=1"))), 1);
    assert_eq!(
        count_of_lines(&summary(&format!("{file}#page=2"))),
        2,
        "the second page has two"
    );

    // Every page's facts ride on the answer, whichever page was read.
    let warnings: Vec<String> = summary(file)["warnings"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|w| w.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    assert!(
        warnings.iter().any(|w| w.starts_with("PDF_PAGES: 2")),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.starts_with("PDF_PAGE 2: kind=vector")),
        "{warnings:?}"
    );

    // A page the file does not have is an error that says so -- and the file, which is a valid PDF, is not
    // called into question.
    let out = run(&["summarize", &format!("{file}#page=3")]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("page 3"), "{stderr}");
    assert!(!stderr.contains("is it a valid PDF"), "{stderr}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn the_facts_of_the_pages_are_not_reported_as_problems_but_a_caution_is() {
    let path = std::env::temp_dir().join(format!("uncad-cli-pdf-facts-{}.pdf", std::process::id()));
    std::fs::write(&path, two_pages()).unwrap();
    let out = run(&["summarize", path.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success());
    assert!(
        !stderr.contains("non-fatal"),
        "the page facts are not problems: {stderr}"
    );
    // The facts are still in the answer.
    assert!(String::from_utf8_lossy(&out.stdout).contains("PDF_PAGE 1: kind=vector"));
    let _ = std::fs::remove_file(path);

    // A file with optional content is a caution, and it is said as one.
    let mut with_layers = two_pages();
    let text = String::from_utf8_lossy(&with_layers).replace(
        "/Type /Catalog /Pages 2 0 R",
        "/Type /Catalog /Pages 2 0 R /OCProperties << /OCGs [] >>",
    );
    with_layers = text.into_bytes();
    let path =
        std::env::temp_dir().join(format!("uncad-cli-pdf-layers-{}.pdf", std::process::id()));
    std::fs::write(&path, with_layers).unwrap();
    let out = run(&["summarize", path.to_str().unwrap()]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(stderr.contains("PDF_OPTIONAL_CONTENT"), "{stderr}");
    let _ = std::fs::remove_file(path);
}
