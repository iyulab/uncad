//! Safe DWG/DXF parsing into the shared [`uncad_model`] entity model: DWG
//! through `libredwg-sys`, DXF through `undxf`.
//!
//! Reading only -- this crate does not write DWG or DXF, and it does not
//! render: the shape is `DWG/DXF -> CadDatabase (entities + tables)`, and
//! from there `CadDatabase::to_json()` is the model's own, while SVG/PNG
//! rendering is the `iron-render-cad` crate's. This crate is one backend
//! that fills the model.

mod acis;
mod convert;
mod dynapi;
pub mod header;
mod table_convert;
mod text;
#[cfg(feature = "undwg-reader")]
mod undwg_reader;

use std::mem::MaybeUninit;
use std::path::Path;
use std::sync::Mutex;

// The model this crate fills lives in `uncad-model`; it is re-exported whole
// so `uncad::model::...` / `uncad::tables::...` keep naming the same types.
pub use uncad_model::{json, model, tables};
pub use uncad_model::{
    CadDatabase, Entity, HeaderVariables, JsonError, ReadDiagnostics, Tables, ToJsonOptions,
};

pub use header::{Header, Units};
/// The PDF reader's error and the limits a PDF read stays within (`unpdf-cad`).
pub use unpdf_cad::{ReadError as PdfReadError, ReadOptions as PdfReadOptions};

/// LibreDWG's C code has non-reentrant global state (the `loglevel` global
/// read and written throughout `decode.c`/`bits.c`, and likely more).
/// Calling into it concurrently reliably produced `STATUS_HEAP_CORRUPTION`
/// under `cargo test`'s parallel runner once two threads' read/convert/free
/// cycles overlapped. Sequential reuse across many calls is fine; concurrent
/// calls are what this lock closes off.
///
/// A DWG read through [`parse_bytes_with_header`] (which every other entry
/// point calls) is the only thing that touches the FFI boundary, and it
/// holds this lock for its whole duration, so callers never need to know
/// `libredwg-sys` exists, let alone serialize around it themselves. A DXF
/// read runs no C code and takes no lock.
static LIBREDWG_LOCK: Mutex<()> = Mutex::new(());

/// Names for the non-critical `DWG_ERROR` bits, in bit order (dwg.h).
const NON_CRITICAL_BIT_NAMES: [&str; 7] = [
    "WRONGCRC",
    "NOTYETSUPPORTED",
    "UNHANDLEDCLASS",
    "INVALIDTYPE",
    "INVALIDHANDLE",
    "INVALIDEED",
    "VALUEOUTOFBOUNDS",
];

/// Turns a LibreDWG read result that was below the critical threshold into
/// the model's [`ReadDiagnostics`]: one warning per set bit, by its dwg.h
/// name (`WRONGCRC`, `NOTYETSUPPORTED`, `UNHANDLEDCLASS`, `INVALIDTYPE`,
/// `INVALIDHANDLE`, `INVALIDEED`, `VALUEOUTOFBOUNDS`), in ascending bit
/// order so the same read always lists them the same way. A bit this crate
/// does not know the name of is listed as `BIT<n>`, never dropped.
///
/// The bits used to be discarded, so a file LibreDWG read while skipping
/// objects it could not decode was indistinguishable from a clean read.
pub fn read_diagnostics_from_libredwg_bits(bits: i32) -> ReadDiagnostics {
    let mut warnings = Vec::new();
    for bit in 0..31 {
        if bits & (1 << bit) != 0 {
            warnings.push(match NON_CRITICAL_BIT_NAMES.get(bit) {
                Some(name) => (*name).to_string(),
                None => format!("BIT{bit}"),
            });
        }
    }
    ReadDiagnostics { warnings }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum ParseError {
    /// LibreDWG's decoder returned a critical error code (>= DWG_ERR_CRITICAL,
    /// see dwg.h) for the bytes it was given.
    Critical(i32),
    /// The file could not be read from disk ([`parse`] only; [`parse_bytes`]
    /// never produces it).
    Io(std::io::Error),
    /// The DXF reader could not read the file: where, and why.
    Dxf(undxf::ReadError),
    /// The PDF reader could not read the file: why.
    Pdf(unpdf_cad::ReadError),
    /// `undwg` could not read the file (the `undwg-reader` feature).
    #[cfg(feature = "undwg-reader")]
    Undwg(undwg::DatabaseError),
    /// `UNCAD_DWG_READER` names a reader this build does not know (the
    /// `undwg-reader` feature).
    #[cfg(feature = "undwg-reader")]
    UnknownReader(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Critical(code) => write!(f, "LibreDWG critical read error (code {code})"),
            ParseError::Io(e) => write!(f, "cannot read the file: {e}"),
            ParseError::Dxf(e) => write!(f, "DXF could not be read: {e}"),
            ParseError::Pdf(e) => write!(f, "PDF could not be read: {e}"),
            #[cfg(feature = "undwg-reader")]
            ParseError::Undwg(e) => write!(f, "undwg could not read the DWG: {e}"),
            #[cfg(feature = "undwg-reader")]
            ParseError::UnknownReader(name) => write!(
                f,
                "UNCAD_DWG_READER={name:?} names no DWG reader (use \"libredwg\" or \"undwg\")"
            ),
        }
    }
}
impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ParseError::Io(e) => Some(e),
            ParseError::Dxf(e) => Some(e),
            ParseError::Pdf(e) => Some(e),
            #[cfg(feature = "undwg-reader")]
            ParseError::Undwg(e) => Some(e),
            ParseError::Critical(_) => None,
            #[cfg(feature = "undwg-reader")]
            ParseError::UnknownReader(_) => None,
        }
    }
}

