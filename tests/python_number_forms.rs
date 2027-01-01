//! Python number dispatch uses the generated inventory and preserves the fixture results.
use std::process::Command;

#[test]
fn python_number_forms_cover_inventory_and_reject_loss() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .arg(root.join("python/tests/number_forms_check.py"))
        .env("PYTHONPATH", root.join("python"))
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}
