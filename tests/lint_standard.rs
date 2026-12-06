//! Regression coverage for the lint standard checker and its mutation tests.

use std::process::Command;

#[test]
fn given_report_replays_when_inspected_then_no_lint_exceptions_remain() {
    let source = include_str!("../examples/validation_report.rs");
    let (_, replays) = source
        .split_once("type Entry =")
        .expect("report entry type");
    assert!(!replays.contains("#[expect("));
}

fn python(arguments: &[&str]) {
    let output = Command::new("python3")
        .arg("-I")
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Python is required by the project gate");
    assert!(
        output.status.success(),
        "checker failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_standard_tree_when_checked_then_configuration_and_baselines_match() {
    python(&["tools/lint/check_lints.py"]);
}

#[test]
fn given_valid_copy_when_lint_rules_are_weakened_then_mutations_are_rejected() {
    python(&["tools/lint/check_lints.py", "--self-test"]);
}

#[test]
fn given_attribute_strings_when_counted_then_only_lint_directives_count() {
    python(&[
        "-c",
        r#"
import runpy
checker = runpy.run_path('tools/lint/check_lints.py')
cases = [
    ('#[doc = "allow(dead_code)"]', 0, False),
    ('#[doc = "expect(dead_code)"]', 0, False),
    ('#[expect(dead_code, reason = "allow(dead_code) is forbidden")]', 1, False),
    ('#[expect(dead_code, reason = "expect(unused_imports)")]', 1, False),
    ('#[cfg_attr(test, expect(dead_code, unused_imports, reason = "x"))]', 2, False),
    ('#[cfg_attr(test, allow(dead_code))]', 0, True),
    ('#[expect(dead_code)]', 1, True),
    ('/* outer /* inner */ #[allow(dead_code)] */', 0, False),
]
for source, expected_count, expected_fault in cases:
    faults = []
    count = checker['rust_exceptions'](source, 'src/probe.rs', faults)
    assert (count, bool(faults)) == (expected_count, expected_fault), (source, count, faults)
"#,
    ]);
}