/// The on-disk format of a drawing. [`parse`] picks it from the file
/// extension; [`parse_bytes`] takes it explicitly because bytes carry no
/// name. A binary DXF is [`Format::Dxf`] too: the DXF reader tells ASCII from
/// binary by the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Dwg,
    Dxf,
    /// A PDF: one page of it is read as paths and text (see [`parse_pdf_page`]).
    Pdf,
}

impl Format {
    /// `.dxf` (any case) is [`Format::Dxf`], `.pdf` is [`Format::Pdf`]; anything
    /// else is read as DWG, which is what [`parse`] has always done.
    pub fn from_path(path: impl AsRef<Path>) -> Format {
        let extension = path.as_ref().extension().and_then(|e| e.to_str());
        match extension {
            Some(e) if e.eq_ignore_ascii_case("dxf") => Format::Dxf,
            Some(e) if e.eq_ignore_ascii_case("pdf") => Format::Pdf,
            _ => Format::Dwg,
        }
    }
}

/// Groups an entity cannot be understood without, where this crate filled a
/// value instead of finding one.
///
/// Most absent groups have a reading -- a flag word that is not there means
/// no bit is set, an absent colour means ByLayer -- and those are silent
/// because there is nothing to report. An attribute's tag is the other
/// kind: it is how a consumer asks for the attribute and how a block
/// definition lines up with its references, so an attribute without one is
/// not an attribute named `""` but an entity nothing can place. Reporting
/// is not refusing: the entity is kept, and the reader says what it had to
/// make up.
///
/// Read off the finished model rather than threaded through the conversion:
/// the condition is a property of the value, and checking it in one place
/// keeps the two from drifting apart. It cannot tell a group that was
/// absent from one that was present and empty -- and neither can the
/// condition itself, which is why both read the same way here.
fn missing_required_groups(entities: &[Entity]) -> Vec<String> {
    fn walk(entities: &[Entity], out: &mut Vec<String>) {
        for entity in entities {
            let name = match entity {
                Entity::Attrib(a) if a.tag.is_empty() => "ATTRIB",
                Entity::Attdef(a) if a.tag.is_empty() => "ATTDEF",
                Entity::Insert(insert) => {
                    let owned: Vec<Entity> =
                        insert.attribs.iter().cloned().map(Entity::Attrib).collect();
                    walk(&owned, out);
                    continue;
                }
                _ => continue,
            };
            out.push(format!(
                "MISSING_REQUIRED_GROUP: {name} carries no tag (group 2); the entity is kept with an empty one"
            ));
        }
    }
    let mut out = Vec::new();
    walk(entities, &mut out);
    out
}

