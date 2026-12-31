//! Regression tests for independent language gap files and their checker.

use core::sync::atomic::{AtomicU64, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Tree(PathBuf);

impl Tree {
    fn new() -> Option<Self> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let script = root.join("tools/check_language_functions.py");
        if !root.join("tools").is_dir() {
            return None;
        }
        assert!(script.is_file());
        let tree = Self(std::env::temp_dir().join(format!(
            "ricemath-language-parity-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        fs::create_dir_all(tree.0.join("tools")).unwrap();
        fs::copy(script, tree.0.join("tools/check_language_functions.py")).unwrap();
        tree.put(
            "capi/include/example.h",
            "int rm_example_alpha(void);\nint rm_example_beta(void);\nint rm_example_gamma(void);\n",
        );
        tree.put("go/api.go", "gamma\n");
        tree.put("java/Api.java", "gamma\n");
        Some(tree)
    }

    fn put(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, path: &str) -> Vec<u8> {
        fs::read(self.0.join(path)).unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new("python3")
            .args(["-I", "tools/check_language_functions.py"])
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }

    fn good(&self, args: &[&str]) {
        let output = self.run(args);
        assert!(output.status.success(), "{output:?}");
    }

    fn bad(&self, args: &[&str], message: &str) {
        let output = self.run(args);
        assert!(!output.status.success(), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(message),
            "{output:?}"
        );
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn shared_missing_functions_get_separate_sorted_files() {
    // Given two languages missing the same functions, when initialized,
    // then each has its own sorted file and the normal check passes.
    let Some(tree) = Tree::new() else { return };
    tree.good(&["--write"]);
    for language in ["go", "java"] {
        assert_eq!(
            tree.read(&format!("tools/language_gaps/{language}.txt")),
            format!("{HEADER}alpha\nbeta\n").as_bytes()
        );
    }
    tree.good(&[]);
    tree.good(&["--self-test"]);
}

#[test]
fn completed_function_changes_only_its_language_file() {
    // Given an implemented gap in one language, when checked and updated,
    // then it is reported and removed while other files keep their bytes and timestamps.
    let Some(tree) = Tree::new() else { return };
    tree.good(&["--write"]);
    let other = tree.0.join("tools/language_gaps/java.txt");
    let bytes = fs::read(&other).unwrap();
    let modified = fs::metadata(&other).unwrap().modified().unwrap();
    tree.put("go/api.go", "alpha gamma\n");
    tree.bad(&[], "go: alpha is there: run --write");
    tree.good(&["--write"]);
    assert_eq!(
        tree.read("tools/language_gaps/go.txt"),
        format!("{HEADER}beta\n").as_bytes()
    );
    assert_eq!(fs::read(&other).unwrap(), bytes);
    assert_eq!(fs::metadata(&other).unwrap().modified().unwrap(), modified);
    tree.put("go/api.go", "alpha beta gamma\n");
    tree.good(&["--write"]);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert_eq!(fs::read(other).unwrap(), bytes);
}

#[test]
fn write_never_adds_a_gap_to_an_existing_folder() {
    // Given a recorded baseline, when source functions disappear or a file is absent,
    // then --write reports the new omissions without recording them.
    let Some(tree) = Tree::new() else { return };
    tree.good(&["--write"]);
    tree.put("go/api.go", "\n");
    let before = tree.read("tools/language_gaps/go.txt");
    tree.bad(&["--write"], "go: gamma is absent");
    assert_eq!(tree.read("tools/language_gaps/go.txt"), before);
    fs::remove_file(tree.0.join("tools/language_gaps/java.txt")).unwrap();
    tree.bad(&["--write"], "java: alpha is absent");
    assert!(!tree.0.join("tools/language_gaps/java.txt").exists());
}

#[test]
fn wrong_filename_and_old_list_are_errors_in_check_and_write_modes() {
    // Given an invalid language filename or the old shared list, when read or written,
    // then validation refuses it and the legacy diagnostic gives both recovery commands.
    let Some(tree) = Tree::new() else { return };
    tree.good(&["--write"]);
    for filename in ["unknown.txt", "go.csv"] {
        tree.put(&format!("tools/language_gaps/{filename}"), "alpha\n");
        for args in [&[][..], &["--write"][..]] {
            tree.bad(args, filename);
        }
        fs::remove_file(tree.0.join("tools/language_gaps").join(filename)).unwrap();
    }
    tree.put("tools/language_gaps.txt", "alpha: go java\n");
    for args in [&[][..], &["--write"][..]] {
        tree.bad(args, "git rm tools/language_gaps.txt");
        tree.bad(args, "python3 -I tools/check_language_functions.py --write");
    }
}

#[test]
fn existing_coverage_and_exception_checks_stay_strict() {
    // Given absent functions or invalid exception rows, when checked,
    // then every original category of coverage failure is still reported.
    let Some(tree) = Tree::new() else { return };
    tree.bad(&[], "go: alpha is absent");
    tree.good(&["--write"]);
    tree.put("docs/language-coverage.md", "| go | alpha | later |\n");
    tree.bad(&[], "go: alpha: this is no reason: later");
    tree.put(
        "docs/language-coverage.md",
        "| go | gamma | valid reason |\n",
    );
    tree.bad(&[], "go: gamma: the exception is not necessary");
    tree.put(
        "docs/language-coverage.md",
        "| go | alpha | unsupported representation |\n",
    );
    tree.bad(&[], "go: alpha is there: run --write");
    tree.good(&["--write"]);
    assert_eq!(
        tree.read("tools/language_gaps/go.txt"),
        format!("{HEADER}beta\n").as_bytes()
    );
}

#[test]
fn independent_language_completions_merge_without_conflict() {
    // Given two commits implementing the same function in different languages,
    // when merged by git, then both gap removals survive without a conflict.
    let Some(tree) = Tree::new() else { return };
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    tree.good(&["--write"]);
    tree.git(&["init", "-q"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "Initial coverage"]);
    tree.git(&["checkout", "-qb", "language-go"]);
    tree.put("go/api.go", "alpha gamma\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "Complete Go alpha"]);
    tree.git(&["checkout", "-qb", "language-java", "HEAD~1"]);
    tree.put("java/Api.java", "alpha gamma\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-qm", "Complete Java alpha"]);
    tree.git(&["merge", "--no-edit", "language-go"]);
    tree.good(&[]);
    for language in ["go", "java"] {
        assert_eq!(
            tree.read(&format!("tools/language_gaps/{language}.txt")),
            format!("{HEADER}beta\n").as_bytes()
        );
    }
}

#[test]
fn conflict_recovery_is_documented_for_language_writers() {
    // Given the repository instructions, when a writer resolves a gap conflict,
    // then both pages specify the base version, removal, and the checker command.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        return;
    }
    for path in ["AGENTS.md", "docs/language-coverage.md"] {
        let text = fs::read_to_string(root.join(path)).unwrap();
        for instruction in [
            "tools/language_gaps/LANGUAGE.txt",
            "change only the file of your language",
            "python3 -I tools/check_language_functions.py --write",
            "take the version of the base",
            "`git rm`",
            "Never join both sides",
        ] {
            assert!(text.contains(instruction), "{path}: {instruction}");
        }
    }
}
