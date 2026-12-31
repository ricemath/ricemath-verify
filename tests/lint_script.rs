//! Tests of tools/lint.sh in a temporary git repository with a false linter on its own PATH.
//! The unpacked crate file has no tools/ folder: the tests print a message and pass there.

use std::path::{Path, PathBuf};
use std::process::Command;

fn script() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("tools").join("lint.sh");
    if root.join("tools").is_dir() {
        assert!(path.is_file(), "tools/lint.sh is absent");
        Some(path)
    } else {
        println!("no tools/ folder here (crate file): lint script test skipped");
        None
    }
}

fn run(
    dir: &Path,
    args: &[&str],
    envs: &[(&str, &str)],
    prog: &str,
    pargs: &[&str],
) -> std::process::Output {
    let mut c = Command::new(prog);
    c.current_dir(dir).args(pargs).args(args);
    for (k, v) in envs {
        c.env(k, v);
    }
    c.output().expect("command runs")
}

/// A repository with tools/lint.sh, folders `go` and `perl`, and a bin folder of false tools.
fn setup(name: &str, fail: bool) -> (PathBuf, String) {
    let base = std::env::temp_dir().join(format!("ricemath-lint-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let repo = base.join("repo");
    let bin = base.join("bin");
    std::fs::create_dir_all(repo.join("tools")).unwrap();
    std::fs::create_dir_all(repo.join("go")).unwrap();
    std::fs::create_dir_all(repo.join("perl/lib")).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::copy(script().unwrap(), repo.join("tools/lint.sh")).unwrap();
    std::fs::write(repo.join("go/a.go"), "package a\n").unwrap();
    std::fs::write(repo.join("perl/lib/A.pm"), "1;\n").unwrap();
    // Each false tool exits 0, except perlcritic when `fail` is set.
    for tool in ["gofmt", "go", "golangci-lint", "perlcritic", "podchecker"] {
        let code = i32::from(fail && tool == "perlcritic");
        std::fs::write(bin.join(tool), format!("#!/bin/sh\nexit {code}\n")).unwrap();
        run(
            &base,
            &[],
            &[],
            "chmod",
            &["+x", bin.join(tool).to_str().unwrap()],
        );
    }
    for g in [
        &["init", "-q"][..],
        &["add", "-A"],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "base",
        ],
    ] {
        assert!(run(&repo, &[], &[], "git", g).status.success());
    }
    // The base commit is on a shared branch, as after a fetch.
    let r = run(
        &repo,
        &[],
        &[],
        "git",
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    assert!(r.status.success());
    let path = format!("{}:/usr/bin:/bin", bin.display());
    (repo, path)
}

fn lint(repo: &Path, path: &str, args: &[&str]) -> (i32, String) {
    let o = run(
        repo,
        args,
        &[("PATH", path), ("HOME", "/nonexistent")],
        "sh",
        &["tools/lint.sh"],
    );
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

#[test]
fn clean_branch_names_no_language() {
    if script().is_none() {
        return;
    }
    let (repo, path) = setup("clean", false);
    let (code, out) = lint(&repo, &path, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        !out.contains("lint: go") && !out.contains("lint: perl"),
        "{out}"
    );
}

#[test]
fn new_file_lints_only_its_language() {
    if script().is_none() {
        return;
    }
    let (repo, path) = setup("new", false);
    std::fs::write(repo.join("go/b.go"), "package a\n").unwrap();
    let (code, out) = lint(&repo, &path, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("lint: go is done"), "{out}");
    assert!(!out.contains("lint: perl"), "{out}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    if script().is_none() {
        return;
    }
    let (repo, path) = setup("red", true);
    std::fs::write(repo.join("perl/lib/B.pm"), "1;\n").unwrap();
    let (code, out) = lint(&repo, &path, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("lint: perl has findings"), "{out}");
}
