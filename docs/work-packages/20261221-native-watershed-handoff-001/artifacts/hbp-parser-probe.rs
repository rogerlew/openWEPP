// Package-only functional probe of the frozen production HBP parser.
use openwepp_input_contract::parsers::hbp::{HbpParseOptions, parse_native_hbp_history_from_bytes};
use std::{env, fs, path::PathBuf, process};
fn main() {
    let Some(argument) = env::args_os().nth(1) else { process::exit(2) };
    let path = PathBuf::from(argument);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => { eprintln!("input: {error}"); process::exit(2); }
    };
    match parse_native_hbp_history_from_bytes(&bytes, &path, HbpParseOptions { expected_hillslope_id: Some(1) }) {
        Ok(history) => println!("ACCEPT days={} refusals={}", history.days.len(), history.days.iter().map(|day| day.refusal_receipts.len()).sum::<usize>()),
        Err(error) => { eprintln!("REJECT {error:?}"); process::exit(1); }
    }
}
