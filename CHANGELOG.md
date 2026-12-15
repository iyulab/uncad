# Changelog

Notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versioning follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.21.0] - 2026-12-15

### Added

- `parse_pdf_page_with(bytes, page, PdfReadOptions)`: a PDF page within limits the caller sets (pages in the file,
  entities on the page); `PdfReadOptions` and `PdfReadError` are the PDF reader's own, re-exported.

### Changed

- The vendored LibreDWG is updated to upstream commit `15eea79ba` (2026-12-14; 21 commits after `0a3b155a0`): among
  them the BLOCKPOLARPARAMETER distance/angle names and value sets, the BLOCKS entity-link fixup, the R11/R12
  POLYLINE/VERTEX lookahead and paper-space rules, the embedded MTEXT context of MTEXTATTRIBUTEOBJECTCONTEXTDATA, and
  the nearest ACI of a true color stored without an index. The local patch applies unchanged. The corpus gained five
  R2018 DXFs of dimension context data; every one reads.
- A PDF page past a read limit is an error that names the limit and the count (`unpdf-cad`'s `TooManyPages` and
  `PageTooLarge`, in place of `TooLarge`), and lines, curves and text read from a PDF carry the colour the file
  paints them with (`true_color`).

- Built on `unpdf-cad` 0.2.0.

### Fixed

- The command line asks whether the input is a valid PDF only when the PDF reader could not parse it, not when the
  file names its own trouble (encrypted, no such page, past a read limit).

## [0.20.0] - 2026-12-14

### Changed

- The vendored LibreDWG is updated to upstream `0a3b155a0` (from `b2a8b7ff`). Every text the library holds is now a
  string that carries its own code page, so each one is decoded in the code page it states rather than the drawing's;
  a string the library already holds as UTF-8 is taken as UTF-8. The vendored set is the library's 30 compilation
  units (six new: `acds.c`, `downconvert.c`, `encode_acds.c`, `encode_r2007.c`, `mman.c`, `plugin.c`) plus a
  `version.c` stand-in for the one upstream generates at configure time.
- The release names in `Header::version` follow the library's new table: a Release 1.4 drawing (`AC1.40`) is
  `r1.40` (was `r1.4`), a Release 2.0 drawing (`AC1.50`) is `r2.0b` (was `r2.0`), and a Release 2.20 drawing
  (`AC2.20`) is named `r2.20`.
- What the update reads differently, on the vendored test drawings: 31 drawings read with fewer non-fatal problems
  (VALUEOUTOFBOUNDS on 18 fewer, UNHANDLEDCLASS on 14 fewer); an extruded surface is named `EXTRUDEDSURFACE` instead of
  `UNKNOWN_ENT`; the blocks of a Release 11 drawing whose entities were not read before hold them (`r11/ACEB10.dwg`,
  2,007 entities in 35 block records).
- Fields the library renamed are read under their new names, and readings the library changed are kept as they were:
  an IMAGE's and a WIPEOUT's insertion point (now `origin`), and the alignment point of a justified TEXT, ATTRIB or
  ATTDEF from R2000 on that leaves it out, which stays the origin (the library now fills it with the insertion point).
  A lookup of a field the library does not have trips a debug assertion instead of reading as absent.
- The local patch to `src/acds.spec` is retired: the library now hands each ACIS body to its entity itself. One local
  patch remains (`src/common.c`).

### Security

- The library update brings upstream's hardening of the decoder against malformed input, among them bounds checks
  in the R2007 decompressor (a literal length summed past the remaining input could make the copies write before
  the output buffer on 32-bit targets; a 2- or 3-byte compressed stream was read past its end) and in the reading of
  extended entity data from truncated objects.

## [0.19.0] - 2026-12-13

### Added

- A PDF page is read as a drawing, through `unpdf-cad`: its paths become `LINE` and `SPLINE` entities and its text
  `TEXT` entities, in points with y up. `Format::Pdf` (`.pdf`), `parse_pdf_page(bytes, page)`, and on the command line
  `file.pdf` (page 1) or `file.pdf#page=N` (the fragment RFC 8118 defines) for every verb. The facts of every page --
  what kind of page it is (vector, image with a text layer, image, empty), how many glyphs are visible, hidden or whose
  character the font does not name -- ride in the drawing's diagnostics as `PDF_PAGES` / `PDF_PAGE` lines, so the
  `summarize` answer carries them in `warnings`. The minimum supported Rust version is 1.92, the PDF interpreter's.
- A block reference's clip (AutoCAD's XCLIP) is read into `InsertEntity::clip` on the library path, for DWG and
  DXF alike: the boundary, the boundary plane, whether the clip is applied, the front and back plane distances and
  the filter's two matrices, found through the reference's extension dictionary (`ACAD_FILTER`, then `SPATIAL`).  The
  `undwg-reader` path reads the same clip; on the one drawing of the vendored test data that holds one the two
  readers give identical values. A clip whose fields cannot be read leaves the reference unclipped. Needs the
  `uncad-model` release that adds `InsertEntity::clip`.
- `InsertClip::inverted` is filled by the `undwg-reader` path (a yes or a no: the filter's roundtrip record is read); the library path leaves
  it `None` (not known) -- it does not read that record. Needs the `uncad-model` release that adds the field.

- The `notice` verb (`uncad notice <before> <after> --balloons <json|@file.json> -o <out.svg>`, and the `notice`
  MCP tool): the difference between two drawings and numbered balloons on one picture, over the first drawing --
  the changes as `redline` draws them and the balloons as `balloon` draws them, in two colors. The balloons point
  at entities of the second drawing and stand by the place the change layer draws them. The answer is the
  renderer's own: `marked` and `not_marked` for the changes, `placed` and `not_placed` for the balloons, the colors
  of both layers with the original's colors too close to each, and the view. It writes an SVG (never over an
  existing file); `--proposal-color`, `--color`, `--size`, `--frame`, `--paper`, `--stroke` and the comparison
  options of `diff` apply. The same drawings and balloons give the same bytes.
- The `crop` verb (`uncad crop`, and the `crop` MCP tool): one rectangle of a drawing as a picture and as the
  entities in it, in one answer. The picture (a PNG, or an SVG; never over an existing file) is the drawing as it
  renders alone, framed on exactly the `window` given, with no margin. The answer says the picture's pixels
  (`picture`: size, `px_per_unit` and the world point of its top-left corner, so pixel `(px, py)` is the world point
  `(left + px / px_per_unit, top - py / px_per_unit)`), the `view_box` and `origin`, the entities that cross the
  window listed as `summarize` lists a selection (`entities`, at most `limit`, with their `total`), and what the
  picture left out (`unsupported_types`, `hidden`). A window that crosses no entity, or a `fit` outside 1 to
  8192 pixels, is refused with the reason rather than changed quietly. The same drawing, window and `fit` give the
  same bytes.

### Changed

- **Output change:** the SVG and PNG pictures the verbs write are drawn by `iron-render-cad` 0.17.0, so they change
  with its output: a block reference clipped to a boundary is cut to it where the renderer applies the clip, a
  multiple insert whose reader carries its grid draws its block in every cell, and on the light paper a pen color
  with less than 3:1 contrast against white is drawn darker, its hue kept. The library path converts an `INSERT` as
  one placement (`InsertEntity::array` is `None`).
- Needs the `uncad-model`, `undxf`, `iron-scout-cad`, `iron-render-cad` and `iron-pack-cad` releases that read and draw
  the grid of a multiple insert.

- Built on `iron-diff-cad` 0.15.0, `iron-hand-cad` 0.13.0, `iron-pack-cad` 0.16.0, `iron-render-cad` 0.17.0, `iron-scout-cad` 0.17.0, `uncad-model` 0.13.0, `undwg` 0.3.0, `undxf` 0.12.0 and `unpdf-cad` 0.1.0.

### Security

