//! Tests of `tools/bibliography.py --check`: each failure on a small sample repository.
//! The sample is built in the target directory of the test run; the repository files are not changed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "pub fn alpha() {}\npub fn beta() {}\n";
const WORKS: &str = "[ieee754-2019]\nkind = \"standard\"\nauthors = [\"IEEE\"]\n\
title = \"Floating-point\"\nyear = 2019\nchecked = \"no\"\n";
const FUNCTIONS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n\n\
[\"beta\"]\nkind = \"same-as\"\nof = \"alpha\"\n";
const METHODS: &str = "# Methods\n\n## alpha\n\nIt does nothing.\n\n## gamma\n\nIt does less.\n";

struct Sample {
    root: PathBuf,
}

impl Sample {
    /// A sample that passes the check, with its generated files written.
    fn new(name: &str) -> std::io::Result<Option<Self>> {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
        if !tool.is_file() || Command::new("python3").arg("--version").output().is_err() {
            println!("SKIP: tools/bibliography.py or python3 is missing");
            return Ok(None);
        }
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bibliography-{name}"));
        drop(fs::remove_dir_all(&root));
        let sample = Self { root };
        sample.put("src/m.rs", SRC)?;
        sample.put("docs/bibliography/works.toml", WORKS)?;
        sample.put("docs/bibliography/functions.toml", FUNCTIONS)?;
        sample.put("docs/methods/m.md", METHODS)?;
        sample.put("docs/missing-citations.txt", "")?;
        sample.put("docs/bibliography/first-gaps.txt", "")?;
        let (ok, text) = sample.run("--write");
        assert!(ok, "the sample must be writable: {text}");
        let (ok, text) = sample.run("--check");
        assert!(ok, "the sample must pass: {text}");
        Ok(Some(sample))
    }

    fn put(&self, rel: &str, text: &str) -> std::io::Result<()> {
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)
    }

    fn run(&self, mode: &str) -> (bool, String) {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
        let Ok(output) = Command::new("python3")
            .arg("-I")
            .arg(tool)
            .arg(mode)
            .arg("--root")
            .arg(&self.root)
            .output()
        else {
            return (false, "python3 cannot start".to_string());
        };
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
        )
    }

    /// Change a file, run the check and return its output when it fails.
    fn fails_with(&self, rel: &str, text: &str) -> std::io::Result<String> {
        self.put(rel, text)?;
        let (ok, out) = self.run("--check");
        assert!(!ok, "the check must fail for {rel}; output: {out}");
        Ok(out)
    }
}

#[test]
fn given_a_sample_in_order_when_checked_then_it_passes() -> std::io::Result<()> {
    let Some(s) = Sample::new("ok")? else {
        return Ok(());
    };
    assert_eq!(s.run("--check"), (true, "bibliography ok\n".to_string()));
    Ok(())
}

#[test]
fn given_a_new_public_function_with_no_entry_when_checked_then_it_fails_and_names_it()
-> std::io::Result<()> {
    let Some(s) = Sample::new("no-entry")? else {
        return Ok(());
    };
    let out = s.fails_with("src/m.rs", &format!("{SRC}pub fn delta() {{}}\n"))?;
    assert!(out.contains("delta: no entry in functions.toml"), "{out}");
    Ok(())
}

