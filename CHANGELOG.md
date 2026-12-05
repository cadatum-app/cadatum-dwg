# Changelog

All notable changes to `cadatum-dwg` and `cadatum-dwg2dxf` are documented here.

## v0.1.0

Initial standalone MPL-2.0 open-source release of `cadatum-dwg` (library) and `cadatum-dwg2dxf` (CLI), derived from **acadrust 0.6.6** (`5d5c482`) with MIT-licensed ACadSharp portions (see `NOTICE.md` and `THIRD_PARTY_NOTICES.md`).

### Highlights
- **Standalone R2018 DXF CLI (`cadatum-dwg2dxf`):** Atomic output writing, structured JSON conversion metrics, and explicit fail-closed exit codes (`0`, `2`, `3`, `4`).
- **AutoCAD Load & Audit Compatibility:** Clean R2018 writer conventions (MTEXT background-fill tag order, degrees for hatch elliptic edges, caret escaping, 16-digit reals, owner integrity, parent layer inheritance, and regression coverage in `tests/cadatum_output_compat.rs`).
- **UTF-8 Multi-Byte Block-Name Safety:** Fixed slice panic in `is_dimension_block_name` when purging unreferenced anonymous dimension blocks in drawings containing non-ASCII block names.
- **Bounded DWG Recovery:** `cadatum-dwg2dxf` attempts strict reading first and falls back to recovery mode only when at most 2% of source object records are skipped, reporting skipped counts in its JSON output.
- **Cross-Platform Release Packaging:** Automated Windows x64 and Linux x64 CLI archives with `LICENSE`, `NOTICE.md`, `THIRD_PARTY_NOTICES.md`, and `SHA256SUMS.txt`.
