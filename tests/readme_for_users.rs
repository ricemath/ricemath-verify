//! Checks that README.md, the crate page, is written for users of the library.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn starts_with_the_crate_name_and_a_description() {
    // Given README.md, when it is read, then the name comes first and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-verify"));
    assert_eq!(lines.next(), Some(""));
    let paragraph = lines.next().unwrap_or_default();
    assert!(paragraph.starts_with("`ricemath-verify` calculates "));
}

#[test]
fn install_example_and_licence_are_in_order() {
    // Given README.md, when it is read, then the main sections have a fixed order.
    let install = line_of("## Install").unwrap();
    let example = line_of("## Example").unwrap();
    let licence = line_of("## Citations and licence").unwrap();
    assert!(install < example && example < licence);
    let command = line_of("cargo add ricemath-verify").unwrap();
    assert!(install < command && command < example);
    if let Some(other) = line_of("## Other languages") {
        assert!(example < other);
    }
}

#[test]
fn has_no_text_about_the_work_on_the_repository() {
    // Given README.md, when it is searched, then no text about the repository work occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README has {text:?}");
    }
}

#[test]
fn each_language_has_a_header_a_status_and_a_document_link() {
    // Given README.md, when it is read, then each language has its header, status and link.
    let (_, after) = README.split_once("\n## Other languages\n").unwrap();
    let (section, _) = after.split_once("\n## ").unwrap();
    let languages = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let parts: Vec<&str> = section.split("\n### ").skip(1).collect();
    assert_eq!(parts.len(), languages.len());
    for (part, (name, document)) in parts.into_iter().zip(languages) {
        assert_eq!(part.lines().next(), Some(name));
        assert!(
            part.contains("\nStatus: complete, not yet published.\n")
                || part.contains("\nStatus: partial.\n"),
            "{name} has no status"
        );
        assert!(
            part.contains(&format!("[{document}]({document})")),
            "{name} has no link"
        );
    }
}
