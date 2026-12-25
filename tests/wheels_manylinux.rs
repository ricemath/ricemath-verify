//! Offline checks for the copied platform workflows and wheel replay.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn given_workflows_when_inspected_then_actions_are_local_and_pinned() {
    // Given the workflow directory, when each action is read, then it has a full
    // commit pin and does not call another repository's workflow.
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "yml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for line in text.lines() {
            let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses:") else {
                continue;
            };
            assert!(
                !action.contains("/.github/workflows/"),
                "{}",
                path.display()
            );
            let (_, pin) = action.trim().split_once('@').expect("action pin");
            let sha = pin.split_whitespace().next().unwrap();
            assert_eq!(sha.len(), 40, "{}", path.display());
            assert!(sha.bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
        for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(retired), "{}: {retired}", path.display());
        }
    }
}

fn matrix(text: &str) -> &str {
    text.split_once("      matrix:\n")
        .expect("matrix")
        .1
        .split_once("    steps:\n")
        .expect("steps")
        .0
}

#[test]
fn given_pinned_templates_when_compared_then_platform_matrices_are_preserved() {
    // Given the pinned source copies, when the local workflows are compared,
    // then all platform matrices and library environment values are retained.
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let source = read(&format!("docs/sources/ci-template/{name}"));
        let local = read(&format!(".github/workflows/{name}"));
        if name == "c-release.yml" {
            // The C release adds Windows on ARM64 and processor-level builds
            // to the pinned matrix, so every pinned entry must stay present.
            for entry in matrix(&source).split("          - target:").skip(1) {
                let target = entry.lines().next().unwrap();
                assert!(local.contains(&format!("- target:{target}")), "{name}");
            }
        } else {
            assert_eq!(matrix(&source), matrix(&local), "{name}");
        }
        assert!(local.contains("LIB_CAPI_PACKAGE: ricemath-verify-capi"));
        assert!(local.contains("GIT_CONFIG_KEY_0: core.autocrlf"));
        assert!(local.contains("GIT_CONFIG_KEY_1: core.eol"));
        assert!(!local.contains("ricemath-roots"));
        assert!(!local.contains("ricemath_roots"));
        assert!(!local.contains("pyrmathroots"));
    }
    let release = read(".github/workflows/release-ci.yml");
    for job in ["native", "musl", "emulated"] {
        let marker = format!("\n  {job}:\n");
        let source = read("docs/sources/ci-template/release-ci.yml");
        assert_eq!(
            source.split_once(&marker).unwrap().1,
            release.split_once(&marker).unwrap().1
        );
    }
    assert!(release.contains("tags: ['v*']\n  workflow_dispatch:"));
    assert!(release.contains("LIB_CRATE: ricemath-verify"));
    let archives = read(".github/workflows/c-release.yml");
    assert!(archives.contains("LIB_HEADER: ricemath_verify.h"));
    assert!(archives.contains("LIB_CAPI_FILE: ricemath_verify_capi"));
}

#[test]
fn given_wheel_builds_when_replayed_then_only_verify_fixtures_are_used() {
    // Given Linux and native wheel builds, when replay runs, then both use this
    // library's result example and installed-wheel tests, without pilot features.
    let text = read(".github/workflows/wheels.yml");
    assert!(text.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert!(text.contains("LIB_PYTHON_PACKAGE: pyrmathverify"));
    assert!(text.contains("LIB_WASM_PACKAGE: ricemath-verify-wasm"));
    assert!(!text.contains("catalog"));
    // The sdist and free-threaded jobs replay too, so the example and the flag appear more often.
    for (required, count) in [
        ("--example \"$LIB_REPLAY_EXAMPLE\" > fixture_results.tsv", 4),
        (
            "../python/tests/test_replay.py ../python/tests/test_pyo3_wheel.py",
            2,
        ),
        ("RICEMATH_VERIFY_REQUIRE_PYO3=1", 3),
        ("maturin build --release --locked --out ../wheelhouse", 2),
    ] {
        assert_eq!(text.matches(required).count(), count, "{required}");
    }
    assert!(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("wasm/examples/fixture_results.rs")
            .is_file()
    );
    for file in ["test_replay.py", "test_pyo3_wheel.py"] {
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("python/tests")
                .join(file)
                .is_file()
        );
    }
}

#[test]
fn given_template_guide_when_read_then_verify_values_are_documented() {
    // Given the copied guide, when its value table is read, then it identifies
    // the pinned source and the library-specific crate, C and Python names.
    let text = read("docs/ci-template.md");
    assert!(text.contains("15fc77b485c44db343662499f8178473234f911f"));
    for value in [
        "ricemath-verify",
        "ricemath-verify-capi",
        "ricemath_verify_capi",
        "ricemath_verify.h",
        "ricemath-verify-wasm",
        "pyrmathverify",
        "fixture_results",
    ] {
        assert!(text.contains(&format!("`{value}`")), "{value}");
    }
}

#[test]
fn given_extra_jobs_when_workflow_is_read_then_artifacts_are_extra_and_publish_is_unchanged() {
    // Given the sdist and free-threaded jobs, when their artifacts are read, then each name starts
    // with extra- and the publish job still takes only wheels-*.
    let text = read(".github/workflows/wheels.yml");
    for required in [
        "  sdist:\n",
        "  freethreaded:\n",
        "name: extra-sdist",
        "name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}",
        "--no-default-features --features free-threaded -i python",
        "tools/python/sdist_install_check.sh sdist-out",
        "pattern: wheels-*",
    ] {
        assert!(text.contains(required), "{required}");
    }
    let sdist = text
        .split("  sdist:\n")
        .nth(1)
        .and_then(|rest| rest.split("  freethreaded:\n").next());
    let sdist = sdist.expect("sdist job");
    assert!(
        !sdist.contains("cargo build"),
        "the sdist job builds no C library"
    );
    assert!(!sdist.contains("_lib"), "the sdist job copies no C library");
}
