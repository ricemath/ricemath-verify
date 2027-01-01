//! Regression checks for the MATLAB binding generator.

use std::path::Path;
use std::process::{Command, Output};

#[path = "support/tool_present.rs"]
mod tool_present;
use tool_present::tool_present;

fn repository_present() -> bool {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        println!("MATLAB generator checks skipped: repository tools are absent");
        return false;
    }
    true
}

fn generate(option: &str) -> Option<Output> {
    Command::new("python3")
        .args(["-I", "tools/matlab/gen_mex.py", option])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()
}

#[test]
fn supported_c_exports_are_bound_and_borrowed_lists_are_skipped() {
    // Given scalar, structured, text and borrowed-list exports, when the MATLAB
    // generator classifies the header, then supported exports are bound and
    // borrowed lists, caller-owned batches and separate ratio/integer forms remain skipped.
    if !repository_present() || !tool_present("python3", "--version") {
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
    let header = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include/ricemath_verify.h"),
    )
    .expect("C header");
    let mut expected = std::collections::BTreeSet::from(["list"]);
    for line in header.lines() {
        let Some((name, _)) = line
            .strip_prefix("int32_t rm_verify_")
            .and_then(|declaration| declaration.split_once('('))
        else {
            continue;
        };
        if let Some(plain) = name
            .strip_suffix("_ratio")
            .or_else(|| name.strip_suffix("_i64"))
            .or_else(|| name.strip_suffix("_batch"))
        {
            assert!(header.contains(&format!("int32_t rm_verify_{plain}(")));
            expected.insert(name);
            assert!(!bound.lines().any(|line| line == name), "{name}");
        }
    }
    assert_eq!(
        skipped.lines().collect::<std::collections::BTreeSet<_>>(),
        expected
    );
    assert!(!bound.lines().any(|line| line == "list"));
    for name in [
        "x_bin",
        "error_bin",
        "parse_expect",
        "write_repr_f64",
        "class",
        "ulp_distance",
        "check",
        "ulp_error",
        "version",
    ] {
        assert!(bound.lines().any(|line| line == name), "{name}");
        assert!(!skipped.lines().any(|line| line == name), "{name}");
    }
}

#[test]
fn generated_matlab_bindings_match_the_header() {
    // Given the current C header, when generation runs in check mode,
    // then the complete checked-in set of MATLAB bindings matches.
    if !repository_present() {
        return;
    }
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