- Requires `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659), `serde` 1.0.230
  (1.0.229 is yanked) and `rmcp` 3.9.0 (RUSTSEC-2026-0462).

## [0.18.0] - 2026-11-06

### Added

- The `undwg-reader` feature (off by default; `uncad-cli` forwards it): a DWG can be read by `undwg`, a reader
  written from the public file specification in safe Rust, instead of LibreDWG. `UNCAD_DWG_READER=undwg` selects it
  for a process (`libredwg`, or the variable unset or empty, keeps the default; any other value is
  `ParseError::UnknownReader`, never a quiet fall back), and `DwgReader` with `parse_dwg_with_reader` selects it for
  one call. The model and the header come out of the same types, and the header agrees field by field on every drawing both
  readers read except `codepage_name` (given only for the code pages `undwg` knows) and `measurement` (`undwg` states it
  for the R2004 and R2018 files whose template LibreDWG does not read); the versions older than R2000 are an error
  that names the version. A build without the feature reads exactly as before.

### Changed

- The vendored LibreDWG is updated to upstream commit `b2a8b7ff` (2026-11-05; 10 commits after
  `5bdce514`). All ten are fixes: one stops a buffer from doubling without end when a UTF-8 string
  is cut short (in the bit-level helpers), and the rest release memory on early exits or add missing
  null checks in the encoder, the JSON reader and the DXF reader, none of which a reader path of this
  crate calls. The two local patches apply to it unchanged, and the twin comparison and the corpus
  sweep give the same answers.

- Built on `undwg` 0.2.0.

## [0.17.0] - 2026-11-05

### Added

- `coincident-ends` (and the `coincident_ends` MCP tool, read-only): given the end of a line, an arc or a
  polyline (`--id`, `--anchor start|end|vertex:N`), the other ends of the model space within a join gap
  (`--join-gap-um`) of it, each with the field path `set` writes it through, its position, and whether a
  straight move of the asked end can carry it along. It moves nothing; the move is `set` once per end.

### Changed

- **Breaking:** entity IDs are decimal strings everywhere they appear -- in the model JSON and the answers
  of every verb (`"id": "812"`, not a number), and in the arguments that take one: `--id` on the command
  line is unchanged (it is text), but the MCP tools' `id` argument and a balloon's `target.entity` are now
  strings (schema `type: string`) and a number is refused. An ID is an opaque token; as a JSON number a
  64-bit value does not survive a client whose numbers are doubles (the IDs of entities a file gives no
  handle start at 2^63). Built on `uncad-model`'s change of the same date.
- The vendored LibreDWG is updated to upstream commit `5bdce514` (2026-11-04; 28 commits after
  `93e2d87b`, which was 16 after `a13dbe0b`, which was 2026-11-03 and 28 after `86cc68d2`, the first
  27 as landed on upstream's master). The decoder now keeps the trailing entity bytes of an R11/R12 drawing, reads the
  ATTRIB/SEQEND of a block, and numbers a pre-R13 drawing's anonymous blocks from the drawing's own
  BLOCK entities; the DXF writer no longer splits a UTF-8 sequence across chunks of a long string.
  Since `86e04c74`: the V4 geometry transform switches on the fixed type, maps shared elevations
  once and skips subentities and block-definition members; a DXF read keeps a LTYPE's dash text; a
  variable-type object is dispatched only by a class of its own type; the field offsets of
  `ASSOCASMBODYACTIONPARAM` line up with the 3DSOLID helpers called on it (an invalid free); and the
  JSON/DXF input paths keep every count equal to the array it counts. The two local patches apply
  to it unchanged, and the twin comparison and the corpus sweep give the same answers. The last
  commit makes the DXF writer emit an empty chunk, not a run of zero bytes, for a binary field with
  no payload (GHSA-fxmw-mp89-7g88); no reader path of this crate calls the writer. Since
  `a13dbe0b`: the decoder accepts extended entity data of exactly 256 bytes and reads Inventor
  block references as insertions, the object-handle seed scans every object for the highest handle,
  and the API no longer drops the last vertex of an R13-R2000 2D/3D polyline; the rest is the DXF
  writer and the geometry helpers (bulge arcs), which no reader path of this crate calls. The two
  local patches apply to it unchanged, and the twin comparison and the corpus sweep give the same
  answers. Since `93e2d87b`: the decoder resynchronizes the object map after a failed modular-char
  read, skips an owned entity it cannot resolve instead of ending the layout there, treats a missing
  pre-R13 table sentinel as a warning, and stores TU strings only for a drawing that holds them as
  such; the reference-adding path loses three quadratic costs. The rest is the DXF reader and writer,
  a fuzz target, the SVG program, and spline helpers in the geometry module (evaluation, fit-point
  interpolation, Bezier conversion) -- none of which a reader path of this crate calls. A fit-point
  spline read from a DWG still carries no control points (they are not stored in the record). The
  two local patches apply to it unchanged, and the twin comparison and the corpus sweep give the same
  answers.

- Built on `iron-diff-cad` 0.14.0, `iron-hand-cad` 0.12.0, `iron-pack-cad` 0.15.0, `iron-render-cad` 0.16.0, `iron-scout-cad` 0.16.0, `uncad-model` 0.12.0 and `undxf` 0.11.0.

### Fixed

- A pre-R13 drawing's anonymous block (`*D`, `*X`, ...) is named by its block-table index, as before
  the vendored decoder began numbering such blocks itself. The index was appended to the decoder's
  number, so a dimension's block read as `*D12` where the drawing's DXF export writes `*D2`.

## [0.16.0] - 2026-11-02

### Added

- `summarize` takes `omit` (`--omit signature`, or `"omit": ["signature"]` over MCP), leaving the shape signature
  out of the answer -- the largest part of it for a drawing with many views. The answer names what was
  left out in `omitted`; by default nothing is left out.
- `summarize` carries what `iron-scout-cad` 0.15.0 adds to a summary: each linear dimension's `value` (its
  nominal value, the length it measures in millimetres, a count and a tolerance written in its text, and what
  was not read) and `contour_totals` (which outlines of the model space close, at the signature's join gap).
  The verb's description names them.
- A dimension style in a DWG carries `DIMGAP`, the gap between a dimension's text and its dimension line;
  a negative value draws the text in a box, as a basic dimension is drawn. It reads the same as its DXF
  twin states it across the corpus's style pairs.
- A table in a DWG up to R2007 carries its rows, columns, row heights, column widths and cells (each
  cell's kind, text, span, and whether another cell's span covers it), where it was read without
  them. For R2000 and R2004 the corpus's one table reads cell for cell as its DXF twin states it. An
  R2007 table with a cell that holds a value but yields no text is not read (`grid` stays `None`, with a
  `TABLE_CELL_TEXT` warning counting the cells), as is any table from R2010, whose entity states no
  rows or columns. A DWG table's `flow` stays `None`.

### Changed

- The vendored LibreDWG is updated to upstream commit `3e5f216b` (2026-10-30; fourteen commits after
  `33bfac15`). It now decodes the TABLE entity in a normal build, so a table in a DWG is read as an
  `ACAD_TABLE` -- its insertion point, placement and cached block -- and drawn through that block,
  where it used to arrive as an `UNKNOWN` entity that was not drawn. The same refresh fixes a heap
  overflow in the backend's trace logging of field names, and corrects the fraction of a day it
  derives from a time's milliseconds (display values only; no DWG bytes and nothing in the model
  change). It also sizes each extended-entity-data item to the item rather than to what is left of the
  whole block, so an object carrying many small items no longer needs memory that grows with the
  square of their number, and reads the dimension-association object as a stable class. The local
  patches are rebased onto it.
- The vendored LibreDWG is updated again, to upstream commit `7fdd73f3` (2026-10-29; two commits after
  `3e5f216b`). Upstream now carries three reads this crate had patched locally -- an R2004+ entity's
  true colour before its transparency, an R13/R14 entity's linetype flags, and an R2010+ ATTRIB's
  text style -- so those patches are retired and two remain (the time-conversion clamp and the ACIS
  body routing). The same refresh reads an R2018 multi-line attribute's text, an R2010+ attribute's
  style handle in its own place, an MTEXT background fill that is only a text frame, and a layer's
  off state from both its bit and a negative colour in R13/R14. The regressions for the retired
  patches stay and now guard upstream's code.
- The vendored LibreDWG is updated once more, to upstream commit `a8357582` (2026-10-31; five commits
  after `7fdd73f3`). Freeing a TABLE or TABLECONTENT object now releases the memory two of their
  fields held, and a table's cell array is freed only when it holds a plausible allocation, where it
  was never freed before; a table's cell count is sized like its dynamic-API field; and the encoder
  restores the data type of a table cell value. What this crate reads from a DWG does not change --
  the corpus sweep, the twin comparison and the table reads give the same answers -- and the two
  local patches apply to it unchanged.
- The vendored LibreDWG is updated to upstream commit `86cc68d2` (2026-11-01; four commits after
  `a8357582`). The decoder now rejects an OLE frame object (`OLEFRAME`, `OLE2FRAME`) whose declared
  data size exceeds the size of the file's data, treating the payload as empty instead of letting
  the length drive a multi-gigabyte allocation (GHSA-37mv-q3xr-pjjc). The refresh also carries
  encoder-only fixes and changes to files this crate does not build. What this crate reads from a
  DWG does not change, and the two local patches apply to it unchanged.
- The dependency lock moves `tokio` to 1.54.1 (RUSTSEC-2026-0386 affects the earlier version), `rmcp` to 3.8.0
  and `acadrust` to 0.6.8; the renderer's `resvg` is 0.49.

- Built on `iron-diff-cad` 0.13.0, `iron-hand-cad` 0.11.0, `iron-pack-cad` 0.14.0, `iron-render-cad` 0.15.0, `iron-scout-cad` 0.15.0, `uncad-model` 0.11.0 and `undxf` 0.10.0.

## [0.15.0] - 2026-10-30

### Added

- `uncad balloon <input> --balloons <json|@file.json> -o <out.svg>` (and the MCP verb `balloon`)
  draws numbered balloons on top of a drawing: the drawing as it renders alone, and over it a circle
  holding each label the caller gives, joined by a leader to the entity or point it numbers. The
  answer is the renderer's own result: every balloon drawn (`placed`, with `crowded` when no free
  spot was found) and every one that could not be (`not_placed`, with the reason), the view box,
  origin and stroke width, and the balloons' color with the original's colors too close to it.
  `--color`, `--size` (the circle's diameter in drawing units) and `--space` choose the color, size
  and space. A balloon list is refused, naming the entry, when it holds more than 1000 balloons, a
  label of 0 or more than 64 characters, or a target that is not exactly one of `entity` and
  `point`. The file is never written over an existing one.
- On the command line, a JSON option (`--balloons`, `--value`) reads its JSON from a file when
  given as `@file.json`.

### Changed

- The vendored LibreDWG is updated to upstream commit `33bfac15` (2026-10-29; thirteen commits after
  `6f3f82b9`). A colour read from a drawing now keeps the palette index the file supplied when it is
  usable, instead of deriving it again from the RGB value. The layout of the proxy entity and proxy
  object records follows the published file specification: the stream carries no proxy identifier,
  so it is taken from the object's own type code. Upstream also fixes memory leaks in the
  section-information, block-scale-action, association-data and second-schema-data paths, and two
  use-after-free defects in its DXF reader, which this crate links but does not call.
- The `libredwg-sys` crate description names the four local patches that remain on the vendored sources.
- Built on `iron-diff-cad` 0.12.0, `iron-hand-cad` 0.10.0, `iron-pack-cad` 0.13.0, `iron-render-cad` 0.14.0, `iron-scout-cad` 0.14.0, `uncad-model` 0.10.0 and `undxf` 0.9.0.

## [0.14.3] - 2026-10-30

### Changed

- The vendored LibreDWG is updated to upstream commit `6f3f82b9` (2026-10-29; twenty-nine commits
  after `4fa78a09`). The DWG decoder finishes the 64-bit arithmetic begun in 0.14.2: the R2004
  section page bounds checks, the section address and the element-count products of its vector
  checks no longer wrap in 32 bit, so crafted values cannot pass a size check and send a copy
  past the end of the buffer (GHSA-rhh7-9m95-rh87, GHSA-fv59-9w8h-6p5x, GHSA-6xx6-g44h-929j). The
  decoder also names a pre-R13 dimension after the
  subtype it decodes as, which makes the local patch that did so unnecessary: it is removed.
  Further changes are in the table, object and association specifications.

## [0.14.2] - 2026-10-28

### Changed

- The vendored LibreDWG is updated to upstream commit `4fa78a09` (2026-10-27; sixteen commits
  after `a8ccb1f3`). Most of them harden the readers against malformed input: the DWG decoder
  checks R2004 section addresses and copy-size sums without 32-bit truncation, the allocation
  guard in the decoder no longer overflows on large element counts, a SPLINE that claims more than
  10000 knots is refused, and a cached object reference is trusted only while it points into the
  current object array. Freeing a table style no longer frees border colors it shares with its
  override twice. The DXF reader terminates an over-long string line, checks a failed
  reallocation, and moves an INSERT that is upgraded to a MINSERT into a fresh object instead of
  reinterpreting its buffer. The DXF writers no longer read single-byte strings that came from a
  DXF or JSON import as wide strings, and the line-type string area is no longer converted for
  DXF input. The local patches are re-exported against the new vendored copy.

## [0.14.1] - 2026-10-27

### Changed

- The vendored LibreDWG is updated to upstream commit `a8ccb1f3` (2026-10-22; eleven commits
  after `f860b0fb`). Of these, the DWG decoder now accepts a compressed section larger than
  `num_sections * max_decomp_size`, which upstream reports dropping the whole ACIS data section
  of large R2013+ drawings. The remaining commits are in the DXF reader (a HATCH boundary line
  ending at Y = 0; view-style colors from any DXF version) and in the writers (the alignment
  point of justified TEXT, LAYOUT handles, BLOCK_HEADERs after a block).

- Built on `iron-diff-cad` 0.10.0, `iron-render-cad` 0.12.0 and `iron-pack-cad` 0.11.0. The entries of a `diff` answer carry `undrawn` (the change sits only in block definitions nothing draws) and `format_only` (a text field that differs only in formatting codes).

### Security

- The same update carries upstream's bounds and ownership fixes outside the decoder: the SAB
  header string reads, the TABLESTYLE border copy, and an invalid free of uninitialized extended
  data in the MLEADERSTYLE downconversion. The ACIS scan bound is moot in this copy: the local
  patch to `acds.spec` replaces that scan with its own bounded walk, and the patch is rebased
  onto the new upstream text.

## [0.14.0] - 2026-10-22

### Added

- `uncad redline` (and its MCP verb) warns when a mark is too small to find by eye: a mark
  whose cloud is under 8 px in the picture written -- a PNG's own pixels, or an SVG taken as
  shown 1600 px across -- is named in a warning that points at `--frame changes`. A picture
  already framed on the changes is not warned about.

- `uncad summarize` (and its MCP verb) says where each text it lists starts and in which space:
  `start_point` (world coordinates) and `space` on every attribute value, on both sides of every
  label-value pair and on each unplaced text. A text on a tilted plane has no `start_point`.

### Changed

- `uncad <input> -o <out>.svg --stroke <px>` draws every line that many pixels wide on the
  screen, whatever the zoom (`vector-effect: non-scaling-stroke`); it was refused for an SVG.
  For a PNG `--stroke` is still pixels of the image. `uncad redline -o <out>.svg --stroke <px>`
  (and the MCP `redline` verb's `stroke`) means the same.

- `uncad redline` without `--proposal-color` (and the MCP verb without `proposal_color`) no
  longer always draws the changes in red: it takes the first of red, purple, blue, green and
  orange that no color of the drawing comes close to -- the red as before when nothing is --
  and, when every one clashes, the one the drawing uses least, with a warning. The answer
  says which in the new `proposal_color` (`#rrggbb`). A color given is drawn as before.

