//! Coverage regression for the remaining scalar and text language functions.
use std::path::Path;
use std::process::Command;

#[test]
fn last_functions_have_language_bindings_or_technical_reasons() {
    // Given the three bindings, when coverage is checked, then none of these gaps remain.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("language coverage skipped: repository tools are absent");
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    for language in ["excel-xll", "matlab", "perl"] {
        let path = root.join(format!("tools/language_gaps/{language}.txt"));
        let text = if path.exists() {
            std::fs::read_to_string(path).unwrap()
        } else {
            String::new()
        };
        for name in ["error_bin", "parse_expect", "write_repr_f64", "x_bin"] {
            assert!(!text.lines().any(|line| line == name), "{language}: {name}");
        }
        let name = if language == "excel-xll" {
            "version"
        } else if language == "perl" {
            "list"
        } else {
            ""
        };
        assert!(
            name.is_empty() || !text.lines().any(|line| line == name),
            "{language}: {name}"
        );
    }
}
