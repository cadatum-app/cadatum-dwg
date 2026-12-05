# Contributing to cadatum-dwg

Thank you for helping improve `cadatum-dwg`! We built this repository under **MPL-2.0** so engineering teams and CAD developers can share DWG/DXF compatibility fixes openly while still using the tool safely in commercial workflows.

## Getting Started

1. Fork the repository and create a focused feature branch (`fix/...`, `feat/...`, `test/...`).
2. Run the full test suite (use debug mode so builds stay fast):
   ```bash
   cargo test --no-fail-fast
   ```
3. Make sure the release CLI still compiles cleanly:
   ```bash
   cargo build --release -p cadatum-dwg2dxf
   ```

## Important Rules for Pull Requests

- **Synthetic test fixtures only.** Never commit proprietary, client, or copyrighted `.dwg` / `.dxf` drawings. Keep regression fixtures small, minimal, and synthetic (generated in code or from clean scratch drawings).
- **Clean-room DWG compatibility only.** Do not copy code from proprietary SDKs or GPL-incompatible sources. Keep all attributions accurate in `NOTICE.md` and `THIRD_PARTY_NOTICES.md`.
- **Add a regression test.** For parser or writer fixes, add a unit test or an entry in `cadatum-dwg/tests/cadatum_output_compat.rs` that reproduces the issue and passes with your fix.
- **Keep `cadatum-dwg2dxf` fail-closed.** Never silently drop large chunks of a drawing without an explicit refusal or recovery bound.

## High-Impact Areas for Contributions

- **AutoCAD R2018 DXF load & audit compatibility** (for example, MTEXT formatting edge cases, dimension styles, and hatch boundaries).
- **Graceful DWG recovery** on malformed XRECORDs, proxy objects, and multi-byte/non-ASCII symbol table names.
- **Performance & fuzzing** on large civil/architectural drawings.
- **Cross-platform packaging** (Linux, Windows, macOS release automation).

## License of Contributions

All contributions to files in this repository are licensed under the **Mozilla Public License 2.0** (`LICENSE`), matching the repository license.