- `uncad mcp` builds on rmcp 3.6.0, which fills the cache hints a 2026-07-28 client needs on
  every list result; the server no longer states them itself. The answer is the same
  (`ttlMs` 0, `cacheScope` private).

- Built on `iron-diff-cad` 0.9.1, `iron-pack-cad` 0.10.0, `iron-render-cad` 0.11.0, `iron-scout-cad` 0.12.0 and `undxf` 0.8.1.

### Fixed

- A picture of a drawing with a 3DSOLID, REGION or mesh that has no edge to draw -- a body
  whose faces close without one, such as a whole torus -- no longer warns that the type is
  unsupported while the drawing's other solids of that type are drawn. It warns
  `solids and meshes not drawn, having no edge to draw: <ids>` instead.
- A DWG older than R13 no longer holds the entities its file has erased -- among them the
  originals of entities moved into a block when it was made, which showed up in model space
  beside the INSERT that places them -- and an INSERT's ATTRIBs are its own `attribs`, not
  separate top-level entities. Such a drawing now reads with the entities its DXF twin has.
- A DWG (R2007 or later) whose entity sets a dimension-style text variable in its own extended
  data no longer aborts the read: the UTF-16 value sits in a packed record at an odd address
  and was viewed as an aligned slice, which a debug build stopped on and a release build left
  undefined. It is now copied unit by unit.

## [0.13.0] - 2026-10-20

### Added

- `uncad relate <input> [--tolerance <n>] [--id <n>]`, also served by `uncad mcp`: what each
  dimension's definition points sit on -- every entity each point coincides with at a point the
  format defines (`AT_POINT`, naming the point) or lies on the curve of (`ON_CURVE`), with what
  could not be looked at named beside it (`iron-scout-cad` `relate`).

### Changed

- `libredwg-sys` compiles the vendored C source with a call to an undeclared function, and a
  pointer mixed with an integer or with a pointer to another type, as errors (MSVC C4013 ·
  C4047 · C4022 · C4024 · C4133; `-Werror=implicit-function-declaration`, `int-conversion`,
  `incompatible-pointer-types` elsewhere). C would assume an undeclared function returns `int`
  and cut a returned pointer to 32 bits on a 64-bit target. The vendored copy has none of them.

- A two-line angular dimension's points are read under the vendored LibreDWG's own field
  names: upstream now decodes groups 10 and 16 of an R13+ DWG in the order the format stores
  them, so the reader no longer swaps them itself. The model is unchanged -- the same points
  as before, now without the workaround.

- Built on `iron-scout-cad` 0.11.0.

### Security

- The vendored LibreDWG is updated to upstream commit `f860b0fb` (2026-10-13). On the DWG
  decoding path this crate calls, it fixes memory-safety defects a crafted or damaged file
  could reach: an out-of-bounds read of the cell style names when an older TABLESTYLE is
  upgraded, a size multiplication that could wrap before a vector is allocated, a freed vector
  left dangling, an aliased TABLESTYLE row-style handle freed twice, an R2004 section-info
  allocation that could wrap, and an unbounded MATERIAL texture recursion.

## [0.12.0] - 2026-10-07

### Added

- A DWG block that states it is an external reference carries the referenced drawing's path and
  whether it is an overlay, as `BlockRecord::external_reference`. Such a block holds no entities
  unless the drawing was bound into it.

### Changed

- Built on `iron-diff-cad` 0.9.0, `iron-hand-cad` 0.9.0, `iron-pack-cad` 0.9.0, `iron-render-cad` 0.10.0, `iron-scout-cad` 0.10.0, `uncad-model` 0.9.0 and `undxf` 0.8.0.

### Fixed

- A dimension in a DWG older than R13 carries its points, its block and its text position. The
  vendored LibreDWG named every such dimension after the largest dimension subtype, and its field
  accessors refused the name, so only the dimension's kind came through. A local patch to the
  vendored copy names the object after the subtype it was decoded as (`docs/CAVEATS.md`).
- A two-line angular dimension in a DWG older than R13 reads its definition point (DXF 10) and its
  arc point (16) the right way round; the swap that an R13+ record needs no longer applies to it.
- A DWG older than R13 keeps every anonymous block. Such a drawing stores each anonymous block of a
  kind under the same bare name (`*D`, `*X`, ...) and points at blocks by table index; the blocks
  collapsed into one record, and every dimension referred to the last. Anonymous names now take
  their table index as a number (`*D0`, `*D1`, ...), the name the drawing's DXF export writes, in
  the block records and in the references alike.

## [0.11.0] - 2026-10-07

### Added

- A DWG's `$PDMODE` and `$PDSIZE` -- how its points are shown -- in the model's header and in
  `Header`. A picture draws points as they say.

### Changed

- Built on `iron-diff-cad` 0.8.0, `iron-hand-cad` 0.8.0, `iron-pack-cad` 0.8.0, `iron-render-cad` 0.9.0, `iron-scout-cad` 0.9.0, `uncad-model` 0.8.0 and `undxf` 0.7.0.

## [0.10.0] - 2026-10-07

### Changed

- A DWG multileader carries the size its arrowheads are drawn at (`arrow_size`): its context data's
  arrowhead size, or a line's own where the line overrides it. A picture draws a multileader's
  arrowheads at that size, and warns of one only when the size is not known.

- Built on `iron-diff-cad` 0.7.0, `iron-hand-cad` 0.7.0, `iron-pack-cad` 0.7.0, `iron-render-cad` 0.8.0, `iron-scout-cad` 0.8.0, `uncad-model` 0.7.0 and `undxf` 0.6.0.

## [0.9.0] - 2026-10-07

### Changed

- A picture (`.svg`, `.png`) warns of the leaders whose arrowheads are drawn at a default size,
  the file not stating theirs.
- `hit_test`'s description names `table_cells` -- the cell of each table that holds the point --
  which the answer now carries.
- A DXF table carries the way its rows run (`flow`), read by `undxf`. A DWG table's `flow` is
  `None`, as its cells are: the backend does not decode them.
- `summarize`'s extents and `select`'s bounds take in what block references, tables and dimension
  blocks draw, and a block that draws itself is searched once by `hit_test` (`iron-scout-cad`
  0.7.0).
- Built on `uncad-model` 0.6.0, `undxf` 0.5.0, `iron-render-cad` 0.7.0, `iron-pack-cad` 0.6.0, `iron-scout-cad` 0.7.0, `iron-diff-cad` 0.6.0 and `iron-hand-cad` 0.6.0.

## [0.8.1] - 2026-10-05

### Changed

- Built on `iron-render-cad` 0.6.1: the SVGs that `uncad <input> -o <output>.svg` and `redline` write
  state on their root the drawing point their coordinates are relative to (`data-origin="x y"`), so
  the file alone is enough to take a point of the picture back to the drawing.

## [0.8.0] - 2026-10-05

### Added

- A DXF drawing's tables carry their grid -- rows, columns and cell texts. `uncad summarize` lists
  every table with what its cells say by row and column (`tables`), `hit-test` finds a table at
  its insertion point and what its block draws through it, and `export` writes a table as a block
  instance with its cells.

### Changed

- A DWG table's `grid` is `None`: the backend does not decode a table's cells. Its tables still
  arrive as `UNKNOWN`.
- Built on `uncad-model` 0.5.0, `undxf` 0.4.0, `iron-render-cad` 0.6.0, `iron-pack-cad` 0.5.0,
  `iron-scout-cad` 0.6.0, `iron-diff-cad` 0.5.0 and `iron-hand-cad` 0.5.0.

## [0.7.1] - 2026-10-05

### Changed

- `uncad mcp` keeps the models of the last four drawings it read and reuses one when a call names
  a file whose bytes are the same, read the same way. Reading the drawing, not answering the
  question, is what a call costs -- a block-heavy 2 MB drawing took about a quarter of a second
  on every call, and now takes that once. Answers do not change: a file whose content changed
  is read again. The command line reads each input once, as before.

## [0.7.0] - 2026-10-04

### Added

- A MULTILEADER's content, read from a DWG as from a DXF: the text it points out (in MTEXT format
  codes, with its style by name, location, direction, plane, character height, line spacing,
  rotation, column width, content scale and attachment point) or its block (by name, with
  location, scale, rotation and plane). A leader note such as a hole callout was not in the model
  at all. Every verb that answers with model records carries it.
- `summarize` answers with `drawing_ids` -- the fingerprint and version GUIDs the header states
  -- and its tool description names them and the shape signature.
- `$FINGERPRINTGUID` and `$VERSIONGUID`, as stated, in the model's `header` and in `Header`
  (`fingerprintguid`, `versionguid`): from a DWG of R2000 or later (the main header up to R2004,
  the string stream from R2007) and from a DXF that states them.