#[test]
fn given_an_incomplete_function_when_gap_name_is_not_first_then_check_fails() -> std::io::Result<()>
{
    let Some(s) = Sample::new("gap")? else {
        return Ok(());
    };
    let works = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\n\
refs = [{ work = \"ieee754-2019\", locator = \"missing\", read = \"none\", role = \"see-also\" }]\n\n\
[\"beta\"]\nkind = \"same-as\"\nof = \"alpha\"\n";
    let out = s.fails_with("docs/bibliography/functions.toml", works)?;
    assert!(out.contains("alpha: not complete"), "{out}");
    s.put(
        "docs/missing-citations.txt",
        "alpha\tonly a paid standard\nbeta\tsame as alpha\n",
    )?;
    let out = s.fails_with("docs/missing-citations.txt", "alpha\tx\nbeta\tx\n")?;
    assert!(out.contains("alpha is not in first-gaps.txt"), "{out}");
    s.put("docs/bibliography/first-gaps.txt", "alpha\nbeta\n")?;
    assert!(s.run("--write").0);
    assert!(s.run("--check").0, "a listed gap with read none must pass");
    Ok(())
}

#[test]
fn given_a_complete_function_in_the_gap_list_when_checked_then_it_fails() -> std::io::Result<()> {
    let Some(s) = Sample::new("complete-gap")? else {
        return Ok(());
    };
    s.put("docs/bibliography/first-gaps.txt", "alpha\n")?;
    let out = s.fails_with("docs/missing-citations.txt", "alpha\tx\n")?;
    assert!(out.contains("alpha is complete"), "{out}");
    Ok(())
}

#[test]
fn given_a_name_that_is_not_in_src_when_checked_then_it_fails() -> std::io::Result<()> {
    let Some(s) = Sample::new("no-name")? else {
        return Ok(());
    };
    let text = format!(
        "{FUNCTIONS}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#gamma\"\n"
    );
    let out = s.fails_with("docs/bibliography/functions.toml", &text)?;
    assert!(out.contains("[ghost]: no such public function"), "{out}");
    Ok(())
}

#[test]
fn given_a_ref_to_an_unknown_work_when_checked_then_it_fails() -> std::io::Result<()> {
    let Some(s) = Sample::new("no-work")? else {
        return Ok(());
    };
    let text = FUNCTIONS.replace(
        "method = \"docs/methods/m.md#alpha\"\n",
        "method = \"docs/methods/m.md#alpha\"\nrefs = [{ work = \"nobody1999\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }]\n",
    );
    let out = s.fails_with("docs/bibliography/functions.toml", &text)?;
    assert!(out.contains("names the work 'nobody1999'"), "{out}");
    Ok(())
}

#[test]
fn given_a_via_ref_with_no_via_or_a_direct_ref_with_no_locator_when_checked_then_it_fails()
-> std::io::Result<()> {
    let Some(s) = Sample::new("via")? else {
        return Ok(());
    };
    let ref_line = |r: &str| {
        FUNCTIONS.replace(
            "method = \"docs/methods/m.md#alpha\"\n",
            &format!("method = \"docs/methods/m.md#alpha\"\nrefs = [{{ {r} }}]\n"),
        )
    };
    let via =
        ref_line("work = \"ieee754-2019\", locator = \"p. 1\", read = \"via\", role = \"formula\"");
    let out = s.fails_with("docs/bibliography/functions.toml", &via)?;
    assert!(out.contains("read = via needs `via`"), "{out}");
    let direct = ref_line("work = \"ieee754-2019\", read = \"direct\", role = \"formula\"");
    let out = s.fails_with("docs/bibliography/functions.toml", &direct)?;
    assert!(
        out.contains("a direct ref to ieee754-2019 needs a locator"),
        "{out}"
    );
    Ok(())
}

#[test]
fn given_a_missing_heading_when_checked_then_it_fails() -> std::io::Result<()> {
    let Some(s) = Sample::new("heading")? else {
        return Ok(());
    };
    let out = s.fails_with("docs/methods/m.md", "# Methods\n\n## gamma\n\nText.\n")?;
    assert!(out.contains("[alpha]: write method"), "{out}");
    Ok(())
}

#[test]
fn given_a_made_file_changed_by_hand_when_checked_then_it_is_written_again() -> std::io::Result<()>
{
    let Some(s) = Sample::new("generated")? else {
        return Ok(());
    };
    for rel in ["docs/bibliography/works.bib", "docs/pages/bibliography.md"] {
        let good = fs::read_to_string(s.root.join(rel))?;
        s.put(rel, "% edited by hand\n")?;
        let (ok, out) = s.run("--check");
        assert!(ok, "{rel}: --check does not compare it: {out}");
        assert_eq!(fs::read_to_string(s.root.join(rel))?, good, "{rel}");
    }
    Ok(())
}

#[test]
fn given_a_source_file_with_old_references_when_checked_then_it_fails() -> std::io::Result<()> {
    let Some(s) = Sample::new("source-refs")? else {
        return Ok(());
    };
    let text = fs::read_to_string(s.root.join("src/m.rs"))?.replace("# References", "# Refs");
    let out = s.fails_with("src/m.rs", &text)?;
    assert!(
        out.contains("src/m.rs differs from the generated text"),
        "{out}"
    );
    assert!(
        s.run("--write").0 && s.run("--check").0,
        "--write must repair it"
    );
    Ok(())
}

#[test]
fn given_a_spec_that_reads_more_than_the_register_when_checked_then_it_fails() -> std::io::Result<()>
{
    let Some(s) = Sample::new("spec")? else {
        return Ok(());
    };
    let spec = "citations:\n  - source: \"x\"\n    work: ieee754-2019\n    locator: \"p. 1\"\n    read: direct\n";
    let out = s.fails_with("spec/m.yaml", spec)?;
    assert!(out.contains("more than the register says"), "{out}");
    Ok(())
}
