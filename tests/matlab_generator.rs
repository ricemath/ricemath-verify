//! Regression checks for the scalar MATLAB binding generator.

use std::process::{Command, Output};

#[path = "support/tool_present.rs"]
mod tool_present;
use tool_present::tool_present;

fn generate(option: &str) -> Option<Output> {
    Command::new("python3")
        .args(["-I", "tools/matlab/gen_mex.py", option])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()
}

#[test]
fn unsupported_c_exports_are_skipped_by_scalar_matlab_bindings() {
    // Given C exports with structured outputs and exact integer arguments,
    // when the scalar MATLAB generator classifies the header, then it succeeds
    // and reports those exports as skipped while retaining existing bindings.
    if !tool_present("python3", "--version") {
        return;
    }
    let (Some(bound), Some(skipped)) = (generate("--list"), generate("--list-skipped")) else {
        println!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        bound.status.success(),
        "{}",
        String::from_utf8_lossy(&bound.stderr)
    );
    assert!(
        skipped.status.success(),
        "{}",
        String::from_utf8_lossy(&skipped.stderr)
    );
    let bound = String::from_utf8(bound.stdout).expect("UTF-8 binding names");
    let skipped = String::from_utf8(skipped.stdout).expect("UTF-8 skipped names");
    for name in [
        "x_bin",
        "error_bin",
        "parse_expect",
        "list",
        "write_repr_f64",
    ] {
        assert!(skipped.lines().any(|line| line == name), "{name}");
        assert!(!bound.lines().any(|line| line == name), "{name}");
    }
    for name in ["class", "ulp_distance", "check", "ulp_error", "version"] {
        assert!(bound.lines().any(|line| line == name), "{name}");
        assert!(!skipped.lines().any(|line| line == name), "{name}");
    }
}

#[test]
fn generated_matlab_bindings_match_the_header() {
    // Given the current C header, when generation runs in check mode,
    // then the complete checked-in set of MATLAB bindings matches.
    let Some(result) = generate("--check") else {
        println!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        result.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
