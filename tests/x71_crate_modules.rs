//! X71: `src/lib.rs` declares the empty modules `steam` and `solar`.

use std::fs;

fn read(p: &str) -> String {
    fs::read_to_string(format!("{}/{p}", env!("CARGO_MANIFEST_DIR"))).expect("read file")
}

#[test]
fn lib_rs_declares_steam_and_solar() {
    let lib = read("src/lib.rs");
    assert_eq!(lib.matches("pub mod steam;\n").count(), 1);
    assert_eq!(lib.matches("pub mod solar;\n").count(), 1);
}

#[test]
fn new_module_files_hold_only_a_module_doc() {
    for name in ["steam", "solar"] {
        let text = read(&format!("src/{name}.rs"));
        assert!(text.contains("This module is empty on purpose"));
        assert!(text.contains("The functions are not written yet."));
        for line in text.lines() {
            assert!(line.starts_with("//!"), "{name}: non-doc line {line:?}");
        }
    }
}
