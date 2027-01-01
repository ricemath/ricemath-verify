//! Regression coverage for the lint standard checker and its mutation tests.

mod common;
#[path = "support/tool_present.rs"]
mod tool_present;

use std::process::Command;
use tool_present::tool_present;

#[test]
fn given_report_replays_when_inspected_then_no_lint_exceptions_remain() {
    let source = include_str!("../examples/validation_report.rs");
    assert!(!source.contains("#[expect("));
}

fn python(arguments: &[&str]) {
    if !tool_present("python3", "--version") {
        return;
    }
    let Ok(output) = Command::new("python3")
        .arg("-I")
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        println!("SKIP: python3 cannot start");
        return;
    };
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

#[test]
fn given_no_ruff_when_lint_checker_runs_then_it_reports_missing_tool() {
    python(&[
        "-c",
        r"
import runpy
checker = runpy.run_path('tools/lint/check_lints.py')
checker['shutil'].which = lambda _: None
try:
    checker['ruff_pairs'](checker['ROOT'])
except ValueError as error:
    assert str(error) == 'MISSING TOOL: ruff', error
else:
    raise AssertionError('missing ruff passed the lint checker')
",
    ]);
}

fn rejects_fixture(decode: impl FnOnce() + core::panic::UnwindSafe, message: &str) {
    let failure = std::panic::catch_unwind(decode).expect_err("bad fixture must fail");
    let text = failure
        .downcast_ref::<String>()
        .expect("fixture diagnostic");
    assert!(text.contains(message), "{text:?} must contain {message:?}");
}

#[test]
fn given_malformed_fixture_fields_when_decoded_then_checks_reject_them() {
    rejects_fixture(
        || {
            common::unescape("\\q");
        },
        "bad escape",
    );
    rejects_fixture(
        || {
            common::unescape("\\");
        },
        "bad escape",
    );
    rejects_fixture(
        || {
            common::float::<f64>("1");
        },
        "bad bits",
    );
    rejects_fixture(
        || {
            common::float::<f64>("0x1");
        },
        "bits",
    );
    rejects_fixture(
        || {
            common::float::<f32>("0xgggggggg");
        },
        "0xgggggggg",
    );
    rejects_fixture(
        || {
            common::tier::<f64>("unknown:1");
        },
        "bad tier",
    );
    rejects_fixture(
        || {
            common::tier::<f64>("ulps:invalid");
        },
        "ulps:invalid",
    );
    rejects_fixture(
        || {
            common::axis("linear");
        },
        "bad axis",
    );
    rejects_fixture(
        || {
            common::axis("unknown,0x0000000000000000,0x3ff0000000000000");
        },
        "bad axis kind",
    );
    rejects_fixture(
        || {
            common::cases::<f64>("0");
        },
        "bad case",
    );
    rejects_fixture(
        || {
            common::cases::<f64>(
                "invalid:0x0000000000000000:0x0000000000000000:0x0000000000000000",
            );
        },
        "invalid",
    );
}

#[test]
fn given_fixture_oracle_when_replayed_then_shared_checks_accept_it() {
    let rows = common::exact_rows();
    let report = common::replay_exact("class", "f64", |args| {
        let row = rows
            .iter()
            .find(|row| row.function == "class" && row.ty == "f64" && row.args == args)
            .expect("fixture row");
        Ok(row.value.clone())
    });
    assert!(report.rows > 0);
}
