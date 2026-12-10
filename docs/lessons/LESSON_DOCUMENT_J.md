# Lesson card J: assets, figures and placements

Date: 2026-12-04

Seer card for the Verity rebuild, Document part. Facts only; no design advice.

- Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
  `a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. Only committed
  content was read (the working tree differs from it only under `proposals/`, not read).

## What I read

- Older system (`pubapp-*`): `pubapp-doc/src/asset.rs`, `asset_edits.rs`, `registry.rs`,
  `header.rs` (searched), `placement.rs`, `placement/resolve.rs`, `model/paint.rs` (the image
  fill type), `persistence/asset_doors.rs`, `preflight/figure_checks.rs`, and the command
  modules `set_figure_crop.rs`, `set_default_crop.rs`, `replace_figure_asset.rs`;
  `pubapp-vocabulary/src/ratio.rs`; `pubapp-harness/src/derivatives.rs`,
  `pubapp-harness/src/routes/assets.rs` (the relink route and relink scan);
  `pubapp-import/src/idml.rs`, `idml/apply.rs`, `idml/spread.rs`, `ocr.rs` (searched).
- Tests read: `pubapp-doc/tests/p6.rs`, `pubapp-doc/tests/registry.rs` (names and the recipe
  case), `pubapp-harness/src/tests.rs` (relink scan test names only).
- Newer engine (`verity-*`): `verity-engine/src/pictures.rs`, `project.rs` (picture edits and
  the whole-project check), `ids.rs`; `verity-package/src/pictures.rs`, `verity-package/src/
  lib.rs` (save); `verity-journal/src/seal_form.rs` (the hash); `verity-shell/src/native/
  pictures.rs`, `picture_panel.rs`, `new_engine.rs` (one test), `source_import.rs` (tests,
  searched); `verity-shell/src/pdf_import/paint.rs`.
- Notes: `archive/PUBAPP_IMAGE_STRESS_UNIT.md`, `archive/PUBAPP_IMAGES_WORK_UNIT.md`,
  `archive/PUBAPP_ASSET_TREATMENT_PROPOSAL.md`, `archive/PUBAPP_ASSET_DOCUMENTS_PROPOSAL.md`
  (searched); `PUBAPP_OPEN_FINDINGS.md` rows P8-53, P8-54, P8-55, P8-151, P8-169, P8-357,
  P8-572, P8-770; commit `1785c7ad7` ("Slice 53 ...") by its message.
- A note named LINK_REPAIR_DESIGN: **not found** (searched every committed `.md` file for
  "link repair", "LINK_REPAIR" and "linked pictures").
- No worktree or other branch was read. No build or test was run.

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test's body or name; [note] a
comment, document, ledger row or commit message. Ledger status is as printed in the row at
this commit (the sweep tool was not run).

Old words used below, given once:

- **asset** (older system): one registry record for one set of picture bytes. **figure**: a
  picture placed in the text flow; its stored half is `FigureIntent`. **origin**: the path a
  picture's bytes were imported from, remembered but never depended on. **witness**: a small
  thumbnail (cap 32 KiB) kept to show what a picture looked like if its bytes go missing.
  **derivative**: a disposable down-scaled copy for the screen. **composite**: a real new
  asset made by applying an edit stack to a source asset.
- **picture** (newer engine): one placed image object. **original**: the source file a
  picture was made from, held embedded, linked by path, or both. **fit**: where the whole
  image sits against the picture's frame ("placed by frame and content").

## L56. How an asset was held, told apart, deduplicated, and shared

### Older system

- **Where the bytes lived.** Each asset's bytes were copied into the package folder at
  import, in a file under `assets/` named by the content digest and the format's extension;
  a caller's file name never became a path [code: `AssetRecord::stored_as`, `import_bytes`].
  The origin path was kept only as a remembered fact [code: the `origin` field's comment].
  The registry's list of assets was a manifest file in the package [code: `write_manifest`
  callers in `asset_doors.rs`].
- **How told apart.** Each asset had an id minted from a counter as the word "asset-" plus a
  four-digit ordinal, never reused in one registry [code: `mint_id`; `next_ordinal`'s
  comment]. Its digest was BLAKE3 over the bytes, written with a "blake3-" prefix and cut to
  32 hex characters (128 bits) [code: `DIGEST_PREFIX`, `DIGEST_HEX_LEN`, `digest_of`].
- **Two assets of the same contents.** Importing the same bytes twice returned the first id
  and changed nothing; the first import's origin was kept [code: the digest index in
  `import_bytes`; test `registry::importing_the_same_bytes_twice_returns_one_id`, and
  `registry::bytes_and_path_imports_dedupe_to_one_id`, both in `pubapp-doc/tests/`].
  A replacement whose bytes already belonged to another asset was refused by name
  (`ReplacementDuplicates`) [code: `AssetRegistry::replace`].
- **Placeholders** (a declared size with no bytes): the digest was taken over a declaration
  that includes the new id, so two placeholders of the same shape were two assets [code:
  `declare_placeholder`; test `registry::placeholders_of_the_same_shape_stay_distinct`].
- **Two of the same name.** Names played no part in identity: two files with one name and
  different bytes were two assets. In relink repair, "names are candidates, digests are
  answers": the relink scan listed files whose digest matched first and files whose name
  matched after them, and the relink itself accepted only identical bytes [code:
  `relink_candidates` in `routes/assets.rs`, `AssetRegistry::relink`; tests
  `the_relink_scan_ranks_digest_matches_ahead_of_name_matches` in `pubapp-harness/src/tests.rs`,
  `registry::a_relink_to_different_bytes_refuses_naming_both_digests`].
- **A missing file.** Two separate states [code: `LinkState`, `PackageState` in `asset.rs`]:
  - Origin gone: `LinkState::Missing`. Not an emergency; the package copy still composes and
    exports; what is lost is the ability to update. Shown to the reader; an up-to-date or
    embedded link is shown as nothing [code + note: comments on `LinkState`].
  - Package copy gone: `PackageState::Missing`, a blocking preflight finding
    "package-bytes-missing"; package copy with other bytes: `Altered`, also blocking [code:
    `asset_record` in `figure_checks.rs`; test
    `p6::missing_package_bytes_block_export_without_moving_the_layout`].
    - Only a file that goes while the document is open comes to this (corrected 2026-12-10 by
      cross-check). If any listed picture's file is gone from the save's folder at opening, the
      whole save is refused, whether a page uses the picture or not [code: `read_manifest` in
      `pubapp-doc/src/package.rs`; test `a_missing_package_copy_refuses_the_open_by_name`,
      `tests/asset_fixture.rs`]. A file with other bytes does open.
  - Fault: the package copy's bytes were once never re-hashed after open, so a swapped
    picture passed every check. Row **P8-53**, CLOSED 2026-08-04 by adding `PackageState`
    [note]. Row **P8-54** (CLOSED 2026-08-04): the manifest reader let two lines with one id
    collapse silently and let one id value overflow the ordinal recovery [note].
  - Fault: an upload was given a made-up origin in a temp folder, so a cleared temp folder
    turned intact pictures "missing" with a remedy nothing could satisfy. Row **P8-55**
    [note]; the bytes door `import_bytes` with no origin was the answer [code comment].
  - Fault: the IDML import carried no placed picture at all, only a named loss per picture
    link, so a relink had nothing to act on. Row **P8-572**, SHOULD FIX [note; code
    comment in `idml/apply.rs`].
- **One picture in several places.** One asset, shared [code: dedupe above]. Each figure
  that wore it stored its own `FigureIntent` [code: `placement.rs`]: a snapshot
  (`FigureAsset`) of the asset id, digest, and width and height in pixels as last sized; a
  named size (full, half or quarter column, full height, exact aspect); alt text; an
  optional link to its caption block; an optional measured sizing basis; an optional crop
  mode exception; an optional focal point. No point sizes were stored [code comment].
- A shape could also be filled with a picture (`ImageFill`): it stored the asset id, a crop
  mode and an optional focal point, but **no digest** [code: `model/paint.rs`]. Fault: a
  shape-image rescue accepted different bytes under the same id, because neither the fill
  nor the state hash named the digest. Row **P8-770**, SHOULD FIX (repaired, kept open for
  closure evidence); controls named in the row include
  `shape_rescue_checks_source_images_in_edits_reversals_and_live_fills` [note].
- Limits: a declared size above 65,535 pixels per axis: **error** (`IntrinsicOutOfRange`)
  [code: `MAX_INTRINSIC_PX`]. A zero size: **error** (a pixel dimension cannot hold zero)
  [code: `PixelDimension`; test `a_pixel_dimension_is_exact_ordered_hashable_and_never_zero`].
  The id counter is an unsigned 32-bit number raised by plain addition with no check in
  `mint_id` [code]; the workspace release profile sets no overflow check [code: root
  `Cargo.toml`], so at the top a debug build would **panic** and a release build would
  **wrap**; no test reaches it (not found). On open, the manifest reader refuses the top
  ordinal and the restore helper saturates [note: P8-54; code comment in `insert_restored`].

### Newer engine

- **Where the bytes lived.** Inside the one package file. On save, every picture byte set
  named by any journal record whose original is embedded (and each fit's mask and each
  stored colour profile, and each carried preview) was written once as a sealed blob, one
  per digest [code: the save in `verity-package/src/lib.rs`; `StoredPictures` in
  `pictures.rs`]. An embedded picture whose bytes were not at hand stopped the save with an
  **error** (`MissingPictureData`) [code]. A linked original was held as a path string only;
  a relative path was resolved against a link base kept across Save As [code:
  `StoredPictures::link_base`; test below].
- **How told apart.** Bytes by digest: BLAKE3 over the whole file, 32 bytes [code:
  `seal_bytes`]. Reading stored bytes back re-checked the digest and gave nothing on a
  mismatch [code: `StoredPictures::get`].
- **Two of the same contents.** One stored blob (keyed by digest) [code]. **But** each
  picture added got a new picture id and a new asset id; the whole-project check refuses
  two pictures sharing one asset id [code: `Project::edit_picture` add arm; the check that
  raises `InvalidPicture` in `project.rs`]. So the asset id names one appearance, not the
  bytes.
- **Two of the same name.** Names played no part; the locator string is per picture. A
  relink to a file with other bytes was refused unless the person chose Update [code:
  `prepare`, the source arm, in `verity-shell/src/native/pictures.rs`].
- **A missing file.** Status words: "Original verified", "Original missing", "Source file
  changed", "Original could not be read or verified" [code: `PictureSourceStatus::label`].
  Full-quality output (export) refused a picture whose original could not be verified, even
  when a preview was carried; the screen fell back to a carried or local preview [code:
  `verified_original`, `fallback`; test, in module `verity_shell::native::new_engine::tests`,
  `native_pictures_keep_their_storage_choices_geometry_and_witness_across_save_as`]. With no
  preview either, it fills the frame with a pattern that means missing (corrected 2026-12-10 by
  cross-check) [code: `Pictures::draw`; test, in `native/words.rs`,
  `a_picture_with_no_image_fills_its_frame_with_the_missing_pattern`].
- **One picture in several places.** One stored blob, but a separate picture record per
  place, each with its own full input [code: `PictureInput`]: frame rectangle, crop, pixel
  size, digest, original (embedded, linked or both, with path), preview choice, colour
  profile, optional fit; plus its own rotation [code: `Picture`].
- Limits: a file over 64 MiB: **error** (read as damaged) [code: `MAX_IMAGE_BYTES`,
  `read_image_source`]. A decoded side over 16,384 pixels or an allocation over 128 MiB:
  **error** at decode [code: `original_decoder`]. Only PNG and JPEG: **error** otherwise
  [code]. A path over 32,768 bytes or holding a zero byte: **error** (invalid picture)
  [code: `PictureInput::valid`]. Id counters at their limit: **error** (`Exhausted`), never
  wrap, never panic [code + doc comment: `IdMaker` in `ids.rs`].

## L57. How a crop was stored, and how natural size was found

### Older system: three different crops, none a box in points

- **Figure crop: a mode, not a box.** `CropMode` had two values, fit (show every pixel, leave
  space) and cover (fill the box, clip, disclose) [code: `placement.rs`]. A publication
  default plus an optional per-figure exception [code: `effective_crop`,
  `SetDefaultCrop`, `SetFigureCrop`]. A note called it a two-valued placeholder for a real
  crop model [note: `PUBAPP_ASSET_TREATMENT_PROPOSAL.md`].
- **Focal point** aims a cover crop: two unsigned 16-bit numbers in thousandths of the
  picture (0 to 1000 each, from the top-left), plus a non-empty word for who set it; out of
  range or empty: **error** [code: `FocalPoint::new`]. Absent meant centred [code].
- **The cover window** was computed on each resolve, not stored: in 64-bit floating points,
  each length cut toward zero at the thousandth of a point [code: `cover_window`,
  `truncate_points`]. The hidden share on each axis was disclosed as a preflight info
  "figure-cropped" [code: `figure_checks.rs`; test
  `p6::crop_and_placeholder_preflight_are_derived_and_superseded_pages_withdraw`].
- **Asset recipe crop** (a derived asset): four 64-bit floats, x, y, width and height as
  shares of the picture (the unit square), rounded to four decimals, ties away from zero,
  **before** the guard; width and height must exceed 0.005; refused otherwise with an
  **error** [code: `AssetRecipe::new`, `canonical_precision`]. Written as text in the
  manifest [code: `canonical`, `parse`]. Fault: a crop admitted at full precision could be
  written as one its own reader refused, so the package would not open; band 0.005 to
  0.005050, 1,570 of 2,814,169 sampled crops. Row **P8-357**, CLOSED 2026-11-12; held by
  `registry::every_admitted_recipe_survives_its_own_canonical_form` [note + test].
- **Edit-stack crop** (`AssetOperation::Crop`): four `RatioUnit` values, each the 64-bit
  float as given, admitted only in 0 to 1 [code: `asset_edits.rs`,
  `pubapp-vocabulary/src/ratio.rs`]. The sum test was made as the floats add, so a stored
  crop that passed stays passing [code comment]. A full-frame crop: **error** (edits nothing)
  [code + test `the_v46_operations_refuse_by_their_own_validators`]. Stack over 32 steps:
  **error** [code: `MAX_STACK_OPS`].
- **Where the crop met pixels.** Turned into whole pixels by multiplying the share by the
  pixel count and rounding (half away from zero), each extent at least 1 pixel and clamped
  inside the picture [code: `RatioUnit::materialised_px`, `apply_recipe` and the stack
  painter in `derivatives.rs`]. The code calls this the compatibility rule and keeps an
  exact rule (`RatioUnit::of`) unused for it, because a changed rounding would change the
  composite's bytes, miss its record and strand a figure [code comment].
- **Natural size.** Resolution (dpi or ppi) was **never read**: the header reader takes
  width, height, format and orientation only [code: `header.rs`]. Width and height were
  taken as presented, swapped for an orientation tag that turns the picture [code:
  `Intrinsic`, `header.rs`]. Fault: PNG orientation was ignored while JPEG's was read.
  Row **P8-169**, CLOSED 2026-08-10 [note].
- A figure's size came from the column, not the pixels: width is the named share (1, 1/2
  or 1/4) of the column width, height is width over the pixel aspect, each cut toward zero
  at the thousandth of a point; full height uses whole text lines from the sizing basis
  [code: `resolve_box`]. Too tall for the text area: **error** naming the sizes that fit
  [code: `FigureTooTall`].
- Effective resolution was computed only for a warning: pixel width over the drawn width in
  inches (points over 72), warned below 300 ppi, stored nowhere [code: `figure_checks.rs`,
  `MIN_EFFECTIVE_PPI`]. The OCR door declined to turn a scan's pixels into points with no
  declared dpi [note: comment in `pubapp-import/src/ocr.rs`].

### Newer engine

- **Crop:** a box in the picture's own pixels, after orientation is applied: left, top,
  right, bottom, each an unsigned 32-bit number; must have left below right, top below
  bottom, and lie inside the pixel size [code: `PictureInput`, `valid`].
- **Fit** (frame and content placement): left, top, width and height of the whole image
  against the frame, each a `Length` (signed 64-bit, 50,800 units per point), plus two
  mirror flags and an optional mask digest [code: `PictureFit`]. A picture with a fit must
  keep its crop at the whole image, and some part must show [code: `valid`]. A crop
  change on a fitted picture was refused in the shell [code: geometry arm of `prepare`].
- **Natural size.** Resolution was **never read** (no dpi or ppi read found in any
  `verity-*` source). A picture added from a file was given a frame half the page wide and
  half the page high at most, keeping the pixel aspect by whole-number cross-multiplication
  in 128 bits, cut toward zero, at least 1 unit, placed a quarter page in [code: add arm
  of `prepare`]. A picture taken from a PDF took its rectangle from where the PDF paints
  it, each edge rounded to the grid once [code comment: `own_image` in
  `pdf_import/paint.rs`].

## L58. What a replacement kept, lost or got wrong

### Older system

- **Relink** never changed the picture: only identical bytes were accepted, and only the
  origin path changed; a mismatch was an **error** carrying both digests, which the route
  sent as a conflict (HTTP 409) so the dialog could offer the rebind instead [code:
  `AssetRegistry::relink`, `p6_relink_reply`; tests
  `registry::a_relink_to_identical_bytes_rewrites_the_origin`,
  `asset_fixture::a_durable_relink_survives_reopen_and_the_witness_stays_out_of_the_manifest`].
  Relink was a manifest fact: no journal entry, no revision, no undo [code comment:
  `relink_asset`].
- **Replace** (`ReplaceFigureAsset`): the new file was imported as a **new asset id**, and
  every figure wearing the old id was moved to it in one revision; undo restored every old
  snapshot [code: `replace_figure_asset` door and command; test
  `p6::replacement_rebinds_every_use_once_and_undo_restores_all_snapshots`, which replaces a
  1200 by 800 picture with an 800 by 1200 one].
- **Kept:** the figure's place in the flow (block), named size, alt text, caption link,
  sizing basis, crop mode exception and focal point; only the asset snapshot is swapped
  [code: `FigureIntent::replace_asset`].
- **Recomputed:** the box. Height follows the new aspect; if any figure would no longer fit
  the text area the whole replace was refused with an **error** and the registry rolled
  back [code: the command's validate re-resolves each wearer; the door restores the prior
  registry on a command refusal].
- **Went wrong or unchecked:**
  - The focal point was kept as thousandths of the new picture, so it could aim at a
    different subject; no check was found [code; search of `figure_checks.rs`].
  - Shape image fills wearing the old asset were not rebound: the command walks figures
    only [code: `replace_figure_asset.rs` filters `figures()`].
  - Fault class named in a note: before the layout digest covered the asset digest, a byte
    swap to another aspect left box, digest and revision unchanged while the page showed a
    distorted picture [note: `PUBAPP_IMAGES_WORK_UNIT.md`].
- **Shown:** "figure-aspect-drift", a warning when a figure's snapshot (digest or pixel
  size) disagrees with the registry record of the same id [code: `asset_record`]. An
  ordinary replace writes a matching new snapshot, so it does not fire there [code]; it
  catches bytes changed under one id, as by `AssetRegistry::replace`, whose only caller
  found is a test (`asset_robustness.rs`) [test]. "asset-modified" warns when the origin
  now hashes differently [code]. No before-and-after view of a replacement was found
  (searched `figure_checks.rs`, `asset_doors.rs`, `routes/assets.rs`).
- **Marks drawn on top:** **not found** as a thing attached to a picture (searched
  `pubapp-doc/src` for annotation and caption links; marks there are text marks).

### Newer engine (`PictureWork::Source` in `verity-shell/src/native/pictures.rs`)

- Acts on **one picture**; other pictures holding the same bytes are untouched [code].
- **Relink** (no update): a file with other bytes is an **error** telling the person to
  choose Update [code; test named in L56].
- **Update** to other bytes [code; same test]:
  - Kept: the frame rectangle (asserted by the test), the rotation, the embed or link
    choice (the path is re-recorded, relative where possible).
  - Crop: if the saved pixel box still lies inside the new image it is **kept as the same
    pixel numbers** with no review, and the panel says the saved crop fits [code:
    `compare_crop` returns nothing; `picture_panel.rs`]. If it does not fit, the update is
    an **error** until the person previews; the panel then shows the saved and the proposed
    crop as numbers and as two preview images, and the accepted update resets the crop to
    the whole new image [code; test asserts crop becomes 0, 0, 8, 8]. The preview is pinned
    by digest: a file changed after preview is an **error** [test].
  - Changed: pixel size, digest and colour profile are taken from the new file; a carried
    preview is dropped (set to off) when the digest changes [code].
  - A fitted picture's crop is set to the whole new image, but its fit (left, top, width,
    height) is left as it was, so an image of another shape is drawn into the old fit's
    width and height [code]. No test was found that updates a fitted picture (searched all
    `PictureWork::Source` uses in `verity-shell/src`).
  - Undo restores the old input exactly [test].
- **Captions and marks drawn on top:** **not found** (no caption field on a picture; no
  mention of caption in `verity-engine/src`; nothing ties another object to a picture).
