//! Conformance check: validate ingest-written factor/rate envelopes
//! with the Rust reader (N-02 pattern).
//!
//! Usage: cargo run --features json --example validate_factors <dir>

use std::path::PathBuf;

fn main() {
    let dir = std::env::args().nth(1).expect("usage: validate_factors <dir>");
    let mut ok = 0;
    let mut bad = 0;
    let mut files = vec![];
    for entry in std::fs::read_dir(&dir).expect("read dir") {
        files.push(entry.expect("entry").path());
    }
    files.sort();
    for f in files {
        let s = std::fs::read_to_string(&f).expect("read");
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        match factors_kit::from_envelope_str(&s) {
            Ok(series) => {
                let n = match &series {
                    factors_kit::Series::Factors(fs) => fs.days().len(),
                    factors_kit::Series::Rates(rs) => rs.points.len(),
                };
                println!("{name}: {} points", n);
                ok += 1;
            }
            Err(e) => {
                bad += 1;
                println!("FAIL {name}: {e}");
            }
        }
    }
    println!("{ok} envelopes PASS, {bad} FAIL");
    if bad > 0 {
        std::process::exit(1);
    }
}

fn candles_note() -> &'static str {
    "factors + rates"
}
