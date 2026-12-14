#![allow(missing_docs, unreachable_pub, clippy::all)]
include!("/tmp/rsgen_943227/mods.rs");

#[test]
fn dump() {
    let outs = readme_examples::outputs();
    let lines: Vec<String> = outs.iter().map(|o| format!("{o:?}")).collect();
    std::fs::write("/tmp/rsgen_943227/outputs_dbg.txt", lines.join("\n")).unwrap();
}
