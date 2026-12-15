//! Checks that README.md fits the narrow crates.io column.

const README: &str = include_str!("../README.md");

/// Splits the lines into those outside code blocks and those in Rust blocks.
fn split() -> (Vec<&'static str>, Vec<&'static str>) {
    let (mut prose, mut rust) = (Vec::new(), Vec::new());
    let mut fence = None;
    for line in README.lines() {
        if let Some(info) = line.strip_prefix("```") {
            fence = if fence.is_some() { None } else { Some(info) };
        } else if fence.is_none() {
            prose.push(line);
        } else if fence == Some("rust") {
            rust.push(line);
        }
    }
    (prose, rust)
}

#[test]
fn no_table_has_four_or_more_columns() {
    // Given README.md, when its tables are listed, then each has at most three columns.
    for line in split().0.into_iter().filter(|l| l.starts_with('|')) {
        let columns = line.replace("\\|", "").matches('|').count() - 1;
        assert!(columns < 4, "wide table row: {line}");
    }
}

#[test]
fn rust_lines_are_at_most_72_characters() {
    // Given the Rust blocks of README.md, when measured, then no line is longer than 72.
    let rust = split().1;
    assert_ne!(rust, [] as [&str; 0]);
    for line in rust {
        assert!(line.chars().count() <= 72, "long line: {line}");
    }
}

#[test]
fn accuracy_list_keeps_each_function_and_its_rows() {
    // Given the Accuracy section, when its items are read, then 24 functions have all their texts.
    let (_, after) = README.split_once("\n## Accuracy\n").unwrap_or_default();
    let (section, _) = after.split_once("\n## Sources\n").unwrap_or_default();
    let items: Vec<&str> = section.lines().filter(|l| l.starts_with("- `")).collect();
    assert_eq!(items.len(), 24);
    for item in items {
        for part in [
            ": gives ",
            "; rule or method: ",
            "; f64 rows, worst: ",
            "; f32 rows, worst: ",
        ] {
            assert!(item.contains(part), "{item} misses {part:?}");
        }
    }
}
