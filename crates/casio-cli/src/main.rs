#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

//! Minimal headless CLI for inspecting SSOT data, running JSON-RPC test sessions,
//! and quick backend debugging without any frontend overhead.

use std::env;
use std::io::{self, BufRead, Write};

use casio_core::conformance::ConformanceSession;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut session = ConformanceSession::new();

    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => {
            println!("casio-cli {} ({})", casio_core::ENGINE_VERSION, casio_core::ssot::SSOT_MODEL);
        }
        Some("--ssot-summary") => {
            println!("{}", session.dispatch_json(r#"{"cmd":"ssot_summary"}"#));
        }
        Some("--json-rpc") => {
            let stdin = io::stdin();
            let mut stdout = io::stdout().lock();
            for line in stdin.lock().lines() {
                let Ok(raw) = line else {
                    break;
                };
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let resp = session.dispatch_json(trimmed);
                if writeln!(stdout, "{resp}").is_err() || stdout.flush().is_err() {
                    break;
                }
            }
        }
        _ => {
            println!("casio-cli — Headless Casio fx-580VN X backend test tool");
            println!("Usage:");
            println!("  casio-cli --version");
            println!("  casio-cli --ssot-summary");
            println!("  casio-cli --json-rpc   (reads 1 JSON command per stdin line)");
        }
    }
}
