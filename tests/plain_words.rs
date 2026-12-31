//! Plain-language function text and its gate check.

use std::path::Path;
use std::process::Command;

#[test]
fn each_named_function_has_short_distinct_plain_text() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/plain-words/part-1.md");
    if !path.is_file() {
        assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir());
        return;
    }
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.starts_with("# In plain words, part 1\n"));
    assert!(text.contains("[functions.md](../functions.md)"));
    let mut sections: Vec<_> = text.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), 9);
    for name in [
        "write_repr_f32",
        "signed_ulp_error",
        "max_ulp_error",
        "growth_fit",
        "min_abs",
        "min_rel",
        "l1_norm",
        "rel_l1_error",
        "max_ulp_distance",
    ] {
        let heading = format!("{name}\n\n**In plain words:** ");
        let position = sections
            .iter()
            .position(|s| s.starts_with(&heading))
            .unwrap();
        let section = sections.remove(position);
        let paragraph = section.strip_prefix(&heading).unwrap().trim();
        assert!(!paragraph.contains('\n'), "{name}");
        assert!(paragraph.split_whitespace().count() <= 45, "{name}");
        assert!((2..=3).contains(&paragraph.matches('.').count()), "{name}");
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Estimates "]
                .iter()
                .any(|start| paragraph.starts_with(start))
        );
        assert!(paragraph.contains("Use it when") || paragraph.contains("Use it to"));
        assert!(
            paragraph
                .chars()
                .all(|c| c.is_ascii_alphabetic() || " ,;.-".contains(c))
        );
        assert!(!paragraph.to_lowercase().contains("compliant"));
    }
    assert!(sections.is_empty());
}

#[test]
fn the_gate_checks_missing_empty_copied_and_repeated_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("check_plain_words: ok"));
    let gate = std::fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh")).unwrap();
    assert!(
        gate.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
}
