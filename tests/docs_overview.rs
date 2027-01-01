//! Checks of the overview page `docs/pages/functions.md` and its drawing.
use std::fs;

#[path = "support/tool_present.rs"]
mod tool_present;
use tool_present::tool_present;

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
    for bad in [
        "<script",
        "href=",
        "http://www.w3.org/1999/xlink",
        "@font-face",
        "<image",
        "url(http",
    ] {
        assert!(!svg.contains(bad), "found {bad}");
    }
    assert!(!svg.contains(" onload=") && !svg.contains(" onclick="));
    for chunk in svg.split("font-size=\"").skip(1) {
        let n: u32 = chunk
            .split('"')
            .next()
            .expect("size")
            .parse()
            .expect("number");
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

fn section<'a>(page: &'a str, heading: &str, next: &str) -> &'a str {
    page.split_once(heading)
        .expect("section heading")
        .1
        .split_once(next)
        .expect("next heading")
        .0
}

#[test]
fn overview_explains_purpose_and_uses() {
    let page = fs::read_to_string(PAGE).expect("page");
    let opening = section(&page, "## In plain words\n", "### What you can do with it");
    assert!((1..=2).contains(&opening.matches(". ").count().saturating_add(1)));
    let tasks = section(&page, "### What you can do with it", "### Who uses it");
    let bullets: Vec<_> = tasks
        .lines()
        .filter(|line| line.starts_with("- "))
        .collect();
    assert!((3..=8).contains(&bullets.len()));
    assert!(bullets.iter().all(|line| line.contains("](#")));
    let users = section(&page, "### Who uses it", "### Main topics");
    assert!((2..=5).contains(&users.lines().filter(|line| line.starts_with("- ")).count()));
    let topics = section(&page, "### Main topics", "### Worked example");
    for line in topics.lines().filter(|line| line.starts_with("- ")) {
        assert!(line.contains("https://en.wikipedia.org/wiki/"), "{line}");
        assert!(
            line.contains(": "),
            "topic needs a plain explanation: {line}"
        );
    }
}

#[test]
fn worked_example_matches_the_library() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{Tolerance, check, ulp_distance};
    let page = fs::read_to_string(PAGE).expect("page");
    let example = section(&page, "### Worked example", "## Words to know");
    let numbers: Vec<f64> = example
        .split('`')
        .filter_map(|part| part.parse().ok())
        .collect();
    let [expected, got, distance, limit, intermediate] = numbers.as_slice() else {
        panic!("example must mark its five numbers with backticks");
    };
    assert_eq!(ulp_distance(*expected, *intermediate), Some(1));
    assert_eq!(ulp_distance(*intermediate, *got), Some(1));
    let measured = ulp_distance(*expected, *got).expect("finite example");
    assert_eq!(measured.to_string(), distance.to_string());
    let bound: u64 = limit.to_string().parse().expect("whole step limit");
    assert!(check(&Tolerance::ulps(bound), *expected, *got)?);
    assert!(!check(&Tolerance::ulps(0), *expected, *got)?);
    Ok(())
}

#[test]
fn overview_explains_technical_terms() {
    let page = fs::read_to_string(PAGE).expect("page");
    let overview = section(&page, "## In plain words", "## Numbers and ULPs");
    for term in [
        "Fourier transform",
        "Float",
        "Absolute error",
        "Relative error",
        "ULP",
        "NaN",
        "Norm",
        "Vector",
        "Histogram",
        "Axis",
    ] {
        assert!(
            overview.contains(&format!("[{term}](https://en.wikipedia.org/wiki/")),
            "missing reading link for {term}"
        );
    }
    for term in ["Tolerance", "Tier", "Class", "Bin"] {
        assert!(
            overview.contains(&format!(">{term}</abbr>")),
            "missing hover definition for {term}"
        );
    }
    assert!(
        overview
            .contains("<abbr title=\"A number stored with a fixed number of digits\">float</abbr>")
    );
}

