//! A block reference's clip (AutoCAD's XCLIP): a spatial filter object reached
//! through the reference's extension dictionary, read into `InsertEntity::clip`.
//!
//! The one drawing of the vendored test data that holds a clip is read by the
//! library path (the default) and, with the `undwg-reader` feature, by `undwg`; the two readings were written
//! from different sources -- the library's own code and the Open Design
//! Specification -- and must agree on every field.

use uncad::model::{Entity, InsertClip};

const DRAWING: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../lib/libredwg/test/test-data/2013/gh44-error.dwg"
);

fn clips(db: &uncad::CadDatabase) -> Vec<(u64, InsertClip)> {
    db.entities
        .iter()
        .filter_map(|e| match e {
            Entity::Insert(i) => i.clip.clone().map(|c| (i.common.id.value(), c)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_library_path_reads_the_clip_of_a_block_reference() {
    let db = uncad::parse(DRAWING).expect("the vendored drawing reads");
    let found = clips(&db);
    assert_eq!(found.len(), 1, "one clipped reference in model space");
    let (_, c) = &found[0];
    assert_eq!(c.boundary.len(), 6);
    assert!(c.enabled);
    assert_eq!((c.front_distance, c.back_distance), (None, None));
    // the translation of the inverse placement is the fourth number of a row
    assert_eq!(c.inverse_insert_matrix[0], 1.0);
    assert!((c.inverse_insert_matrix[3] + 22606.351755).abs() < 1e-5);
}

#[cfg(feature = "undwg-reader")]
#[test]
fn the_two_readers_give_the_same_clip() {
    let bytes = std::fs::read(DRAWING).expect("the vendored drawing");
    let (a, _) = uncad::parse_dwg_with_reader(&bytes, uncad::DwgReader::LibreDwg).unwrap();
    let (b, _) = uncad::parse_dwg_with_reader(&bytes, uncad::DwgReader::Undwg).unwrap();
    assert_eq!(clips(&a), clips(&b));
    assert!(!clips(&a).is_empty());
}
