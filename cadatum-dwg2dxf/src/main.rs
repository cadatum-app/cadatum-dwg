//! `cadatum-dwg2dxf <input.dwg> <output.dxf>`
//!
//! Converts one DWG drawing to an R2018 ASCII DXF. On success it prints one
//! JSON line of statistics to stdout and exits 0. Failures go to stderr with
//! a distinct exit code, and no partial output file is left behind:
//!
//! - 2: usage error
//! - 3: the input could not be read as a DWG drawing
//! - 4: the DXF could not be written

use cadatum_dwg::{DwgReader, DxfVersion, DxfWriter};
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

const EXIT_USAGE: u8 = 2;
const EXIT_READ: u8 = 3;
const EXIT_WRITE: u8 = 4;
/// Recovery output is used only when it skipped at most this share of the
/// drawing's object records; beyond that the drawing is reported unreadable.
const MAX_RECOVERED_SKIP_FRACTION: f64 = 0.02;

fn json_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && args[1] == "--version" {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.len() != 3 {
        eprintln!("Usage: cadatum-dwg2dxf <input.dwg> <output.dxf>");
        return ExitCode::from(EXIT_USAGE);
    }

    let input = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    let is_dwg = input
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case("dwg"));
    if !is_dwg {
        eprintln!("input is not a .dwg file: {}", input.display());
        return ExitCode::from(EXIT_USAGE);
    }

    let started = Instant::now();
    // Strict first: a clean read is the normal case and must stay byte-for-byte
    // what it was. Strict mode refuses the whole drawing when any one object
    // record fails to decode, though, and real drawings carry the odd corrupt
    // record (an XRECORD or proxy with a bad array count, a truncated stream)
    // in an otherwise intact file. Then retry in recovery mode, which skips the
    // bad records -- the same thing AutoCAD's RECOVER does -- and say so in the
    // statistics, unless so much was skipped that the drawing is not trustworthy.
    let mut recovery = String::new();
    let document = match DwgReader::from_file(input).and_then(|mut reader| reader.read()) {
        Ok(document) => document,
        Err(strict_error) => {
            match DwgReader::from_file(input).and_then(|mut reader| reader.recover()) {
                Ok(outcome) => {
                    let stats = &outcome.stats;
                    let total = stats.source_records.max(1);
                    let skipped = stats.skipped_source_records;
                    if skipped as f64 > MAX_RECOVERED_SKIP_FRACTION * total as f64 {
                        eprintln!(
                            "could not read DWG: {strict_error} (recovery skipped {skipped} of {total} records, above the {:.0}% limit)",
                            MAX_RECOVERED_SKIP_FRACTION * 100.0
                        );
                        return ExitCode::from(EXIT_READ);
                    }
                    eprintln!("recovered DWG after strict read failed: {strict_error}; skipped {skipped} of {total} records");
                    recovery = format!(
                        ",\"recovered\":true,\"skipped_records\":{skipped},\"source_records\":{total},\"strict_error\":\"{}\"",
                        json_escape(&strict_error.to_string())
                    );
                    outcome.document
                }
                Err(_) => {
                    eprintln!("could not read DWG: {strict_error}");
                    return ExitCode::from(EXIT_READ);
                }
            }
        }
    };
    let read_ms = started.elapsed().as_secs_f64() * 1000.0;

    let write_started = Instant::now();
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("could not create output directory: {error}");
            return ExitCode::from(EXIT_WRITE);
        }
    }
    if let Err(error) = DxfWriter::new(&document)
        .with_version(DxfVersion::AC1032)
        .write_to_file(output)
    {
        let _ = fs::remove_file(output);
        eprintln!("could not write DXF: {error}");
        return ExitCode::from(EXIT_WRITE);
    }
    let write_ms = write_started.elapsed().as_secs_f64() * 1000.0;

    println!(
        "{{\"input\":\"{}\",\"output\":\"{}\",\"source_version\":\"{:?}\",\"target_version\":\"AC1032\",\"entities\":{},\"layers\":{},\"block_records\":{},\"read_ms\":{:.3},\"write_ms\":{:.3},\"total_ms\":{:.3}{}}}",
        json_escape(&input.display().to_string()),
        json_escape(&output.display().to_string()),
        document.version,
        document.entities().count(),
        document.layers.iter().count(),
        document.block_records.iter().count(),
        read_ms,
        write_ms,
        started.elapsed().as_secs_f64() * 1000.0,
        recovery,
    );
    ExitCode::SUCCESS
}