- A multileader read from a DWG carries its `line_type`, settled from the entity's override
  flags and type, the line type of the MLEADERSTYLE it names, and each leader line's own
  override (R2010 on).
- `diff` and `redline` take `--min-similarity`, `--min-margin` and `--max-pairs` (MCP:
  `min_similarity`, `min_margin`, `max_pairs`), the thresholds and scoring budget of geometric
  matching's pairing of changed entities; the answer's `pairing` states the values used.
- A render (`-o` .svg or .png) warns which leaders it did not draw because the file does not
  define their curve: a spline path, or a path the file does not state.

### Changed

- **`diff` and `redline` pair the two drawings by `--matching auto` by default** (MCP: `matching`
  `auto`), no longer by reference: by reference ID only when the two files show one drawing (the
  same `$FINGERPRINTGUID`, at least half the IDs shared, none of them naming entities of two
  types), by shape otherwise. Two unrelated drawings whose IDs coincided were paired into
  confident field changes. The answer carries `lineage` -- `SAME`, `DIFFERENT` or `UNKNOWN`, and
  the facts behind it -- and `matching` is the mode used. The previous behaviour is
  `--matching reference`.
- A dimension's anonymous block, which a save renumbers, is no longer a difference: the same
  drawing saved again no longer reports its dimensions as modified (or removed and added).
- **A render option the requested output has no use for is refused by name**, before the input
  is read: an SVG ignored `--stroke`, `--fit`, `--scale`, `--max-edge` and `--background`, and
  model JSON and the summary ignored every picture option, without a word. `redline` already
  refused `--stroke` on an SVG this way.
- `uncad <verb> --help` lists each argument -- how it is written, whether it is required and
  what it means, as the MCP tool schema describes it -- after the usage line and description.
- Each verb's description (the MCP tool list and `verbs`) names every top-level field of its
  answer.
- Built on `uncad-model` 0.4.0, `undxf` 0.3.0, `iron-scout-cad` 0.5.0, `iron-diff-cad` 0.4.0,
  `iron-hand-cad` 0.4.0, `iron-render-cad` 0.5.0 and `iron-pack-cad` 0.4.0.

## [0.6.0] - 2026-10-02

### Added

- `--paper <light|dark>` for a render (`-o` .svg or .png) and for `redline` (MCP: `paper`):
  the page the drawing is drawn on. `light`, the default, is the output so far; `dark` is a
  black page on which pure white stays white and pure black is drawn white -- every other
  color is the file's. A PNG of a dark page is black wherever the drawing does not touch,
  whatever `--background` says.
- `--window <x0,y0,x1,y1>` for a render: frame exactly that rectangle of the drawing, in
  drawing units, with `--padding` around it. Four finite numbers with `x0 < x1` and
  `y0 < y1`; not with `--no-trim`, which chooses the frame too.
- `--stroke <px>` for `redline` (MCP: `stroke`): every line that many pixels wide in the
  PNG, framing the whole drawing or only the changes. Refused for an SVG, which has no
  pixels.

### Changed

- Built on `iron-render-cad` 0.4.0 and `iron-pack-cad` 0.3.0: the page a render or a redline
  is drawn on. `export` is drawn on the light page, as before.

## [0.5.0] - 2026-10-02

### Added

- The model a DWG reads into carries the header's `$INSUNITS` code in `header.insunits` (from
  R2000, the first version that stores it; `None` before). A DXF's comes from `undxf`. The
  model JSON every verb reads and writes carries it the same way.
- `summarize` (and the MCP tool) answers with the unit the header states: `units` is
  `{"code", "name"}`, or `null` when the drawing states none.

### Changed