/// Parses a DWG or DXF file at `path` into a [`CadDatabase`] -- the same
/// model either way, with the format inferred from the `.dwg`/`.dxf`
/// extension (see [`Format::from_path`]). [`parse_with_header`] returns the
/// drawing's header variables beside it.
///
/// The file is read into memory here and decoded by [`parse_bytes`] rather
/// than handed to LibreDWG as a path: LibreDWG opens paths with `fopen()`,
/// which on Windows interprets the bytes in the process's ANSI code page and
/// so cannot open a path with, say, a Korean directory name. `std::fs::read`
/// has no such limit, and a file that cannot be read is [`ParseError::Io`].
///
/// A DWG is read by LibreDWG; a DXF, ASCII or binary, by `undxf`, a reader
/// of the DXF text itself -- the two fill the same model, and name an
/// entity by the same handle. See `docs/CAVEATS.md`.
pub fn parse(path: impl AsRef<Path>) -> Result<CadDatabase, ParseError> {
    parse_with_header(path).map(|(db, _)| db)
}

/// [`parse`], returning the drawing's [`Header`] -- version, codepage,
/// units, extents, the dimension variables -- beside the database.
///
/// The header is a type of this crate rather than part of the model, which
/// deliberately carries no header variables (see [`header`]); it is read in
/// the same pass, from the same decoded drawing, so asking for it costs no
/// second decode.
pub fn parse_with_header(path: impl AsRef<Path>) -> Result<(CadDatabase, Header), ParseError> {
    let path = path.as_ref();
    let format = Format::from_path(path);
    let bytes = std::fs::read(path).map_err(ParseError::Io)?;
    parse_bytes_with_header(&bytes, format)
}

/// Parses a drawing already held in memory. This is what [`parse`] calls
/// after reading the file; it is public for callers that receive drawings
/// over the network or from an archive and never have a path.
pub fn parse_bytes(bytes: &[u8], format: Format) -> Result<CadDatabase, ParseError> {
    parse_bytes_with_header(bytes, format).map(|(db, _)| db)
}

/// [`parse_bytes`], returning the drawing's [`Header`] beside the database
/// -- see [`parse_with_header`].
pub fn parse_bytes_with_header(
    bytes: &[u8],
    format: Format,
) -> Result<(CadDatabase, Header), ParseError> {
    match format {
        Format::Dwg => parse_dwg(bytes),
        Format::Dxf => parse_dxf(bytes),
        Format::Pdf => parse_pdf(bytes, 1, PdfReadOptions::default()),
    }
}

/// Parses page `page` (1-based) of a PDF held in memory: its paths as `LINE`
/// and `SPLINE` entities and its text as `TEXT` entities, with the facts of
/// every page -- what kind of page it is, how much text is unknown -- in the
/// drawing's diagnostics as `PDF_PAGE` lines (see `unpdf-cad`). The command line
/// names a page as `file.pdf#page=N`.
pub fn parse_pdf_page(bytes: &[u8], page: usize) -> Result<CadDatabase, ParseError> {
    parse_pdf_page_with(bytes, page, PdfReadOptions::default())
}

/// [`parse_pdf_page`] within the limits `options` sets: a page past them is
/// [`ParseError::Pdf`] naming the limit, and a caller with the memory for a
/// larger page raises it.
pub fn parse_pdf_page_with(
    bytes: &[u8],
    page: usize,
    options: PdfReadOptions,
) -> Result<CadDatabase, ParseError> {
    parse_pdf(bytes, page, options).map(|(db, _)| db)
}

/// A PDF page, through `unpdf-cad`: no C code, so no lock.
fn parse_pdf(
    bytes: &[u8],
    page: usize,
    options: PdfReadOptions,
) -> Result<(CadDatabase, Header), ParseError> {
    let reading = unpdf_cad::read_with(bytes, page, options).map_err(ParseError::Pdf)?;
    Ok((reading.drawing, header::from_pdf()))
}

/// A DXF, through `undxf`: no C code, so no lock -- DXF reads run in
/// parallel.
fn parse_dxf(bytes: &[u8]) -> Result<(CadDatabase, Header), ParseError> {
    let (db, stated) = undxf::read_bytes_with_header(bytes).map_err(ParseError::Dxf)?;
    let header = header::from_dxf(&stated, &db.tables);
    Ok((db, header))
}

