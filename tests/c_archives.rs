//! Offline checks for the C archive workflow: the 10 matrix entries, the flags and the count.

use std::fs;
use std::path::Path;
use std::process::Command;

#[path = "support/tool_present.rs"]
mod tool_present;
use tool_present::tool_present;

type Entry = Vec<(String, String)>;

/// Given the package file list, when a test uses the tool helper, then its module is packaged.
#[test]
fn packaged_tests_include_their_tool_helper() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("cargo")
        .args(["package", "--list", "--allow-dirty", "--offline"])
        .current_dir(root)
        .output()
        .expect("cargo package lists files");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let files = String::from_utf8(output.stdout).expect("UTF-8 package file list");
    for file in files.lines().filter(|name| {
        name.starts_with("tests/")
            && Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
    }) {
        let source = fs::read_to_string(root.join(file)).expect("packaged test source");
        if source.contains("mod tool_present;") {
            assert!(
                files
                    .lines()
                    .any(|name| name == "tests/support/tool_present.rs"),
                "{file} needs the packaged tool helper"
            );
            assert!(
                source.contains("#[path = \"support/tool_present.rs\"]"),
                "{file} must resolve the packaged tool helper"
            );
        }
    }
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Returns the matrix entries as lists of `key: value` pairs.
fn entries(text: &str) -> Vec<Entry> {
    let mut found: Vec<Entry> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "runs-on: ${{ matrix.os }}" {
            break;
        }
        let (item, body) = match trimmed.strip_prefix("- ") {
            Some(rest) => (true, rest),
            None => (false, trimmed),
        };
        let Some((key, value)) = body.split_once(": ") else {
            continue;
        };
        if item && key == "target" {
            found.push(Vec::new());
        }
        if let Some(last) = found.last_mut() {
            last.push((key.to_string(), value.to_string()));
        }
    }
    found
}

fn get<'a>(entry: &'a [(String, String)], key: &str) -> Option<&'a str> {
    entry
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

#[test]
fn given_c_release_when_matrix_read_then_10_entries_with_levels() {
    // Given the workflow, when the matrix is read, then it has 6 baseline and 4 level entries.
    let text = read(".github/workflows/c-release.yml");
    let all = entries(&text);
    assert_eq!(all.len(), 10);
    let baseline: Vec<&Entry> = all
        .iter()
        .filter(|e| get(e, "level") == Some("baseline"))
        .collect();
    assert_eq!(baseline.len(), 6);
    assert!(baseline.iter().any(|e| {
        get(e, "target") == Some("aarch64-pc-windows-msvc")
            && get(e, "os") == Some("windows-11-arm")
            && get(e, "shared") == Some("dll")
            && get(e, "static") == Some("lib")
    }));
    for entry in &baseline {
        assert_eq!(get(entry, "rustflags"), None);
    }
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            let entry = all
                .iter()
                .find(|e| get(e, "target") == Some(target) && get(e, "level") == Some(level))
                .unwrap_or_else(|| panic!("{target} {level}"));
            let flags = format!("-C target-cpu={level} -C target-feature=-fma");
            assert_eq!(get(entry, "rustflags"), Some(flags.as_str()));
        }
    }
    assert!(!text.contains("target-cpu=native"));
}

#[test]
fn given_c_release_when_read_then_count_arch_replay_and_notes_are_set() {
    // Given the workflow, when the release job and the steps are read, then the count is 10,
    // the Windows architecture follows the target and the replay uses the archive library.
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("-eq 10"));
    assert!(!text.contains("-eq 5"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(!text.contains("-arch=x64"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(text.contains("RICEMATH_VERIFY_LIB=\"$PWD/$PACKAGE/lib/$SHARED\""));
    assert!(text.contains("RICEMATH_VERIFY_RESULTS"));
    assert!(text.contains("python/tests/test_replay.py"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("name: c-archive-${{ matrix.target }}-${{ matrix.level }}"));
}

#[test]
fn given_docs_when_read_then_archive_table_lists_normal_archive_first() {
    // Given docs/c-api.md, when the archive table is read, then the baseline archive is first.
    let text = read("docs/c-api.md");
    let section = text
        .split("## Prebuilt archives")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("archive section");
    let rows: Vec<&str> = section.lines().filter(|l| l.starts_with("| `")).collect();
    assert_eq!(rows.len(), 10);
    assert!(rows[0].contains("recommended"));
    assert!(rows[0].contains("`x86_64-unknown-linux-gnu`"));
    assert!(section.contains("ld-linux-x86-64.so.2 --help"));
}

#[cfg(unix)]
#[test]
fn given_cpu_program_when_run_then_baseline_is_present_and_unknown_fails() {
    // Given tests/c-archives/cpu.rs, when it is built and run, then baseline exits 0 and an
    // unknown level exits 2.
    if !tool_present("cc", "--version") {
        return;
    }
    let out = std::env::temp_dir().join("ricemath_verify_cpu_check");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c-archives/cpu.rs");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let built = Command::new(rustc)
        .arg(&source)
        .arg("-o")
        .arg(&out)
        .status()
        .expect("rustc");
    assert!(built.success());
    let baseline = Command::new(&out).arg("baseline").status().unwrap();
    assert_eq!(baseline.code(), Some(0));
    let unknown = Command::new(&out).arg("x86-64-v9").status().unwrap();
    assert_eq!(unknown.code(), Some(2));
}
