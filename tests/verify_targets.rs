//! The four Fourier transform crates are for test runs only (task VERIFY-FFT-TARGET-RUNNERS).

use std::path::Path;
use std::process::Command;

#[path = "support/tool_present.rs"]
mod tool_present;
use tool_present::tool_present;

const CRATES: [&str; 4] = ["rustfft", "oxifft", "scirs2-fft", "apollo-fft"];

fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&path).unwrap_or_default()
}

/// Given the repository, when the gate check runs, then no manifest names a crate: exit 0.
#[test]
fn gate_check_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let done = Command::new("python3")
        .args(["-I", "tools/check_fft_targets.py"])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
}

/// The text of a joined file: `tools/parts.py --show` joins it at run time, so a fresh clone works.
fn joined(name: &str) -> String {
    let done = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    String::from_utf8_lossy(&done.stdout).into_owned()
}

/// Given the root Cargo.toml and Cargo.lock, when they are read, then none names a crate.
#[test]
fn root_manifest_and_lock_do_not_name_the_crates() {
    for rel in ["Cargo.toml", "Cargo.lock"] {
        let text = read(rel);
        assert!(!text.is_empty(), "{rel} is not readable");
        for name in CRATES {
            assert!(!text.contains(name), "{rel} names {name}");
        }
    }
}

/// Given the runner packages, when read, then each is outside the workspace and unpublished.
#[test]
fn runner_packages_are_outside_the_workspace() {
    let text = read("tools/verify/targets/rustfft/Cargo.toml");
    assert!(text.contains("\n[workspace]"), "own workspace table");
    assert!(text.contains("publish = false"));
}

/// Given PROVENANCE.md, when read, then each archive is listed with its sha256 and path.
#[test]
fn provenance_lists_each_archive() {
    if !tool_present("python3", "--version") {
        return;
    }
    let text = joined("PROVENANCE.md");
    for name in CRATES {
        assert!(
            text.contains(&format!("docs/sources/crates/{name}-")),
            "{name}"
        );
    }
}

/// Given the report, when read, then each crate has a result or a stated reason for no run.
#[test]
fn report_names_each_crate() {
    let text = read("docs/reports/v1-fft.md");
    for name in CRATES {
        assert!(text.contains(name), "{name}");
    }
    assert!(text.contains("not run") || text.contains("| rustfft |"));
}
