//! Compiles and runs each C example of docs/c-api.md and compares its output with the text block after it.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const FUNCTIONS: [&str; 24] = [
    "ulp_distance",
    "ulp_size",
    "ulp_error",
    "class",
    "class_match",
    "abs_error",
    "rel_error",
    "check",
    "first_passing",
    "l2_norm",
    "rel_l2_error",
    "rel_max_error",
    "max_abs_error",
    "x_bin",
    "error_bin",
    "write_summary",
    "write_markdown",
    "parse_table",
    "read_file",
    "parse_f64",
    "parse_f32",
    "parse_expect",
    "list",
    "write_repr_f64",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn page() -> String {
    fs::read_to_string(root().join("docs/c-api.md")).unwrap()
}

/// The C blocks that have a text block after them: (code, expected output).
fn examples(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once("```c\n") {
        let Some((code, tail)) = after.split_once("```\n") else {
            break;
        };
        let tail = tail
            .trim_start()
            .strip_prefix("Output:")
            .unwrap_or(tail)
            .trim_start();
        if let Some(block) = tail.strip_prefix("```text\n") {
            if let Some((out, _)) = block.split_once("```") {
                found.push((code.to_string(), out.trim_end().to_string()));
            }
        }
        rest = after;
    }
    found
}

#[cfg(unix)]
fn library() -> PathBuf {
    let lib = root().join("target/release/libricemath_verify_capi.a");
    if !lib.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let status = Command::new(cargo)
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-verify-capi",
            ])
            .current_dir(root())
            .status()
            .unwrap();
        assert!(status.success(), "the C library did not build");
    }
    lib
}

#[cfg(unix)]
#[test]
fn each_c_example_prints_the_text_block_after_it() {
    // Given docs/c-api.md, when each C example is compiled and run, then its output is the block after it.
    if !tool_present("cc", "--version") {
        return;
    }
    let found = examples(&page());
    assert!(
        found.len() >= FUNCTIONS.len() + 2,
        "only {} examples",
        found.len()
    );
    let lib = library();
    let dir = std::env::temp_dir().join(format!("ricemath-c-pages-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (i, (code, expected)) in found.iter().enumerate() {
        let source = dir.join(format!("example{i}.c"));
        let program = dir.join(format!("example{i}"));
        fs::write(&source, code).unwrap();
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&source)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&program)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "example {i} did not compile:\n{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&program).current_dir(root()).output().unwrap();
        assert!(run.status.success(), "example {i} failed:\n{code}");
        let out = String::from_utf8(run.stdout).unwrap();
        assert_eq!(out.trim_end(), expected, "example {i}:\n{code}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn each_function_has_its_section_with_the_fields_in_order() {
    // Given docs/c-api.md, when each function is looked up, then its section has the fields in order.
    let text = page();
    let fields = [
        "**In plain words:**",
        "**Call:**",
        "**Single precision:**",
        "**Inputs:**",
        "**Result:**",
        "**Errors:**",
        "**Example:**",
        "**Method:**",
    ];
    for name in FUNCTIONS {
        let head = format!("\n### `{name}` (`rm_verify_{name}`)\n");
        let start = text
            .find(&head)
            .unwrap_or_else(|| panic!("no section for {name}"));
        let body = &text[start + head.len()..];
        let body = body.split("\n### ").next().unwrap_or_default();
        let mut at = 0;
        for field in fields {
            let found = body[at..].find(&format!("- {field}"));
            if field == "**Single precision:**" && found.is_none() {
                continue; // the f32 form is named in the Call field for the parser and the writer
            }
            let found =
                found.unwrap_or_else(|| panic!("{name}: field {field} is missing or out of order"));
            at += found;
        }
    }
}

#[test]
fn the_page_has_its_sections_in_order_and_only_absolute_or_inside_links() {
    // Given docs/c-api.md, when its headings and links are read, then the order is fixed and the links are valid.
    let text = page();
    let mut fence = false;
    let mut heads = Vec::new();
    for line in text.lines() {
        if line.starts_with("```") {
            fence = !fence;
        } else if !fence && line.starts_with("## ") && !line.starts_with("## Demo") {
            heads.push(line);
        }
    }
    assert_eq!(
        heads,
        [
            "## Install",
            "## Prebuilt archives",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Release notes",
            "## Help",
            "## Technical notes"
        ]
    );
    for part in text.split("](").skip(1) {
        let link = part.split(')').next().unwrap_or_default();
        assert!(
            link.starts_with("https://") || link.starts_with('#'),
            "link {link}"
        );
    }
}

const RELEASE_GATE: &str = "github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn read_repo(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
    root.and_then(|root| fs::read_to_string(root.join(path)).ok())
        .unwrap_or_default()
}

fn check_workflow(text: &str) -> Result<(), String> {
    for required in [
        "on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:",
        "permissions:\n  contents: read\n",
        "fail-fast: false",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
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
        // Linux and Windows x86-64 also have the v3 and v4 level builds.
        let want = if target.starts_with("x86_64-unknown-linux")
            || target.starts_with("x86_64-pc-windows")
        {
            3
        } else {
            1
        };
        if text.matches(&format!("target: {target}\n")).count() != want {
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
    let public = "if: ${{ !github.event.repository.private }}";
    let conditions: Vec<&str> = release
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("if:"))
        .collect();
    if conditions.iter().filter(|line| **line != public).count() != 1
        || conditions.iter().filter(|line| **line == public).count() != 2
    {
        return Err("unexpected release condition".into());
    }
    let mut actions = 0;
    for line in text.lines() {
        if let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses:") {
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
    if actions != 7 {
        return Err(
            "expected checkout, toolchain, upload, checkout, download and two attest actions"
                .into(),
        );
    }
    Ok(())
}

#[test]
fn given_workflow_when_checked_then_release_contract_holds() {
    assert_eq!(
        check_workflow(&read_repo(".github/workflows/c-release.yml")),
        Ok(())
    );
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
        assert!(
            check_workflow(&text.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", pin)).is_err()
        );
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
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(text.contains(required), "missing documentation: {required}");
    }
}
