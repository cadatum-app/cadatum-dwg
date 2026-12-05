# cadatum-dwg

A fast, standalone Rust **DWG library (`cadatum-dwg`)** and **DWG-to-DXF command-line converter (`cadatum-dwg2dxf`)** licensed under **MPL-2.0**.

Derived from [acadrust 0.6.6](https://github.com/hakanaktt/acadrust) (commit `5d5c482`) with production-hardened R2018 DXF output compatibility, UTF-8 block-name safety, and bounded recovery for real-world civil and engineering drawings. See [NOTICE.md](NOTICE.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for full provenance and third-party attributions.

## Workspace Layout

- `cadatum-dwg/` — Rust library (`cadatum_dwg`) for reading DWG/DXF and writing clean R2018 ASCII DXF.
- `cadatum-dwg2dxf/` — Standalone CLI binary that converts one DWG drawing to an R2018 ASCII DXF and prints structured JSON statistics.

## Quick Start

### Build

Requires Rust 1.80+ (`cargo`):

```bash
cargo build --release -p cadatum-dwg2dxf
```

The compiled binary is written to `target/release/cadatum-dwg2dxf` (`cadatum-dwg2dxf.exe` on Windows).

### Convert a DWG to DXF

```bash
cadatum-dwg2dxf <input.dwg> <output.dxf>
```

On success, `cadatum-dwg2dxf` writes an R2018 (`AC1032`) ASCII DXF atomically (no partial output left behind on failure) and prints a single JSON statistics line to `stdout`:

```json
{"input":"plan.dwg","output":"plan.dxf","source_version":"AC1032","target_version":"AC1032","entities":1420,"layers":24,"block_records":18,"read_ms":14.210,"write_ms":9.840,"total_ms":24.105}
```

If strict reading fails on a drawing with minor corrupt object records (for example, a damaged XRECORD or proxy), `cadatum-dwg2dxf` automatically attempts bounded recovery (up to **2%** skipped records) and includes `"recovered":true` plus skip counts in the JSON output. Beyond the 2% limit, it fails closed with exit code `3`.

### Exit Codes

| Code | Meaning |
| :---: | :--- |
| `0` | Success (DXF written and verified) |
| `2` | Invalid command-line usage |
| `3` | Unreadable DWG (strict read failed and recovery failed or exceeded the 2% skipped-record cap) |
| `4` | Failed to write output DXF |

## Running Tests

Use the **debug profile** for tests (the release profile enables LTO and is slow for compiling 130+ integration test binaries):

```bash
cargo test --no-fail-fast
```

## Contributing

Contributions, bug fixes, and synthetic DWG/DXF regression tests are very welcome! Because this project is licensed under **MPL-2.0**, improvements to existing files stay open for everyone while allowing companies to invoke the CLI or pair the library cleanly alongside proprietary software.

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines, good first contribution areas, and fixture rules.

## Security

Please report security issues or crash-inducing DWG inputs responsibly—see [SECURITY.md](SECURITY.md).

## License

Licensed under the **Mozilla Public License 2.0** — see [LICENSE](LICENSE).  
Third-party attributions (including MIT-licensed portions ported from ACadSharp) are documented in [NOTICE.md](NOTICE.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
