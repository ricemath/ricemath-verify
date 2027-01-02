//! Structural acceptance checks for the native Blood package. Behavior runs in Blood.
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn source(name: &str) -> String {
    std::fs::read_to_string(root().join(name)).unwrap()
}

/// The Rust archive omits the native package and its repository-only acceptance checks.
#[test]
fn rust_archive_excludes_blood_acceptance_test() {
    if !root().join("blood").is_dir() {
        eprintln!("blood/ is not in this package; repository check omitted");
        return;
    }
    let manifest = source("Cargo.toml");
    assert!(
        manifest.contains("\"!/tests/blood_package.rs\""),
        "exclude the Blood acceptance test: its inputs are outside the Rust package"
    );
}

#[test]
fn workspace_and_package_declarations() {
    if !root().join("blood").is_dir() {
        eprintln!("blood/ is not in this package; repository check omitted");
        return;
    }
    let workspace = source("blood/workspace.blood");
    assert!(workspace.contains("members: [\"verify\", \"check\", \"example\", \"bench\"]"));
    assert!(workspace.contains("toolchain: \"0.0.25\""));
    let package = source("blood/verify/package.blood");
    assert!(package.contains("name: \"ricemath_verify\""));
    assert!(package.contains("version: \"0.1.2\""));
    assert!(package.contains("caps: []"));
    assert!(!package.contains("deps:"));
    let check = source("blood/check/package.blood");
    assert!(check.contains("entry: \"check.main\""));
    assert!(check.contains("deps: [Dep { name: \"ricemath_verify\" }]"));
    assert!(check.contains("caps: [.Env, .Fs, .Stdio]"));
}

#[test]
fn shared_types_and_public_functions() {
    if !root().join("blood").is_dir() {
        eprintln!("blood/ is not in this package; repository check omitted");
        return;
    }
    assert!(!root().join("blood/verify/float.blood").exists());
    for module in ["solar", "steam"] {
        assert!(!source(&format!("blood/verify/{module}.blood")).contains("pub fn"));
    }
    let ulp = source("blood/verify/ulp.blood");
    for name in [
        "ulp_distance",
        "ulp_distance_f32",
        "ulp_size",
        "ulp_size_f32",
    ] {
        assert!(ulp.contains(&format!("pub fn {name}(")));
    }
    let field = source("blood/verify/field.blood");
    for name in [
        "parse_f64",
        "parse_f32",
        "parse_f64_f32",
        "parse_expect",
        "list",
    ] {
        assert!(field.contains(&format!("pub fn {name}(")));
    }
    for name in ["write_repr_f64", "write_repr_f32"] {
        assert!(field.contains(&format!("pub fn {name}<W: Write>")));
    }
    assert!(field.contains("pub enum Expect"));
    assert!(field.contains("pub struct List"));
    for text in [
        "InvalidInput { name: str, reason: str }",
        "NoValue { reason: str }",
        "Format { line: u64, reason: str }",
        "Io { reason: str }",
    ] {
        assert!(source("blood/verify/error.blood").contains(text));
    }
}

fn blood_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for item in std::fs::read_dir(dir).unwrap() {
        let path = item.unwrap().path();
        if path.file_name().unwrap() == ".blood" {
            continue;
        }
        if path.is_dir() {
            blood_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "blood") {
            out.push(path);
        }
    }
}

#[test]
fn native_package_boundaries() {
    if !root().join("blood").is_dir() {
        eprintln!("blood/ is not in this package; repository check omitted");
        return;
    }
    let mut files = Vec::new();
    blood_files(&root().join("blood"), &mut files);
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let code = text
            .lines()
            .map(|line| line.split("//").next().unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code.split_whitespace().any(|word| word == "extern"),
            "{}",
            path.display()
        );
        if path.file_name().unwrap() == "package.blood" {
            assert!(!code.contains("ffi"));
        } else if path.starts_with(root().join("blood/verify")) {
            assert!(code.trim_start().starts_with("namespace ricemath_verify"));
            if !path.to_string_lossy().ends_with("_tests.blood") {
                assert!(!code.contains("std.sys."));
                for name in [
                    "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos",
                    "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
                    "cbrt", "hypot", "erf", "erfc",
                ] {
                    for ty in ["f32", "f64"] {
                        assert!(!code.contains(&format!("std.{ty}.{name}(")));
                    }
                }
            }
        }
    }
    let ignored = source(".gitignore");
    assert!(ignored.contains("/blood/.blood/"));
    assert!(ignored.contains("/blood/*/.blood/"));
}

#[test]
fn compiler_fault_report_format() {
    if !root().join("blood").is_dir() {
        eprintln!("blood/ is not in this package; repository check omitted");
        return;
    }
    let report = source("blood/COMPILER-BUGS.md");
    assert!(report.starts_with("# Blood compiler fault reports\n\n"));
    assert!(!report.contains("<!-- user-page -->"));
    for part in [
        "Smallest complete reproducer",
        "package.blood",
        "Exact commands",
        "blood --version",
        "OS version",
        "Expected output",
        "Actual output",
        "Workaround",
        "Useful attempts",
    ] {
        assert!(report.contains(part));
    }
}

#[test]
fn wide_type_stays_private() {
    if !root().join("blood").is_dir() {
        eprintln!("blood/ is not in this package; repository check omitted");
        return;
    }
    let wide = source("blood/verify/wide.blood");
    assert!(wide.contains("priv struct Wide { hi: u64 = 0, lo: u64 = 0 }"));
    assert!(!wide.contains("pub fn"));
    assert!(wide.contains("@overflow(wrap)"));
    for test in [
        "carry borrow and largest values",
        "division including full remainder width",
    ] {
        assert!(source("blood/verify/wide_tests.blood").contains(test));
    }
}

#[test]
fn standing_guardrails_bound_each_native_test() {
    if !root().join("blood").is_dir() {
        eprintln!("blood/ is not in this package; repository check omitted");
        return;
    }
    let mut files = Vec::new();
    blood_files(&root().join("blood/verify"), &mut files);
    let mut count = 0;
    for path in files {
        if !path.to_string_lossy().ends_with("_tests.blood") {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        let mut previous = "";
        for line in text.lines() {
            if line.starts_with("test ") {
                assert_eq!(previous, "@timeout(ms: 1000)");
                count += 1;
            }
            previous = line;
        }
    }
    assert!(count >= 13);
}
