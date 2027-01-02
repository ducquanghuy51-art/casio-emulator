#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

//! Headless, zero-dependency, deterministic core engine for the **Casio fx-580VN X**
//! scientific calculator.
//!
//! Hardware data (50 keys, 12 MENU modes, 47 CODATA 2014 constants, 40 NIST SP 811
//! metric conversions, 10 error codes, 17 LCD status indicators, SETUP & OPTN trees)
//! is compiled directly from `casio-fx580vnx-kb/02-core-data/` via `build.rs`.

pub mod conformance;
pub mod controller;
pub mod float_text;
pub mod formatter;
pub mod json;
pub mod kernel;
pub mod modes;
pub mod parser;
pub mod ssot;
pub mod state;
pub mod types;

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
