//! Coverage of the C number forms against the shared index.
use std::{fs, path::Path};

#[test]
fn indexed_forms_have_an_export_or_a_page_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_verify.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for line in index.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if row[column] != "-" {
                let name = format!("rm_verify_{}_{}", row[1], suffix);
                assert!(
                    header.contains(&format!("{name}(")) || page.contains(&format!("`{name}`: ")),
                    "missing form or reason: {name}"
                );
            }
        }
    }
}
