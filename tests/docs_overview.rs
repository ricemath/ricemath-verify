//! Checks of the overview page `docs/pages/functions.md` and its drawing.
use std::fs;

const PAGE: &str = "docs/pages/functions.md";
const SVG: &str = "docs/images/function-groups.svg";

#[test]
fn overview_has_required_sections_in_order() {
    let page = fs::read_to_string(PAGE).expect("page");
    let mut at = 0;
    for h in [
        "## In plain words",
        "### What you can do with it",
        "### Who uses it",
        "### Main topics",
        "### Worked example",
        "## Words to know",
        "## How the parts fit together",
        "## Numbers and ULPs",
    ] {
        let pos = page[at..].find(h).unwrap_or_else(|| panic!("missing {h}"));
        at += pos + h.len();
    }
}

#[test]
fn drawing_is_small_accessible_and_self_contained() {
    let svg = fs::read_to_string(SVG).expect("svg");
    assert!(svg.len() <= 40 * 1024);
    assert!(svg.contains("<title") && svg.contains("<desc"));
    for bad in ["<script", "href=", "http://www.w3.org/1999/xlink", "@font-face", "<image", "url(http"] {
        assert!(!svg.contains(bad), "found {bad}");
    }
    assert!(!svg.contains(" onload=") && !svg.contains(" onclick="));
    for chunk in svg.split("font-size=\"").skip(1) {
        let n: u32 = chunk.split('"').next().expect("size").parse().expect("number");
        assert!(n >= 12);
    }
    let page = fs::read_to_string(PAGE).expect("page");
    assert!(page.contains("](../images/function-groups.svg)"));
}

#[test]
fn local_anchors_point_to_existing_headings() {
    let page = fs::read_to_string(PAGE).expect("page");
    let slugs: Vec<String> = page
        .lines()
        .filter(|l| l.starts_with('#'))
        .map(|l| {
            l.trim_start_matches('#')
                .trim()
                .to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == ' ' || *c == '-')
                .map(|c| if c == ' ' { '-' } else { c })
                .collect()
        })
        .collect();
    for part in page.split("](#").skip(1) {
        let a = part.split(')').next().expect("anchor");
        assert!(slugs.iter().any(|s| s == a), "dead anchor {a}");
    }
}
