//! Offline contract checks for the C archive release workflow.

use std::{fs, path::Path};

const RELEASE_GATE: &str = "github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read_repo(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
    root.and_then(|root| fs::read_to_string(root.join(path)).ok())
        .unwrap_or_default()
}

fn check_workflow(text: &str) -> Result<(), String> {
    for required in [
        "on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:",
        "permissions:\n  contents: read\njobs:",
        "fail-fast: false",
        "sha256sum -- *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "cargo build --offline --locked --release --target",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        if !text.contains(required) {
            return Err(format!("missing workflow contract: {required}"));
        }
    }
    for target in TARGETS {
        if text.matches(&format!("target: {target}\n")).count() != 1 {
            return Err(format!("missing or duplicate target: {target}"));
        }
    }
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return Err("missing release job".into());
    };
    if build.contains("gh release") || build.contains("contents: write") {
        return Err("release access outside the release job".into());
    }
    if !release.starts_with(&format!("    needs: build\n    if: {RELEASE_GATE}\n")) {
        return Err("release must require a tag push".into());
    }
    if release.lines().filter(|line| line.trim_start().starts_with("if:")).count() != 1 {
        return Err("unexpected release condition".into());
    }
    let mut actions = 0;
    for line in text.lines() {
        if let Some(action) = line.trim().strip_prefix("- uses:") {
            actions += 1;
            let Some((_, pin)) = action.trim().split_once('@') else {
                return Err("action has no pin".into());
            };
            let sha = pin.split_whitespace().next().unwrap_or_default();
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("action needs a 40-hex SHA".into());
            }
        }
    }
    if actions != 4 {
        return Err("expected checkout, upload, checkout and download actions".into());
    }
    Ok(())
}

#[test]
fn given_workflow_when_checked_then_release_contract_holds() {
    assert_eq!(check_workflow(&read_repo(".github/workflows/c-release.yml")), Ok(()));
}

#[test]
fn given_manual_release_or_missing_pin_when_checked_then_rejected() {
    let text = read_repo(".github/workflows/c-release.yml");
    assert_eq!(check_workflow(&text), Ok(()));
    for gate in [
        "github.event_name == 'workflow_dispatch'",
        "startsWith(github.ref, 'refs/tags/v')",
        "github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "true",
    ] {
        assert!(check_workflow(&text.replace(RELEASE_GATE, gate)).is_err());
    }
    for pin in ["v7.0.1", "", "3d3c42e5aac5ba805825da76410c181273ba90b"] {
        assert!(check_workflow(&text.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", pin)).is_err());
    }
}

#[test]
fn given_docs_when_read_then_prebuilt_archives_are_explained() {
    let text = read_repo("docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-verify/releases",
        "ricemath-verify-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
    ].into_iter().chain(TARGETS) {
        assert!(text.contains(required), "missing documentation: {required}");
    }
}
