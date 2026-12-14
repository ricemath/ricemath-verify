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
    assert!(
        lines
            .next()
            .unwrap_or_default()
            .starts_with("**Languages:**")
    );
    assert_eq!(lines.next(), Some(""));
    let paragraph = lines.next().unwrap_or_default();
    assert!(paragraph.starts_with("`ricemath-verify` is a small library"));
}

#[test]
fn sections_are_in_the_planned_order() {
    // Given README.md, when it is read, then the main sections have a fixed order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
        "<!-- user-page -->",
    ];
    let mut last = 0;
    for heading in order {
        let at = line_of(heading).unwrap_or_else(|| panic!("README has no {heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let languages = README.lines().position(|l| l.starts_with("**Languages:**"));
    assert!(languages.unwrap() < line_of("## Install").unwrap());
    let command = line_of("cargo add ricemath-verify").unwrap();
    assert!(
        line_of("## Install").unwrap() < command && command < line_of("## Quick start").unwrap()
    );
}

#[test]
fn has_no_other_languages_section() {
    // Given README.md, when it is searched, then the old section is gone.
    assert!(line_of("## Other languages").is_none());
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
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
    ] {
        assert!(!README.contains(text), "README has {text:?}");
    }
}
