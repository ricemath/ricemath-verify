//! Checks that the emulated job of release-ci.yml uses .github/cross.toml with
//! native runners for s390x and powerpc64le.

const CROSS: &str = include_str!("../../.github/cross.toml");
const CI: &str = include_str!("../../.github/workflows/release-ci.yml");

const TARGETS: [&str; 5] = [
    "i686-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "s390x-unknown-linux-gnu",
    "riscv64gc-unknown-linux-gnu",
    "powerpc64le-unknown-linux-gnu",
];
const NATIVE: [&str; 2] = ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"];

/// The lines of the `[target.<name>]` table, or None when the table is missing.
fn table<'a>(toml: &'a str, name: &str) -> Option<Vec<&'a str>> {
    let header = format!("[target.{name}]");
    let mut lines = toml.lines();
    lines.find(|l| l.trim() == header)?;
    Some(
        lines
            .take_while(|l| !l.trim_start().starts_with('['))
            .collect(),
    )
}

/// True when the table of `name` has `runner = "native"`.
fn is_native(toml: &str, name: &str) -> bool {
    table(toml, name).is_some_and(|t| t.iter().any(|l| l.trim() == r#"runner = "native""#))
}

/// The text of the emulated job, from its header to the end of the file.
fn emulated_job(ci: &str) -> &str {
    let start = ci.find("\n  emulated:").expect("emulated job exists");
    &ci[start..]
}

#[test]
fn s390x_and_powerpc64le_are_native() {
    for name in NATIVE {
        assert!(is_native(CROSS, name), "{name} lost runner = \"native\"");
    }
}

#[test]
fn every_emulated_target_has_a_table() {
    for name in TARGETS {
        assert!(table(CROSS, name).is_some(), "{name} has no table");
        assert!(
            emulated_job(CI).contains(name),
            "{name} is not in the emulated job"
        );
    }
}

#[test]
fn emulated_job_sets_cross_config() {
    let job = emulated_job(CI);
    assert!(
        job.contains("CROSS_CONFIG"),
        "emulated job does not set CROSS_CONFIG"
    );
    assert!(job.contains("$GITHUB_WORKSPACE/.github/cross.toml"));
    let install = job
        .find("Install QEMU handlers and cross")
        .expect("install step");
    let cross = job.find("cross test").expect("cross test step");
    assert!(
        install < cross,
        "QEMU handlers must be installed before cross test"
    );
}

#[test]
fn removing_native_runner_is_detected() {
    let broken = CROSS.replacen("runner = \"native\"", "", 1);
    assert!(!NATIVE.iter().all(|n| is_native(&broken, n)));
}