/// Which reader reads a DWG (the `undwg-reader` feature). A build without the
/// feature has one reader, LibreDWG.
#[cfg(feature = "undwg-reader")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DwgReader {
    /// LibreDWG: what every build does by default.
    LibreDwg,
    /// `undwg`, a reader written from the public file specification.
    Undwg,
}

#[cfg(feature = "undwg-reader")]
impl DwgReader {
    /// The reader `UNCAD_DWG_READER` names: `libredwg` (also when it is unset
    /// or empty) or `undwg`; any other value is [`ParseError::UnknownReader`],
    /// never a quiet fall back.
    pub fn from_env() -> Result<DwgReader, ParseError> {
        match std::env::var("UNCAD_DWG_READER") {
            Ok(name) => match name.as_str() {
                "" | "libredwg" => Ok(DwgReader::LibreDwg),
                "undwg" => Ok(DwgReader::Undwg),
                _ => Err(ParseError::UnknownReader(name)),
            },
            Err(std::env::VarError::NotPresent) => Ok(DwgReader::LibreDwg),
            Err(std::env::VarError::NotUnicode(name)) => Err(ParseError::UnknownReader(
                name.to_string_lossy().into_owned(),
            )),
        }
    }
}

/// Reads the DWG in `bytes` with the reader asked for, ignoring
/// `UNCAD_DWG_READER` (the `undwg-reader` feature).
#[cfg(feature = "undwg-reader")]
pub fn parse_dwg_with_reader(
    bytes: &[u8],
    reader: DwgReader,
) -> Result<(CadDatabase, Header), ParseError> {
    match reader {
        DwgReader::Undwg => undwg_reader::parse(bytes),
        _ => parse_dwg_libredwg(bytes),
    }
}

fn parse_dwg(bytes: &[u8]) -> Result<(CadDatabase, Header), ParseError> {
    #[cfg(feature = "undwg-reader")]
    if DwgReader::from_env()? == DwgReader::Undwg {
        return undwg_reader::parse(bytes);
    }
    parse_dwg_libredwg(bytes)
}