#[test]
fn function_map_describes_order_and_alternatives() {
    let page = fs::read_to_string(PAGE).expect("page");
    let map = section(
        &page,
        "## How the parts fit together",
        "## Numbers and ULPs",
    );
    for anchor in [
        "ulp_distance",
        "ulp_error",
        "toleranceabs_rel",
        "toleranceulps",
        "check",
        "first_passing",
        "rel_l2_error",
        "rel_max_error",
        "x_bin",
        "error_bin",
        "scorenew",
        "scoreadd",
        "write_summary",
        "write_markdown",
        "parse_table",
        "read_file",
    ] {
        assert!(
            map.contains(&format!("](#{anchor})")),
            "missing group or alternative: {anchor}"
        );
    }
    assert!(map.contains("Score::add checks each case"));
    assert!(
        map.contains(
            "read the cases, make a tolerance, add each case to a score, write the report"
        )
    );
}

fn python_check(script: &str) {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .expect("python3");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    print!("{}", String::from_utf8_lossy(&output.stdout));
}

#[test]
fn drawings_have_safe_attributes_and_descriptive_alts() {
    python_check(
        r"
from pathlib import Path
import re
import xml.etree.ElementTree as ET
page = Path('docs/pages/functions.md').read_text()
images = re.findall(r'!\[([^\]]+)\]\(\.\./images/([^\)]+\.svg)\)', page)
assert 1 <= len(images) <= 4
for alt, name in images:
    assert len(alt.split()) >= 5
    path = Path('docs/images') / name
    assert path.stat().st_size <= 40 * 1024
    root = ET.parse(path).getroot()
    tags = {node.tag.rsplit('}', 1)[-1] for node in root.iter()}
    assert {'title', 'desc'} <= tags
    assert not tags & {'script', 'image', 'foreignObject', 'style', 'use'}
    sizes = []
    for node in root.iter():
        for attr, value in node.attrib.items():
            local = attr.rsplit('}', 1)[-1].lower()
            assert not local.startswith('on') and local not in {'href', 'src', 'style'}
            assert 'url(' not in value and '@font-face' not in value
            if local == 'font-size':
                sizes.append(float(value.removesuffix('px')))
    assert sizes and min(sizes) >= 12
    assert 'Illustration, not to scale' in ''.join(root.itertext())
print('Accessible SVG structure and Markdown alt text checked')
",
    );
}

#[test]
#[ignore = "fetches reading links; run explicitly where network access is available"]
fn wikipedia_reading_links_resolve() {
    python_check(
        r"
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
from urllib.parse import urlparse
from urllib.request import Request, urlopen
page = Path('docs/pages/functions.md').read_text().split('## Numbers and ULPs')[0]
links = sorted(set(re.findall(r'https://en\.wikipedia\.org/wiki/(?:[^()\s]|\([^()\s]*\))+(?=\))', page)))
assert links, 'no reading links found'
def check(url):
    with urlopen(Request(url, headers={'User-Agent': 'ricemath-verify-doc-link-check/1.0'}), timeout=15) as response:
        dest = urlparse(response.url)
        assert response.status == 200, url
        assert dest.hostname == 'en.wikipedia.org' and dest.path.startswith('/wiki/'), response.url
        assert not any(name in dest.path for name in ('Special:', 'Wikipedia:', 'File:')), response.url
        print(f'{url} -> HTTP {response.status} {response.url}')
with ThreadPoolExecutor(max_workers=16) as pool:
    list(pool.map(check, links))
",
    );
}

#[test]
fn existing_function_sections_are_preserved() {
    // The digest covers every byte after the first function-group heading in the source page.
    python_check(
        r"
from hashlib import sha256
from pathlib import Path
page = Path('docs/pages/functions.md').read_bytes()
functions = page.split(b'\n## Numbers and ULPs\n', 1)[1]
# The second child adds More detail and How it fits; drop them to compare the original facts.
import re
functions = re.sub(rb'\n\n\*\*(More detail|How it fits):\*\* [^\n]*', b'', functions)
# The histogram functions are new sections; drop them too.
functions = re.sub(rb'### merge_histograms\n.*?(?=### Score::new\n)', b'', functions, flags=re.S)
assert sha256(functions).hexdigest() == '3be61fbb0e0e2a10e9c59e7d3a39e0f687179f56da9753814c52cb55542b60dc'
print('Existing function sections match the original source page byte for byte')
",
    );
}