- A DWG multileader is read as its leader roots (`uncad-model`'s `LeaderRoot`): each root's
  lines, its last leader line point and its dogleg, so `render`, `export` and `hit-test` draw
  and measure a leader line on to its root -- a line of a single vertex drew nothing before.
- **Breaking:** built on `uncad-model` 0.3.0, `undxf` 0.2.0, `iron-render-cad` 0.3.0,
  `iron-pack-cad` 0.2.0, `iron-scout-cad` 0.4.0, `iron-diff-cad` 0.3.0 and `iron-hand-cad`
  0.3.0. A package's units now come from the model; `summarize` gains `units`.
- The vendored LibreDWG is updated to upstream commit `93b89d33` (2026-10-01): two changes
  to its DXF importer, which this crate compiles but does not call.

## [0.4.0] - 2026-10-01

### Added

- `summarize` selects entities when given `--type`, `--layer`, `--within x0,y0,x1,y1` (a
  crossing box), `--space model|paper`, `--id` or `--limit` (default 100): the answer gains
  `selection`, the entities every given filter keeps -- each with its layer, space and box --
  and `total` counting them all. `--detail` adds each entity's model record, whose fields are
  the paths `set` takes. The MCP tool takes the same arguments.
- `hit-test --limit N` keeps the N nearest hits; `hits_total` then says how many there were.

### Changed

- `summarize` and `hit-test` answer with `iron-scout-cad` 0.3.0: a hit test measures
  construction lines, 3D polylines, viewport and raster image frames, lights, hatches (by
  their boundary), MLINEs and bodies whose edges lie at one height, where it listed their
  types in `unsupported`; a summary's extents and window selections take the same points;
  an entity the model gives nothing to measure is in `not_searched` (`NO_GEOMETRY`) instead of
  its type in `unsupported`; and each dimension carries the `length_factor` in force for it.
- A 3DSOLID or REGION stored as binary ACIS (SAB) is read from its bytes by
  `uncad_model::acis::wireframe_sab` instead of through LibreDWG's SAB-to-SAT conversion,
  which dropped records without renumbering the rest: every SAB body of the bundled corpus
  now reads in full. With the model's reading of R13/R14 SAT text fixed as well, no ACIS
  edge across the corpus is skipped any more (1,060 before).
- A 3DSOLID or REGION whose body could not be read is `Entity::Unknown` under its own name
  instead of a solid with no edges: a SAB body that does not decode, or an R2013+ body the
  file's data storage does not hold for it.

### Fixed

- A MULTILEADER read from a DWG carries its leader roots -- each root's lines, last leader
  line point and dogleg, as the file's flags state them -- through a shim of the vendored
  LibreDWG's `Dwg_LEADER_Node`. Its lines were read without the point they run to, so a
  line of one vertex had nothing to draw.
- An R2013+ solid's body, kept in the file's data storage, reaches the entity whose handle
  its record names (a local patch to the vendored `acds.spec`). LibreDWG handed those bodies
  to solids in the order its signature search found them, which put bodies on the wrong
  solids, and missed every R2018 body.
- `uncad mcp` lists its tools to a client on MCP protocol version 2026-07-28. That
  version requires a list result to state how long it stays fresh (`ttlMs`) and who may
  cache it (`cacheScope`); without them a client validating the schema dropped the list,
  and with it every tool, while the connection itself succeeded.
- `--pretty`, which the help lists as a JSON option, is taken by every command that answers
  with JSON (`summarize`, `hit-test`, `diff`, `set`, `redline`), not only by `-o <file.json>`:
  the same answer laid out over lines, keys in the same order. The MCP tools answer on one line
  as before.

### Removed

- The local patch to the vendored `out_dxf.c` (full precision in the SAB-to-SAT
  conversion), and `libredwg-sys`'s `uncad_3dsolid_sab_to_sat_text` /
  `uncad_free_sat_text`: nothing calls the conversion any more.

## [0.3.0] - 2026-09-29

### Security

- The vendored LibreDWG is updated to upstream commit `34f02f54` (2026-09-10). Among
  its fixes, the code page a drawing's header states is now checked against the code
  page tables before it indexes them: an out-of-range value read past the tables while
  the drawing's strings were decoded. The local patches are re-applied unchanged, and
  `crates/libredwg-sys/vendor/UPSTREAM` names the commit.

### Added

- Reads the style variables a dimension or leader sets for itself -- the `ACAD` application's
  `DSTYLE` list in its extended data -- into `style_overrides`, from DWG and DXF alike, each
  value in the kind the file states it in; an entity without one reads as an empty list.
- `uncad redline` answers with `proposal_color_conflicts` and warns when the original is drawn
  in colors close to the one the changes are drawn in (a drawing whose holes are already red).
- `uncad redline --proposal-color <#rrggbb>` (MCP: `proposal_color`) draws the changes in
  another color; the warning above names it. Anything but six hex digits after a `#` is
  refused before anything is read.
- `uncad export` prints the reader's non-fatal problems on stderr, as every other command
  does; they used to reach only the package's `drawing.json`.
- `--help` (for the command, a verb, or `export`) prints on stdout and exits 0; the usage
  printed after a call with no input stays on stderr with exit 1. `--help` and the README
  name the tools `uncad mcp` serves instead of "the five verbs above", which read as
  including `export`.
- Rendering to SVG or PNG warns about ARCs it did not draw because their start and end angles
  are equal. The format does not say whether such an arc is the whole circle or nothing.
- `uncad summarize`, `uncad hit-test` and `uncad diff` answer one question each about a
  drawing as one line of JSON: the result structure of `iron-scout-cad` (`summarize`,
  `hit_test`) or `iron-diff-cad` (`diff`), serialized as it is. `hit-test` has no default
  tolerance; `diff` writes the tolerance and matching mode it used into its answer.
- `uncad mcp` serves the same verbs as Model Context Protocol tools over stdio, from the
  same verb table: a tool's first content block is byte for byte what the command prints,
  and each further block is a warning the command writes to stderr. The server keeps no
  state between calls and runs them one at a time.
- `uncad set` changes one field of one entity (`iron-hand-cad`) and writes the result as a
  new model JSON file, answering with the change set from the input to what it wrote. It
  never writes over an existing file, so its input is never changed; an edit the drawing
  does not allow is refused with its reason, and nothing is written. The MCP tool of the
  same name is marked as writing, not destructive and not idempotent.
- `uncad redline <before> <after> -o <out.svg|out.png>` draws the difference between two
  drawing states on top of the first (`iron-render-cad`'s overlay): the first drawing as
  it renders alone, and over it, in red, what each changed entity became, what was removed
  (dashed) and a revision cloud around every change. It takes `diff`'s comparison options,
  `--omit`, `--frame changes` (the changes and some of the drawing around them, rather than the
  whole drawing) and, for a PNG, `--fit <px>`, writes a new file (never over an existing one), and answers with the
  changes it marked and those it could not show, with the reason. An MCP tool of the same
  name.
- `uncad diff` and `uncad set` take `--omit within,unstated` (MCP: `omit`), which leaves out
  the field changes within tolerance, those one drawing does not state, or both, and counts
  them in the answer's `omitted` (`iron-diff-cad`'s projection). By default nothing is left
  out.
- Every command but `export` reads model JSON (what `-o <file.json>` and `set` write) as a
  drawing, so edits chain and an edited state renders to SVG or PNG like any drawing.
  `export`, which reads the drawing's header, refuses model JSON with a message saying so.
- The local patches to the vendored LibreDWG are kept as files in
  `crates/libredwg-sys/patches/`, and `scripts/sync-libredwg-vendor.sh` re-applies them
  after a re-vendor (no fuzz); `scripts/libredwg-patches.sh` exports and checks them. The
  sync copies from the submodule's object store, so the copy no longer depends on how that
  checkout converts line endings.
- IMAGE is read into its own entity rather than an unknown one: the frame as the file states
  it (insertion point, one-pixel vectors, size in pixels), the display settings, the clip
  boundary in the entity's local space as a WIPEOUT's is, and the image definition it names.
  The definitions (IMAGEDEF: file path, size, pixel size, units) are a new table keyed by
  handle. The clip-outside flag is `None` before R2010, which has no such flag.
- SVG/PNG output draws an IMAGE as a dashed outline -- its clip boundary when clipping is
  on, else the whole image -- instead of listing it as unsupported; the raster file is not
  part of the drawing. `export` gives each image a geometry record with its frame, size in
  pixels, clipping state and the file path its definition names.
- A dimension style carries where an arc-length dimension's arc symbol goes
  (`DIMARCSYM`: before the text, above it, or not shown), from a DXF from R2000 on and
  a DWG from R2007 on -- the binary format stores the variable only from R2007.
- `export`: an arc-length dimension's record carries that style value as `arc_symbol`
  (`null` when the style does not state it). The symbol is drawn geometry beside the
  label, so `display` never contains it.
- Every entity carries its linetype (BYLAYER, BYBLOCK or a named one), linetype scale,
  lineweight and transparency, from DWG and DXF alike. A lineweight is `None` in a drawing
  older than R2000 and a transparency in one older than R2004, which cannot state them. From
  a DXF, a linetype the file never declares arrives absent rather than unresolved, as a block
  or a style does (see `docs/CAVEATS.md`); a stated transparency is read through a local
  patch to the vendored LibreDWG.
- A layout carries its PSLTSCALE and LIMCHECK flags, the extents stored for its space, and
  the VIEWPORT a sheet last had active (a model layout's is a table record, not an entity,
  and is absent).
- A SPLINE defined by fit points carries the end tangents it states. The record stores an
  unspecified tangent as the zero vector, which is no direction, and it reads as not stated.
- A polyface mesh counts the edges it cannot draw -- an edge to a vertex index past the
  mesh's vertices -- in `skipped_edges`, where it used to leave them out silently.
- A MULTILEADER from a drawing older than R2010 keeps its leader lines. A line's own type is
  stored from R2010 on and read 0 before it, and lines of type 0 were dropped, so an older
  drawing's multi-leaders came back with none.
- An R2010+ DWG attribute keeps its text style. The vendored decoder read a byte the ATTRIB
  record does not have, and the bounds check on it ended the decode before the style
  handle; a local patch removes that read.
- `uncad -o x.png` takes `--fit <px>` (the longer side, whatever the drawing's units),
  `--max-edge <px>`, `--stroke <px>` and `--background <white|transparent>`, and SVG and
  PNG take `--padding <units>`. A PNG larger than the limit on a side (8192 px by default,
  since the pixels are allocated before drawing) is refused with a message naming these
  options; the refusal itself came with the renderer, and without them a large drawing
  that used to render at `--scale 1` had no way through but `--scale`.
- `uncad --version` / `-V` and `--include-hidden` (draw what the layer rules and the
  invisible flag leave out). The command now refuses an option it does not know, a second
  input and an option without its value, naming what was wrong, where it used to ignore
  them.
- `uncad export <input> -o <dir>` writes the drawing as a package an LLM or a vision
  model can read, through the `iron-pack-cad` crate (`--profile`, `--max-levels`,
  `--max-tiles`, `--no-sheets`, `--svg`); an option the subcommand does not know is an
  error, a bad input is reported the way the plain command reports it (the path, and
  whether it is a DWG/DXF at all), and an unknown profile names the ones there are.
- `libredwg-sys` reads a drawing from memory (`uncad_dwg_read_bytes`,
  `uncad_dxf_read_bytes`) -- LibreDWG's own file readers `fopen()` a byte string the
  MSVC runtime reads in the ANSI code page, so a non-ASCII path fails on Windows -- and
  exposes the file-header facts decoding a drawing's text and header needs:
  `uncad_dwg_version`, `uncad_dwg_from_version`, `uncad_dwg_from_dxf`,
  `uncad_dwg_numheader_vars` (how long a pre-R13 header is) and `uncad_dwg_template_read`
  (whether the section holding `$MEASUREMENT` was read), with a binding for
  `dwg_version_type`. Strings are not converted in C: `uncad`'s
  `TextDecoder` does that, and reports what it cannot.
- `uncad::parse_bytes(bytes, Format)` parses a drawing already in memory, and
  `uncad::Format` (`Dwg`, `Dxf`, with `Format::from_path`) says which it is. `parse()`
  now reads the file itself and decodes it from memory, so a path LibreDWG could not
  open -- any non-ASCII one on Windows, such as a Korean directory name, which failed
  with critical error 4096 -- parses; a file that cannot be read is the new
  `ParseError::Io`. `tests/read_paths.rs`.
- `uncad::parse_with_header` / `uncad::parse_bytes_with_header` return the drawing's
  `uncad::Header` beside the model: the format, `$ACADVER` and LibreDWG's release name,
  the codepage strings were decoded with, `$INSUNITS` (`Header::units()` gives the unit
  and its millimetre factor), `$MEASUREMENT`, `$LUNITS`/`$LUPREC`/`$AUNITS`/`$AUPREC`,
  the model and paper extents and limits, the `$DIM*` variables a dimension falls back
  on, `$LTSCALE`, `$TEXTSIZE` and `$CLAYER`. A variable the file does not state is
  `None` -- for a DWG by its version's header layout, for an ASCII DXF by what its HEADER
  section names -- never the zero or default LibreDWG's struct holds for it. The header
  is this crate's type, not the model's, which carries no header variables by design;
  `parse()` and `parse_bytes()` are unchanged and return the database alone.
  `tests/header.rs`.
- Every crate carries the GPLv3 text as its own `LICENSE`; `cargo package` never
  reaches the repository root's, so of the 0.2.0 tarballs only `libredwg-sys` had the
  text (as LibreDWG's own `COPYING`) and `uncad-cli` had no licence file at all.
  `libredwg-sys` also carries `NOTICE.md`, the modification notice for its vendored
  LibreDWG. `uncad-cli`'s `tests/release_invariants.rs` keeps both true.
- `libredwg-sys`'s build names libclang, and the command that installs it, when bindgen
  cannot find it, instead of bindgen's own message.
- A SPLINE carries what defines its curve: `degree`, `knots`, `weights` (empty when
  the file gives none -- every weight is 1), and the `closed` / `periodic` bits as
  `Option<bool>`. A spline stored by its fit points has no periodic bit, and no
  closed bit before R2013; those are `None`, not `false`.
- An MTEXT carries its `attachment` point (DXF 71): which of the text block's nine
  points the insertion point is. Without it the insertion point does not say where the
  text goes.
- Every entity carries `invisible` (DXF 60): the drawing hides it -- a dynamic block's
  hidden visibility states are the common case (5,499 of the test corpus's entities).
- An ELLIPSE carries its `extrusion` (DXF 210), the normal of its plane: a mirrored
  ellipse's parameters run the other way.
- A CIRCLE and an ARC carry their `extrusion` (DXF 210). Their center is written in
  their own coordinate system, whose Z axis that is: a mirror copy's (0, 0, -1) puts
  it at the world x reversed, and its angles run clockwise in the world.
- An LWPOLYLINE and a 2D POLYLINE carry their `elevation` (the z of every vertex in
  their own coordinate system) and `extrusion` (DXF 210), for the same reason.
- A 3DFACE carries which of its edges are `invisible_edges` (DXF 70) -- a mesh of faces
  hides the edges its faces share.
- A SOLID and a TRACE carry their `elevation` and `extrusion`: their corners are points
  of their own coordinate system too.
- A HATCH carries its fill `style` (DXF 75): whether nested areas alternate, only the
  outermost is filled, or islands are ignored.
- A HATCH carries its `elevation` and `extrusion`: its boundary paths and pattern lines
  are points and directions of its own coordinate system.
- A TEXT, an ATTRIB and an ATTDEF carry their `elevation` and `extrusion`: their start and
  alignment points are points of their own coordinate system.
- An INSERT carries its `extrusion`: its insertion point and rotation are in its own
  coordinate system, and a mirror copy's block is placed with the world x reversed.
- A TEXT carries its `horizontal_alignment` and `vertical_alignment` (DXF 72, 73), its
  `alignment_point` (DXF 11, for an aligned text only) and its `width_factor` (DXF 41).
  An aligned text answers to its alignment point, not to its start point. An alignment
  value outside the format's range is reported as `TEXT_ALIGNMENT`. An ATTRIB and an
  ATTDEF carry the same four fields.
- An MTEXT carries its `reference_width` (DXF 41): the width of the box the text wraps
  in; `0` is no box.
- `POLYLINE_VERTICES` in `read_diagnostics`: a pre-R13 POLYLINE whose vertex records end
  before its SEQEND (the object stream stops at a JUMP entity) is read with the vertices
  found, and named. It used to arrive with no vertices and no signal.
- A layer's state is read: `off`, `frozen`, `locked`, `plot` (DXF 290), `lineweight`
  (DXF 370, hundredths of a millimetre or -3 for the default) and the `linetype` it names.
  A DXF's plot flag and lineweight are `None` where its importer cannot tell a stated 0
  from an absent group, and a drawing older than R2000 states neither. See
  `docs/CAVEATS.md`, "Layer state: what a DXF cannot say".
- POLYLINE_MESH (a polygon mesh) is read, as `Entity::PolylineMesh`: the wireframe of its
  M by N grid, closed in either direction where the file says so. It used to arrive as
  `Entity::Unknown`. A polyface mesh whose vertices the DXF importer types `VERTEX_MESH`
  (they name the block record as their owner, the shape ezdxf writes) finds its vertex
  positions: `example_2000.dxf`'s and `example_r13.dxf`'s polyface had no edges where
  their DWG twins have six.
- TEXT, ATTRIB and ATTDEF carry their `elevation` and `extrusion` too, and an INSERT its
  `extrusion`, with the coordinates as the file states them: a mirrored block reference
  used to be indistinguishable from an upright one. A normal the record does not store --
  an LWPOLYLINE's unless its flag says so, a pre-R13 entity's unless its options do -- is
  the default (0, 0, 1), not the zero vector the library leaves in the field. See
  `docs/CAVEATS.md`, "Object coordinate systems".
- A polyline vertex carries the widths of the segment that leaves it, `start_width` and
  `end_width` (DXF 40/41), and an LWPOLYLINE its `const_width` (DXF 43), the width of
  every segment when no vertex has one of its own. A file that states the constant width
  again on every vertex reads as one that states it once. A DXF POLYLINE's default widths
  (its groups 40/41) are the widths of the vertices that state none, so a DXF and its DWG
  twin agree. An LWPOLYLINE width array that cannot be matched to the vertices is reported
  as `POLYLINE_WIDTH` and read as no widths. See `docs/CAVEATS.md`, "Where a polyline's
  widths come from".
- TEXT, ATTRIB and ATTDEF carry how they are placed beyond their start point: the
  horizontal and vertical justification (DXF 72, 73/74), the alignment point (DXF 11,
  only for a justified text), the width factor (DXF 41), the oblique angle (DXF 51,
  radians) and the text style they name (DXF 7). An MTEXT carries its reference width
  (DXF 41), the extents its writer measured (DXF 42/43, `None` when not stated) and its
  text style.
- ATTRIB and ATTDEF carry their `flags` (DXF 70): invisible, constant, verify, preset. An
  invisible attribute (a title block's hidden field, say) is no longer indistinguishable
  from a shown one.
- A DIMSTYLE carries the rest of what a dimension's displayed text depends on, each as an
  `Option` like the others: `arrow_size` (DIMASZ), `linear_unit_format` (DIMLUNIT),
  `zero_suppression` (DIMZIN), `rounding` (DIMRND), `angular_unit_format` (DIMAUNIT),
  `angular_decimal_places` (DIMADEC) and `fraction_format` (DIMFRAC). What to use where a
  style states nothing is the consumer's decision.
- An MLINE carries its `scale` (DXF 40), the factor its style's offsets are drawn at: a
  wall drawn 20 units thick in a style of unit offsets was drawn 1 unit thick.
- The drawing's layouts are read into `Tables::layouts`: every LAYOUT object -- a tab, the
  block it shows (`block_name`), its tab order and limits -- with the plot settings
  embedded in it (paper name and size, margins, plot origin, paper unit, rotation and the
  custom scale), read through LibreDWG's dynapi into the embedded `PLOTSETTINGS` struct.
- A VIEWPORT carries what it shows of the model: its `view` (centre and height in the
  view's own coordinates, target, direction, twist and lens length; `None` before R2000,
  whose viewports keep it in extended data), whether it is `on`, its `viewport_id` (a
  DXF's; the binary format stores none) and the layers frozen in it alone.
- An ordinate DIMENSION carries its `ordinate_axis` (DXF 70, bit 64): whether it measures
  its feature's x or y distance from the datum.
- `AttribEntity::tag` and `AttdefEntity::tag` (DXF 2): the name an attribute value
  answers to. A title block's values were readable but not which field each one filled.
- `CadDatabase::read_diagnostics`: the non-fatal problems LibreDWG reported while
  reading, as a list of warning names (`WRONGCRC`, `UNHANDLEDCLASS`, `VALUEOUTOFBOUNDS`,
  ...) in bit order; `read_diagnostics_from_libredwg_bits` is the decoder. They used to
  be discarded, so a file LibreDWG read while skipping objects it could not decode was
  indistinguishable from a clean read. Every corpus example DWG in fact comes back with
  `UNHANDLEDCLASS` set. The field is serialized with the model (`{"warnings":[..]}`) and
  defaults to "clean" when absent from older JSON; the CLI prints a warning when it is
  not clean.
- `ToSvgResult::empty_blocks` / `ToPngResult::empty_blocks`: names of blocks an INSERT
  referenced that contributed nothing to the image (empty definition, or nothing in it
  drawable). Previously such a reference vanished without trace. The CLI warns about them.
- `Solid3DEntity::skipped_edges`: how many ACIS edges of a 3DSOLID/REGION could not be
  turned into wireframe segments. A solid with no `wireframe_edges` and a non-zero count
  here was not read, not empty; the edges used to be skipped in silence.
- TRACE is read and drawn: `Entity::Trace`, which reuses `SolidEntity` the way `XLine`
  reuses `RayEntity`. It used to arrive as `Entity::Unknown`.
- All three crates declare `rust-version = "1.88"`. Until now the minimum was whatever
  happened to build. The value is measured (1.87 fails, 1.88 passes) and CI has an `msrv`
  job that checks the workspace with exactly the declared toolchain.

### Changed

- **Breaking:** a DXF, ASCII or binary, is read by [undxf](https://github.com/iyulab/undxf)
  instead of LibreDWG's DXF importer; DWG reading is unchanged. Every DXF of the LibreDWG test
  corpus but one pre-R10 file reads (58 of 67 did), R2007-and-later files included, and a
  drawing's DXF and DWG twins read to the same entities. What the file states is what the
  model holds:
  - a name the file uses but never declares (a block, a dimension, text or mline style, a
    linetype, `$CLAYER`) is `Unresolved` with that name, where it read as absent;
  - a group the file leaves out is not stated -- a leader's arrowhead flag and path type,
    a layer's plot flag (`290 = 0` is `Some(false)`, no 290 is `None`);
  - an entity the file writes without a handle has no source handle, where the importer
    minted one.
- **Breaking:** `ParseError::UnsupportedDxfVersion` is gone; a DXF that cannot be read is
  `ParseError::Dxf`, carrying the DXF reader's error (where in the file, and why). A DXF's
  non-fatal problems in `read_diagnostics` are the DXF reader's (`TEXT_ENCODING`,
  `CODEPAGE_ASSUMED`, `CODEPAGE_UNSUPPORTED`, ...).
- A DXF's `Header` comes from the variables its HEADER section states, binary DXF included
  (whose variables used to be all `None`).
- DXF reads no longer take the lock DWG reads share, so they run in parallel.
- The CLI's warning for a read with non-fatal problems no longer names LibreDWG: it is
  worded for either reader.

- `uncad-cli`: a rendered image (`-o .svg`/`.png`) and `redline` are framed by the renderer's
  guard by default, as `export` already was: the few entities far larger or farther than the
  rest of the drawing -- a block reference scaled thousands of times beside it -- are set aside
  and not drawn, instead of stretching the picture until the drawing is a speck. The image
  commands name them in a warning; `redline`'s answer lists them in `left_out`. `--no-trim`
  frames and draws every entity.
- `header::Units` is `uncad_model::Units`, re-exported: the `$INSUNITS` table now lives in the
  model. The type's path, fields and values are unchanged.
- A dimension whose group 42 is `-1`, the value writers leave for a dimension they did not
  measure, reports `measurement: None` rather than `-1.0`, the way a `0` already did.
- A polyline's vertices are `PolylineVertex { point, bulge, start_width, end_width }` --
  LWPOLYLINE, 2D POLYLINE and a HATCH's polyline boundaries. The bulge (DXF 42) is an arc
  segment's; it was read and dropped, so an arc segment arrived as its chord. A bulge array
  that cannot be matched to the vertices is reported as `POLYLINE_BULGE` and read as
  straight. (The widths are under "Added".)
- `libredwg-sys` no longer binds `dwg_object_polyline_2d_get_points`,
  `dwg_object_polyline_2d_get_numpoints`, `dwg_object_polyline_3d_get_points` or
  `dwg_object_polyline_3d_get_numpoints` (see Fixed), and binds `dwg_next_object` and
  `dwg_rgb_palette_index` (the RGB the DXF importer makes up for a colour index; see
  Fixed, true colour).

- A LEADER's `annotation_id` is a three-state `Ref<EntityId>`: `Resolved` names an
  entity of the drawing, `Unresolved` keeps the handle the file wrote (hex) when no
  entity answers to it, `Absent` is a leader that names nothing. The `Option` it
  replaces carried the first two as the same `Some`.
- A LEADER's `has_arrowhead` is `Option<bool>`; `None` where the flag cannot be read.
- `LightEntity::has_target` is gone and `LightEntity::light_type`
  (`Option<LightType>`: distant, point, spot) takes its place. `has_target` was not
  something the file states but a conclusion drawn from the type and two points; the
  type is what the file states, and whether a light aims at its target follows from
  it. Breaking for consumers reading any of the three fields.
- `HatchGradient` carries its stops as packed 24-bit RGB (`color1: u32`,
  `color2: Option<u32>`) plus the single-color `tint`, as the file states them,
  instead of two rendered hex strings. The parser no longer decides how a
  single-color gradient fades or whether white is flipped for a white background;
  those are a renderer's derivations. Breaking for consumers reading the two fields.

### Fixed

- A block's base point is read -- from a DWG's block header, a pre-R13 file's BLOCK entity,
  or a DXF's BLOCK 10/20/30 -- into the model's `BlockRecord::base_point`, and a block
  reference puts it on its insertion point when rendering, summarizing and pointing.
  Before, every block was placed as though its base point were the origin, so the contents
  of a block with another base point were drawn and searched off by that point, scaled and
  turned.
- From a DXF, a fit-point SPLINE whose file also writes the control points and knots
  computed for it keeps its knots, and its weights when group 41 gives them. The knots
  were dropped while the control points were kept, so the spline arrived with a
  definition that did not add up -- drawn as its control polygon -- and a rational one
  lost its weights.
- A HATCH boundary edge carries what the file states of it: a straight edge its end point
  as well as its start, a spline edge its degree, rational and periodic flags, knots,
  weights, fit points and end tangents beside its control points.
- From a DXF, a HATCH spline edge's weights are read (they arrived as zeros), and in a file
  older than R2010 the count after a spline edge is taken as the path's boundary objects
  rather than as fit points -- an associative hatch no longer gains a fit point and end
  tangents of (0, 0). Both are local patches to the vendored LibreDWG (see
  `docs/CAVEATS.md`).
- A string's `\U+XXXX` and `\M+nXXXX` escapes -- how a drawing stores a character its
  codepage cannot hold -- are now turned into the character, in every string, and a DXF's
  caret notation (`^J`) into the control character: a drawing saved with the character and
  one saved with its escape read the same. An escape naming an ASCII character is left as
  written. MTEXT's inline codes and `%%` codes still stay as written.
- A dimension style of a drawing from before R2000 no longer reports the linear unit
  format, fraction format or angular decimal places: those variables came with R2000,
  and the library's struct held a zero for them that the file never stated. An empty
  `DIMPOST` read from a DXF is the empty pattern rather than "not stated".
- A DWG layer whose color is stored as an index color carries that index. The library
  looks the stored value up as an RGB color, and for some indexes finds a different palette
  entry (ACI 104 came back as 176).
- A WIPEOUT's boundary lies where the image is: its clip vertices are in the image's
  pixel space, which starts at the upper left corner with pixel centers on whole numbers,
  so a vertex is `pt0 + (x + 0.5)*u + (h - 0.5 - y)*v`. The boundary was placed half the
  image away and upside down. A first vertex repeated at the end is dropped.
- An arc-length dimension read from a DWG carries its group 16 (the first leader point)
  whether or not it has a leader: the record always stores it, and the same drawing
  saved as DXF states the same point. Read from DXF, a stated leader is still what
  makes it a fact, since the importer leaves an omitted group zero.
- An LWPOLYLINE whose record stores no extrusion carries the default (0, 0, 1), not a
  zero vector.
- **The vendored LibreDWG carries five local patches**, each marked `uncad local patch`
  in the source and listed in `crates/libredwg-sys/NOTICE.md` and `docs/CAVEATS.md`,
  "Local patches to the vendored LibreDWG". A DXF holding a polygon mesh is read instead
  of refused as a whole (critical error 2048: the importer did not know the mesh
  vertices' `AcDbPolygonMeshVertex` marker). A corrupt header date no longer ends the
  process from inside the C library (0xC0000409 on Windows, from `strftime`). The
  importer compares an R2007+ DXF's table-record names decoded, so its layer and block
  lookups no longer stop at the first character: without that patch `example_2018.dxf`
  reads with 65 of its 72 entities on no layer (`tests/r2007_dxf_handles.rs`). An R2004+
  entity carrying both a true colour and a transparency no longer has the two swapped in
  the library's fields (`2004/HatchG.dwg`'s HATCH 29F: `0x1ae464`, not `0x0000e5`). When
  the patches landed, the JSON output of the 208 corpus drawings was byte-identical with
  and without them; the colour-order one shows since true colours are read as the file
  states them (below), and the name-lookup one since R2007+ DXF is read. `build.rs`
  refuses to build when a patch's marker has gone missing, which a re-vendor through
  `scripts/sync-libredwg-vendor.sh` would otherwise do in silence.
- A 2D or 3D POLYLINE from an R13 to R2000 drawing no longer loses its last vertex. The
  library's point accessors stop one record early in that range; the vertex records are
  now walked directly. A closed square came back a triangle, a two-vertex arc a single
  point; all 22 POLYLINEs of the corpus DXFs and the fixtures whose vertices can be
  counted in the file now have that count. A polyline's VERTEX records are no longer
  reported as entities of their own either -- 62 `Unknown` VERTEX entities in seven
  pre-R13 DXFs. See `docs/CAVEATS.md`, "How a 2D or 3D POLYLINE's vertices are found".
- **An entity's true colour is the one the file states.** It was read only when the
  colour's method said TRUECOLOR: an R2004+ DWG never sets the method (the RGB comes under
  the colour's `0x80` flag), so no DWG entity reported its true colour, while the DXF
  importer sets it for a plain group 62 with an RGB taken from its own palette, so a DXF
  entity with only an ACI index reported an RGB the file never wrote. The flag is read
  first, and a DXF RGB that is the one the library synthesises for the entity's index is
  not a true colour. See `docs/CAVEATS.md`, "An entity's true colour is what the file
  states".
- `MTextEntity::rotation` is the direction of the text's X axis instead of a constant `0`,
  which reported rotated multi-line text as horizontal.
- A two-line angular dimension's `definition_point` (DXF 10) is read instead of reported as
  not stated: the library keeps it under the field name `xline2end_pt`. Read from a DXF,
  the same dimension had its groups 10 and 16 (`definition_point` and `points.arc`)
  exchanged: LibreDWG's DXF importer fills those two fields by group code, its DWG decoder
  in stream order.
- An MTEXT from a drawing older than R2000 reports a line spacing factor of `1` (the format
  has no such field there) instead of `0`, which is outside the factor's valid range.
- A LEADER's `has_arrowhead` read from an R2010-or-later DWG is `None`. The vendored
  engine reads that record one field short from R2010 on (it skips the annotation offset,
  which those files still carry), so the value it returned for the flag was a bit of the
  offset's encoding -- "no arrowhead" whenever the offset's z was zero -- not the file's
  flag. Earlier versions are unaffected and still read the flag.
- Two user-facing messages carried a run of spaces in mid-sentence: the R2007+ DXF error
  (`ParseError::UnsupportedDxfVersion`'s `Display`) and the missing-tag diagnostic. Both
  now read as one sentence, pinned by tests.
- **Text before R2007 is decoded through the drawing's codepage** (`header.codepage`, DXF
  `$DWGCODEPAGE`). LibreDWG returns such strings as the 8-bit bytes
  the file holds; they were read as UTF-8, so every non-ASCII character of a CP949 or CP1252
  drawing -- text values, attribute values, layer and block names -- came back as mojibake
  or U+FFFD with clean diagnostics. The decoding goes through the library's own codepage
  tables, and a byte the declared codepage has no character for is now U+FFFD *and* a
  `TEXT_ENCODING: ...` warning in `read_diagnostics` naming the entity and field. See
  `docs/CAVEATS.md`, "Text before R2007 is decoded here".
- **The DOS-era double-byte codepages decode.** LibreDWG's tables pair every byte of a
  Big5 or GB2312 string, ASCII included, so a drawing declaring either lost its
  `*Model_Space` (read as `*M`, `od`, ...) and every entity, and `中国 AB` read as four
  U+FFFD; CP932 (DOS Shift-JIS) was read one byte at a time. Only bytes >= 0x80 open a
  pair now, a GB2312 pair is looked up in the 7-bit form the library's table is indexed
  by, and CP932 is double-byte. ASCII is never looked up in any codepage's table, so a
  0x5C stays the backslash of `\P` and `\U+XXXX` where CP932's and JOHAB's tables say yen
  and won. `tests/codepage.rs`.
- **Closed LWPOLYLINEs are closed.** The `closed` field read bit 1 of the entity's `flag`,
  which in the library's LWPOLYLINE layout means "has extrusion"; closed is bit 512. Not one
  of the corpus's 1,137 LWPOLYLINEs had ever been reported closed, so every closed outline
  rendered as an open polyline. POLYLINE_2D/3D were unaffected (their bit 1 is closed).
- **Every attribute definition in a block, and every attribute value on an INSERT, is
  read** in R13..R2000 drawings. The library's chain walkers skip ATTDEF as if it were a
  sub-entity (all but the last were lost) and read an unresolved `first_attrib` pointer
  after a DXF import (an imported INSERT had no attributes at all). This crate now walks
  both chains itself for that version band; see `docs/CAVEATS.md`, "Attributes". Measured:
  36 more entities across the corpus, all in blocks with several ATTDEFs. The top-level
  copies of an INSERT's attributes now follow the INSERT, in file order (they preceded it).
- `tests/golden.rs` reads the first synthetic golden case (`tests/golden/g1.dxf`, written by
  the `uncad-model` golden writer from a spec) and requires the model to come back exactly as
  the spec states. It is what caught the two defects above.
- Table references in pre-R13 drawings (R1.4 to R12) resolve. Such a drawing points at its
  LAYER and BLOCK tables by index rather than by handle, and every one of those references
  used to come back `Unresolved("0")` even though the tables themselves were read: 304 layer
  and 46 block references across the corpus, now all resolved (the R11 drawing names the
  same layers as its R2000 twin). An index the table does not answer to is kept as
  `Unresolved("idx:<n>")` -- the index stands in for the handle -- which happens for the
  22 layers of the one R1.4 drawing whose LAYER table LibreDWG does not read.
- From R13 on, a reference whose handle is zero is `Absent`, not `Unresolved("0")`: the file
  carries no reference there. Measured: the 18 DIMENSIONs inside one R2018 file's
  dynamic-block definitions that have no block.
- A 3DSOLID/REGION whose SAT text (from LibreDWG's SAB-to-SAT conversion) contains pointers
  past its last record is now reported as entirely unread -- `skipped_edges` equals its edge
  count and `wireframe_edges` is empty -- instead of edges being resolved against whatever
  record happened to sit at a stale index. Measured on one R2007 drawing, 62 of 116 solids are
  like this (the converter drops records without renumbering); the other 54 extract fully.
- `ToSvgResult::unsupported_types` / `ToPngResult::unsupported_types` (and the CLI
  warning built from them) listed the same types in a different order from run to run.
  They are now sorted by name. A new `tests/determinism.rs` regenerates the JSON, the SVG
  and this list repeatedly and requires byte-identical results.
- A polyface mesh with an unused face-index slot made `parse()` panic in debug builds
  (index underflow; release builds were unaffected because the wrapped value was
  discarded). The corpus example DXFs are now all parsed in a test.
- The viewBox outlier trim grouped entity boxes into clusters whose order came out of a
  hash map, so a tie between equally scored clusters could be broken differently from
  run to run. Clusters now come out in input order.
- Building on Windows no longer needs a Visual Studio developer prompt. The C compile
  always located MSVC by itself, but bindgen's libclang only found the C standard headers
  when `INCLUDE` was already set; `libredwg-sys`'s build script now forwards the header
  directories `cc` located. Bindings are also generated *before* the C compile, so a
  libclang problem fails in seconds rather than after the whole LibreDWG compile.
- A DXF saved as R2007 or later used to read as an empty drawing without any error; it
  is now read (see "Changed"). `docs/CAVEATS.md` explains the cause (string width, both in
  LibreDWG's DXF importer and in how this crate read what it stored).
- `docs/CAVEATS.md` claimed every entity type with geometry was handled. It is not --
  several types that have a shape still arrive as `Unknown`. The section now states the
  supported list as the contract.

### Changed

- **Rendering moved to the `iron-render-cad` crate.** `to_svg`, `to_png`, `svg_to_png`,
  `Space`, the options and results, and the color resolution behind them are now
  [`iron-render-cad`](https://github.com/iyulab/iron-render-cad) (MIT); `uncad-cli` depends
  on it for `-o *.svg` / `-o *.png`, and this crate's tests take it as a dev-dependency.
  `uncad` itself no longer depends on `resvg` or `regex`. What stays here is the parser's
  own color need: the two hex stops of a HATCH gradient, which the model carries.
- **Every entity carries a reference ID, its origin and its confidence.** `EntityCommon`
  gains `id` (an `EntityId`, the name consumers point at an entity by -- minted by this
  backend as the file handle's value, or from the object's position in the file for an
  entity without a handle), `origin` (`Vector`, for everything this backend reads) and
  `confidence` (`High`: the values are what the file states). The file handle moves to
  `source_handle: Ref<String>`, provenance rather than identity, `Absent` when the file
  gave none. **JSON shape**: `common.handle` is gone; `common.id` is an integer,
  `common.origin`/`common.confidence` upper-case strings, `common.source_handle` a
  three-state reference like `common.layer`. None of the three has a default: a producer
  states them or the entity cannot be built.
- **The entity model is now the `uncad-model` crate.** `CadDatabase`, `Entity`, every
  `*Entity` struct, `Ref`, `Tables`/`LayerRecord`/`BlockRecord`, `ReadDiagnostics`, the ACI
  palette and the JSON serialization (`CadDatabase::to_json`, `ToJsonOptions`, `JsonError`)
  moved to [`uncad-model`](https://github.com/iyulab/uncad-model) (MIT), which this crate
  depends on and re-exports as `uncad::model`, `uncad::tables` and `uncad::json` -- so
  paths such as `uncad::model::Ref` and `uncad::Entity` keep working. What changes:
  - `to_svg` and `to_png` are free functions, `uncad::to_svg(&db, options)` and
    `uncad::to_png(&db, options)`, no longer methods on `CadDatabase` (a type this crate
    no longer defines). `CadDatabase::to_json` stays a method, in the model crate.
  - `Point2D`/`Point3D` are the model's plain structs. They are no longer `#[repr(C)]`
    mirrors of LibreDWG's layout; `dynapi.rs` keeps private `RawPoint2D`/`RawPoint3D`
    for the C reads and converts at the boundary, and a `DwgRaw` marker trait on every
    dynapi accessor makes reading C memory through a model type a compile error.
  - `Entity`, `HatchEdge` and `HatchBoundaryPath` are no longer `#[non_exhaustive]`: a
    new entity kind must reach every consumer that matches on them as a compile error,
    not as a wildcard arm that quietly ignores it. Adding a variant is a 0.x minor bump.
  - `ReadDiagnostics` is `{ warnings: Vec<String> }` -- the model does not carry a
    LibreDWG bit set; the bit-to-name decoding is `read_diagnostics_from_libredwg_bits`
    in this crate. (The field was unreleased, so no published JSON shape changes.)
  - `color.rs` keeps only what rendering needs (BYLAYER/BYBLOCK resolution, the
    white-background flip, hex formatting); the palette itself is
    `uncad_model::color::ACI_PALETTE`.
- **Reference fields are three-state values, not strings.** `EntityCommon::layer`,
  `InsertEntity::block_name`, `DimensionEntity::block_name`, `AcadTableEntity::block_name`
  and `MLineEntity::mlinestyle_name` are now `Ref<String>`: `Resolved(name)`, `Absent` (the
  file carries no handle for the field) or `Unresolved(handle)` (the handle points at
  nothing -- the handle is kept, since it is what tells one missing table row from
  references broken wholesale; for a pre-R13 drawing, which references tables by index,
  the payload is `idx:<n>` instead of a hex handle). Until now all three came back as `""`, so a consumer could
  not tell a layer called nothing from a layer that could not be read. In JSON the field
  is adjacently tagged like hatch boundary paths: `{"type":"RESOLVED","data":"0"}`,
  `{"type":"ABSENT"}`, `{"type":"UNRESOLVED","data":"2A"}`. **This changes the JSON
  shape** of every entity (`common.layer`) and is the reason the next release is a 0.x
  minor. `Ref::name()` gives the resolved name or `""` for consumers that only need a
  lookup key.
- **A DXF saved as R2007 or later (`$ACADVER` `AC1021` and up) is read**, instead of being
  returned as a drawing with no entities and no error. LibreDWG's importer holds such a
  file's strings in two widths -- UTF-16 for everything it sets through its field setter,
  the file's own UTF-8 for MTEXT text and the HEADER variables -- and hands both out as if
  they were 8-bit; `TextDecoder` now reads each in its width, and the vendored `dwg.c`
  patch does the same for the importer's own layer and block lookups. Measured on the
  corpus: 27 of the 32 R2007+ DXFs read (the other 5 fail inside LibreDWG with critical
  error 2048), and 22 of the 24 with a DWG twin state the same layers and INSERT blocks
  as it; `tests/dxf_pipeline.rs`, `tests/r2007_dxf_handles.rs` and `tests/codepage.rs`
  pin it. `ParseError::UnsupportedDxfVersion` stays, for the case this used to be: an
  R2007+ DXF whose entities LibreDWG placed in model or paper space and none of which
  reached the model is an error, not an empty drawing (no corpus file is).
- `ParseError::InvalidPath` is gone: `parse()` no longer hands LibreDWG a C path, and a
  file it cannot read is `ParseError::Io`. Breaking for code that names the variant.
- No `std` hash collections anywhere in the workspace: `clippy.toml` disallows `HashMap`
  and `HashSet`, and the `iter_over_hash_type` lint is on. Both earlier ordering bugs went
  through `into_iter()`/`into_values()`, which no lint on `for` loops would have seen.

- `libredwg-sys` generates its bindings with bindgen 0.73 (was 0.72), which also
  requires prettyplease 0.3 -- see the commit for why the pair has to move
  together. The generated bitfield accessors raise one more harmless clippy lint
  (`manual_div_ceil`), allowed at crate level with the existing ones (see
  `docs/CAVEATS.md`, "Clippy").

## [0.2.0] - 2026-09-17

A breaking release: writing left the public API, and a cleanup pass renamed several
public items.

### Removed

- All DWG/DXF writing: `CadDatabase::write_dwg`/`write_dxf`, `uncad::dwg_to_dxf`,
  `WriteError`, the CLI's `-o <x>.dxf`/`-o <x>.dwg`, and `libredwg-sys`'s
  `uncad_write_dxf`/`uncad_write_dxf_file` shims and `dwg_write_file` binding. This
  project's scope is "DWG/DXF -> model -> JSON/SVG/PNG". The C build keeps LibreDWG's
  encoder sources and `USE_WRITE`, because `dxf_read_file()` depends on them (see
  `docs/ARCHITECTURE.md`, "Model").
- `CadDatabase` no longer holds LibreDWG's `Dwg_Data`: `parse()` frees it as soon as the
  conversion is done. `CadDatabase` is now a plain value deriving
  `Debug`/`Clone`/`PartialEq`, and can be constructed directly
  (`CadDatabase { entities, tables }`).
- Bindgen allowlist entries nothing in the workspace used
  (`dwg_object_get_supertype`, `dwg_object_get_name`, `dwg_object_to_entity`,
  `dwg_object_to_object`, `dwg_free_object`, `dwg_abandon`, `dwg_resolve_handleref`,
  `dwg_obj_*`, `dwg_ref_*`, `Dwg_Object_Supertype`, `Dwg_Error`,
  `dwg_field_name_type_offset`, `dwg_point_2d`, `DWG_NOERR`).

### Added

- JSON output: `CadDatabase::to_json(ToJsonOptions { pretty })`, the `uncad::json` module,
  and `JsonError`. The model (`entities` + `tables`) is serialized with serde as-is and
  reads back through `serde_json::from_str::<CadDatabase>`. Every entity carries a `"type"`
  tag holding the same DXF name `type_name()` reports (`"LINE"`, `"LWPOLYLINE"`,
  `"3DSOLID"`, ...; an unsupported type is `"UNKNOWN"` plus a `type_name` field). Every
  type in `model`/`tables`, and `Point2D`/`Point3D`, derives `serde::Serialize` and
  `Deserialize`. A HATCH's `boundary_paths` are
  `{"type":"POLYLINE"|"EDGES","data":[...]}`, and its edges
  `{"type":"LINE"|"ARC"|"ELLIPSE"|"SPLINE",...}`. The same input produces the same bytes
  (see Changed). New public dependencies: `serde` 1.x, `serde_json` 1.x.
- CLI: `uncad <input> -o <output.json>` and `--pretty`.
- Tests: JSON tag and round-trip unit tests for every `Entity` variant, a JSON round trip
  on a real DXF, CLI coverage for JSON output and `--pretty`, CLI checks that `--space`
  and `--no-trim` really change the output (`--no-trim` against a five-line DXF the test
  writes from group codes), and a test that a SAB solid yields the same wireframe in
  `entities` and in its block record.

### Fixed

- Wireframe extraction for 3DSOLID/REGION stored as SAB (ACIS BinaryFile, version 2) was
  calling LibreDWG's `dwg_convert_SAB_to_SAT1` on the live entity during `parse()`,
  mutating `Dwg_Data` in place. The second walk (`tables.block_records`) then read a
  half-converted entity and lost the wireframe, and the write path that existed at the
  time corrupted every solid it wrote back out (measured on
  `lib/libredwg/test/test-data/2007/ATMOS-DC22S.dwg`). The new
  `uncad_3dsolid_sab_to_sat_text` shim in `libredwg-sys` converts on a shallow copy, so
  `parse()` has no side effect on `Dwg_Data`.
- After refreshing `vendor/libredwg/` with `scripts/sync-libredwg-vendor.sh`, an
  incremental build reused stale C objects and a stale `bindings.rs`. `build.rs` now
  registers the whole vendor directory with `cargo:rerun-if-changed`.
- `uncad::tables::convert_tables` was `pub`, leaking a `*mut Dwg_Data` entry point that
  bypasses the global lock into the public API. Lowered to `pub(crate)`.

### Changed

- `Tables::{layers, block_records, mlinestyles}` moved from `HashMap` to `BTreeMap` (a
  public field type change). Iteration and JSON key order are now deterministic, so the
  same file always produces the same JSON.
- **Renamed, breaking**: the `render_model` module is now `model`, and its `RenderEntity`
  enum is now `Entity` (re-exported as `uncad::Entity`). `LeaderEntity`'s
  `is_arrowhead_enabled` field is now `has_arrowhead` and `LightEntity`'s
  `target_is_meaningful` is now `has_target` -- both are serde field names, so the JSON
  changes with them. `ToSvgResult`/`ToPngResult`'s `unsupported_entity_types` is now
  `unsupported_types`. `Entity::Polyline3D`'s type name and JSON tag changed from
  `"POLYLINE3D"` to `"POLYLINE_3D"`, matching `"POLYLINE_2D"`/`"POLYLINE_PFACE"`.
- The CLI's usage text and messages are in English, matching the rest of the project.
- `MTextEntity::rotation`'s rustdoc said the value was derived from `x_axis_dir`, which the
  code never did; corrected to "currently always 0".

### Docs

- README, `docs/ARCHITECTURE.md`, `docs/CAVEATS.md` and this changelog are in English.
- `svg.rs` was split into `svg/format.rs` (number and string formatting), `svg/hatch.rs`
  (HATCH fills) and `svg/bounds.rs` (viewBox and outlier trim), leaving the renderer
  itself in `svg.rs`.
- Comments no longer refer to the retired JavaScript/WASM predecessor this crate was
  originally ported from; the reasoning they carried is kept, the archaeology is not.
- Recorded that the `lib/libredwg` submodule is a precondition of the tests, not of the
  build, across README, ARCHITECTURE, CAVEATS and the test comments. Corrected the
  vendored file count to 112, fixed `samples/README.md` pointing at a nonexistent
  `tests/dxf_minimal.rs`, refreshed CAVEATS' test counts and CI job list, and cleaned up
  stale paths, versions and organization names in `config.h`.
- Recorded measured upstream behavior: LibreDWG's DXF reader recovers 1 of 60 entities
  from a drawing its own DXF writer produced (CAVEATS, "DXF reading").

## [0.1.0] - 2026-08-24

- First public release on crates.io (`libredwg-sys`, `uncad`, `uncad-cli`).
