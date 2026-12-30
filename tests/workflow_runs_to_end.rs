//! Offline checks that the release workflows install what they call.

use std::fs;
use std::path::{Path, PathBuf};

fn workflow_files() -> Option<Vec<PathBuf>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here (unpacked crate); check skipped");
        return None;
    }
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yml"))
        .collect();
    files.sort();
    Some(files)
}

/// Splits a workflow into its jobs: (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let padded = format!("\n{text}");
    let Some((_, body)) = padded.split_once("\njobs:\n") else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn word_at(text: &str, word: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(found) = text[from..].find(word) {
        let at = from + found;
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        let boundary =
            |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '-'));
        if boundary(before) && boundary(after) {
            return Some(at);
        }
        from = at + word.len();
    }
    None
}

fn is_comment_free(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let starts = bytes[i..i + 4] == ['L', 'I', 'B', '_'];
        let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if starts && prev_ok {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            names.push(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

fn defined_lib_names(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let (key, _) = line.trim().split_once(':')?;
            key.starts_with("LIB_")
                .then(|| key.to_string())
                .filter(|k| {
                    k.chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
                })
        })
        .collect()
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let text = is_comment_free(text);
    let defined = defined_lib_names(&text);
    let mut missing: Vec<String> = lib_names(&text)
        .into_iter()
        .filter(|name| !defined.contains(name))
        .collect();
    missing.sort();
    missing.dedup();
    missing
}

/// Names of the problems of one workflow text.
fn problems(text: &str) -> Vec<String> {
    let mut found: Vec<String> = undefined_lib_names(text)
        .into_iter()
        .map(|name| format!("undefined {name}"))
        .collect();
    for (job, body) in jobs(text) {
        let body = is_comment_free(&body);
        for (tool, install) in [("cpanm", "cpanminus"), ("pytest", "pip install")] {
            let Some(first_call) = body
                .find(&format!("{tool} "))
                .or_else(|| body.find(&format!("-m {tool}")))
            else {
                continue;
            };
            let before = &body[..first_call];
            let install_ok = before.contains(install)
                || before.contains(&format!("{tool}\n"))
                || before.contains(&format!("{tool} "));
            if tool == "pytest" && !install_ok {
                found.push(format!(
                    "job {job}: pytest is not installed before its call"
                ));
            }
            if tool == "cpanm" {
                if !before.contains(install) {
                    found.push(format!("job {job}: cpanm is not installed before its call"));
                }
                if !before.contains("PERL5LIB=$HOME/perl5/lib/perl5")
                    || !before.contains("GITHUB_ENV")
                {
                    found.push(format!(
                        "job {job}: PERL5LIB is not set in GITHUB_ENV before cpanm"
                    ));
                }
            }
        }
        let uses_java = ["javac", "java", "mvn"].iter().any(|tool| {
            body.lines()
                .filter(|line| !line.trim_start().starts_with("- name:"))
                .any(|line| {
                    word_at(line, tool).is_some()
                        && !line.contains("java-version")
                        && !line.contains("target/java")
                        || line.trim_start().starts_with(&format!("{tool} "))
                })
        });
        if uses_java {
            let setup = body.find("actions/setup-java@");
            let first_use = ["javac ", "java --", "mvn "]
                .iter()
                .filter_map(|tool| body.find(tool))
                .min();
            match (setup, first_use) {
                (None, Some(_)) => found.push(format!("job {job}: no setup-java step")),
                (Some(s), Some(u)) if s > u => {
                    found.push(format!("job {job}: setup-java after first use"));
                }
                _ => {}
            }
        }
    }
    found
}

#[test]
fn given_a_workflow_with_an_undefined_lib_name_when_checked_then_it_fails_and_names_it() {
    let bad =
        "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let found = problems(bad);
    assert_eq!(found, vec!["undefined LIB_MISSING".to_string()]);
}

#[test]
fn given_a_job_with_cpanm_or_java_when_checked_then_the_install_step_must_come_first() {
    let bad = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n      - run: mvn package\n";
    let found = problems(bad);
    assert!(
        found.iter().any(|p| p.contains("cpanm is not installed")),
        "{found:?}"
    );
    assert!(found.iter().any(|p| p.contains("PERL5LIB")), "{found:?}");
    assert!(
        found.iter().any(|p| p.contains("no setup-java")),
        "{found:?}"
    );
}

#[test]
fn given_each_workflow_when_read_then_each_program_it_calls_is_installed_first() {
    let Some(files) = workflow_files() else {
        return;
    };
    assert!(!files.is_empty(), "the workflows folder has no workflow");
    for path in files {
        let text = fs::read_to_string(&path).unwrap();
        let found = problems(&text);
        assert!(found.is_empty(), "{}: {found:?}", path.display());
    }
}

#[test]
fn given_release_workflow_when_read_then_it_fetches_each_cargo_lock() {
    let Some(files) = workflow_files() else {
        return;
    };
    let release = files
        .iter()
        .find(|p| p.ends_with("release.yml"))
        .expect("release.yml");
    let text = fs::read_to_string(release).unwrap();
    assert!(text.contains("git ls-files -- 'Cargo.lock' '*/Cargo.lock'"));
}