/// A DWG, through LibreDWG.
fn parse_dwg_libredwg(bytes: &[u8]) -> Result<(CadDatabase, Header), ParseError> {
    // See LIBREDWG_LOCK: the whole read/convert/free cycle must run without
    // another thread's LibreDWG call interleaved. Recovering from a poisoned
    // lock rather than propagating the poison is deliberate -- a panic here
    // would be a bug in this crate's own conversion code, not evidence that
    // the C library's global state is corrupted, so bricking every future
    // parse() over one panic would be the worse trade.
    let _guard = LIBREDWG_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    // SAFETY: Dwg_Data is bound as an opaque, correctly-sized byte blob (see
    // libredwg-sys's build.rs); the reader expects a zero-initialized
    // instance -- an uninitialized one aborts with
    // STATUS_STACK_BUFFER_OVERRUN (garbage in dwg.opts feeding the runtime
    // loglevel global). Boxed so the C side fills it in place at a stable
    // heap address; it lives only until the conversion walks below have
    // copied out everything this crate exposes.
    let mut dwg: Box<libredwg_sys::Dwg_Data> =
        Box::new(unsafe { MaybeUninit::zeroed().assume_init() });

    // SAFETY: `bytes` is a live slice for the duration of the call and the
    // shim only reads it (it copies it into its own Bit_Chain); `dwg` is a
    // valid zeroed Dwg_Data it fills in place.
    let error =
        unsafe { libredwg_sys::uncad_dwg_read_bytes(bytes.as_ptr(), bytes.len(), dwg.as_mut()) };
    // Cast the constant, not `error`: the DWG_ERROR enum constants' width is
    // whatever bindgen inferred for the target (u32 on Linux, i32 on MSVC --
    // see convert.rs's DWG_OBJECT_TYPE comment), while `error` itself comes
    // from a plain `int` C return type and is stable. Casting this way keeps
    // ParseError::Critical's public i32 stable too. clippy sees a no-op cast
    // on MSVC; on Linux removing it fails the build.
    #[allow(clippy::unnecessary_cast)]
    if error >= libredwg_sys::DWG_ERROR_DWG_ERR_CLASSESNOTFOUND as i32 {
        unsafe { libredwg_sys::dwg_free(dwg.as_mut()) };
        return Err(ParseError::Critical(error));
    }

    // Below the critical threshold the bits still mean something (an
    // UNHANDLEDCLASS read may be missing objects); they travel with the
    // result instead of being dropped here.
    let mut read_diagnostics = read_diagnostics_from_libredwg_bits(error);

    // Every string the walks below read goes through this decoder: it knows
    // how this drawing's strings sit in LibreDWG's memory, and what could
    // not be decoded is reported, never dropped.
    let text = unsafe { text::TextDecoder::new(dwg.as_mut()) };

    // Walks over the live C structure, none of which mutates it.
    // Everything the returned value exposes is an owned Rust copy by the end.
    let entities = unsafe { convert::convert_entities(dwg.as_mut(), &text) };
    let tables = unsafe { table_convert::convert_tables(dwg.as_mut(), &text) };
    // SAFETY: the shims read file-header fields of a live Dwg_Data.
    let layout = header::DwgLayout {
        version: unsafe { libredwg_sys::uncad_dwg_from_version(dwg.as_mut()) },
        numheader_vars: unsafe { libredwg_sys::uncad_dwg_numheader_vars(dwg.as_mut()) },
        template_read: unsafe { libredwg_sys::uncad_dwg_template_read(dwg.as_mut()) } != 0,
    };
    let header =
        unsafe { header::read_header(dwg.as_mut(), &text, header::dwg_magic(bytes), &layout) };

    read_diagnostics.warnings.extend(text.into_warnings());
    read_diagnostics
        .warnings
        .extend(missing_required_groups(&entities));

    // Nothing needs LibreDWG's structure past this point: this crate has no
    // write path, and the model above is what every export reads. Freeing it
    // here, still under the lock, is what keeps CadDatabase a plain value (no
    // Drop, no C memory, Send + Sync by construction).
    unsafe { libredwg_sys::dwg_free(dwg.as_mut()) };

    Ok((
        CadDatabase {
            entities,
            tables,
            header: HeaderVariables {
                insunits: header.insunits,
                fingerprintguid: header.fingerprintguid.clone(),
                versionguid: header.versionguid.clone(),
                pdmode: header.pdmode,
                pdsize: header.pdsize,
            },
            read_diagnostics,
        },
        header,
    ))
}

#[cfg(test)]
mod missing_required_groups_tests {
    use super::missing_required_groups;
    use uncad_model::model::{
        AttribEntity, Confidence, Entity, EntityCommon, EntityId, Origin, Point2D, Ref,
    };

    /// No DWG is known to make this fire, so the wording is pinned on the
    /// function itself: it must be the DXF reader's, word for word.
    #[test]
    fn an_untagged_attribute_is_reported_in_the_other_readers_words() {
        let untagged = Entity::Attrib(AttribEntity {
            common: EntityCommon {
                id: EntityId::new(0x41),
                origin: Origin::Vector,
                confidence: Confidence::High,
                source_handle: Ref::Resolved("41".to_string()),
                layer: Ref::Resolved("0".to_string()),
                color_index: 256,
                true_color: None,
                invisible: false,
                linetype: uncad_model::model::EntityLinetype::ByLayer,
                linetype_scale: 1.0,
                lineweight: Some(-1),
                transparency: Some(0),
            },
            start_point: Point2D::default(),
            text_height: 1.0,
            tag: String::new(),
            text: "X".to_string(),
            rotation: 0.0,
            flags: Default::default(),
            horizontal_justification: Default::default(),
            vertical_justification: Default::default(),
            alignment_point: None,
            width_factor: 1.0,
            oblique_angle: 0.0,
            style_name: uncad_model::Ref::Absent,
            elevation: 0.0,
            extrusion: uncad_model::Point3D {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        });
        assert_eq!(
            missing_required_groups(&[untagged]),
            ["MISSING_REQUIRED_GROUP: ATTRIB carries no tag (group 2); the entity is kept with an empty one"]
        );
    }
}
