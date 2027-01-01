//! Python number dispatch uses the generated inventory and preserves the fixture results.
use std::process::Command;

#[test]
fn python_number_forms_cover_inventory_and_reject_loss() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root
        .join("python/tests/test_number_forms_probe.py")
        .is_file()
    {
        return; // The published Rust package does not contain the Python binding.
    }
    if !root
        .join("target/release/libricemath_verify_capi.so")
        .is_file()
    {
        let built = Command::new("nice")
            .args([
                "-n",
                "10",
                "cargo",
                "build",
                "--offline",
                "--locked",
                "-j",
                "2",
                "--release",
                "-p",
                "ricemath-verify-capi",
            ])
            .current_dir(root)
            .status()
            .unwrap();
        assert!(built.success());
    }
    let output = Command::new("python3")
        .arg(root.join("python/tests/test_number_forms_probe.py"))
        .env("PYTHONPATH", root.join("python"))
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
