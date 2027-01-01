//! The functions of task VERIFY-UNCERTAIN-REST-1 have no `to do` in the column `reason` of their list.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 20] = [
    ("fractional", "max_ulp_error"),
    ("fractional", "signed_ulp_error"),
    ("fractional", "ulp_error"),
    ("histogram", "x_bin"),
    ("metric", "abs_error"),
    ("metric", "class"),
    ("metric", "rel_error"),
    ("score", "growth_fit"),
    ("tolerance", "first_passing"),
    ("tolerance", "min_abs"),
    ("tolerance", "min_rel"),
    ("ulp", "ulp_distance"),
    ("ulp", "ulp_size"),
    ("vector", "l1_norm"),
    ("vector", "l2_norm"),
    ("vector", "max_abs_error"),
    ("vector", "max_ulp_distance"),
    ("vector", "rel_l1_error"),
    ("vector", "rel_l2_error"),
    ("vector", "rel_max_error"),
];

#[test]
fn no_function_of_this_task_has_to_do_as_reason() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("docs/number-forms/ is absent (unpacked package): nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let path = root.join(format!("docs/number-forms/{module}.tsv"));
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: no line in the list"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
