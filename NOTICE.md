# Notice

`cadatum-dwg` is a modified fork of **acadrust 0.6.6**
(<https://github.com/hakanaktt/acadrust>, commit `5d5c482`), distributed under
the **Mozilla Public License 2.0** (`LICENSE` and `cadatum-dwg/LICENSE`).
Portions of its DWG reader and writer were ported from ACadSharp under the MIT
license; that notice is kept in `THIRD_PARTY_NOTICES.md` and
`cadatum-dwg/THIRD_PARTY_NOTICES.md`.

All source files of `cadatum-dwg` and `cadatum-dwg2dxf` are published in this
repository under MPL-2.0. Any binary release of `cadatum-dwg2dxf` ships with
`LICENSE`, `NOTICE.md`, and `THIRD_PARTY_NOTICES.md`.

## Changes from acadrust 0.6.6

- Renamed the crate to `cadatum-dwg` (library `cadatum_dwg`) and added the
  standalone `cadatum-dwg2dxf` CLI binary. Debug variables are `CADATUM_DWG_*`.
- No producer signature in written DXF or DWG files.
- DXF output follows standard R2018 writer conventions: MTEXT background-fill
  tag order, degrees for hatch elliptic edges, caret escaping, compact records
  with defaults omitted, 16-digit real numbers, and the full header variable
  set.
- DWG reader applies round-trip data (EXTNAMES, R14 dimension styles, MTEXT
  2008 text and columns), purges unreferenced anonymous dimension blocks
  (safely handling UTF-8 multi-byte block names without panicking), keeps
  third-party custom objects as proxies, and resolves current style names.
- `cadatum-dwg2dxf` tries strict DWG reading first and falls back to bounded
  recovery mode (skipping at most 2% of source object records, reporting
  recovery statistics in its JSON output) before failing closed as unreadable.
- Written output needs no audit repairs (owner integrity) and passes AutoCAD's
  load checks. Polyline vertices and face records inherit the parent's layer
  when they have none, RapidRT render settings carry the correct class
  version, and `$OSMODE` is written only when the drawing stores it.
- Regression tests are in `cadatum-dwg/tests/cadatum_output_compat.rs`.
