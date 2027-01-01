//! Given the SPA paper and generated cases, when checked, then the oracle is reproducible.

use core::time::Duration;
use std::process::Command;
use std::time::Instant;

#[path = "support/tool_present.rs"]
mod tool_present;
use tool_present::tool_present;

#[test]
fn spa_example_edges_regeneration_and_manifest() {
    let start = Instant::now();
    if !tool_present("python3", "--version") {
        return;
    }
    let Ok(output) = Command::new("python3")
        .args([
            "-I",
            "tools/oracle/gen_fixtures.py",
            "--date",
            "2026-12-20",
            "--check-solar",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        println!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("SPA checks passed"));
    assert!(start.elapsed() < Duration::from_secs(60));
}

#[test]
fn spa_method_accuracy_and_coefficient_citations() {
    let source = include_str!("../tools/oracle/solar.py");
    assert!(source.contains("def spa("));
    assert!(source.contains("+/-0.0003 degrees"));
    assert!(source.contains("years -2000 to 6000"));
    assert!(source.contains("NREL/TP-560-34302"));
    assert!(source.contains("Table A4.2"));
    assert!(source.contains("Table A4.3"));
    assert!(source.contains("no explicit software licence grant"));
}
