//! Small shared utilities. Puzzle-specific parsing stays with each day.

use std::{env, fs, io, path::PathBuf};

/// Read an optional command-line input path, or a default relative to the repo.
pub fn read_input(default_path: &str) -> io::Result<String> {
    let path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(default_path));
    fs::read_to_string(path)
}
