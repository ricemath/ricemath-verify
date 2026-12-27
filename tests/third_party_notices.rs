//! The NOTICE file carries the licence texts of the compiled crates, and every copy matches it.

use std::fs;
use std::path::Path;
use std::process::Command;

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("cannot read {relative}: {err}"))
}

#[test]
fn notice_has_the_licence_text_of_each_compiled_crate() {
    let notice = read("NOTICE");
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
    assert!(notice.contains("---- pyo3 0.30.1 (MIT OR Apache-2.0) ----"));
}

#[test]
fn libm_is_described_as_mit_only() {
    let notice = read("NOTICE");
    assert!(
        notice.contains("libm (Rust crate), the only dependency, MIT (its Cargo.toml says so)")
    );
    assert!(!notice.contains("libm (Rust crate), the only dependency, MIT OR Apache-2.0"));
}

#[test]
fn language_copies_equal_the_root_notice() {
    assert_eq!(read("go/NOTICE"), read("NOTICE"));
}

#[test]
fn npm_and_c_packages_ship_notice() {
    assert!(read("wasm/build-npm.sh").contains("NOTICE"));
    assert!(read("wasm/js/package.json").contains("\"NOTICE\""));
    assert!(read(".github/workflows/c-release.yml").contains("LICENSE-APACHE NOTICE"));
}

#[test]
fn wheel_carries_notice_and_gate_checks_it() {
    assert!(read("tools/gate.sh").contains("tools/python/stage_licences.sh"));
    assert!(read("tools/gate.sh").contains("tools/python/check_wheel_licences.py target/wheels"));
    assert!(read(".github/workflows/wheels.yml").contains("tools/python/stage_licences.sh"));
    assert!(
        read(".github/workflows/wheels.yml")
            .contains("tools/python/check_wheel_licences.py wheelhouse")
    );
    assert!(read("tools/gate.sh").contains("third_party_notices.py --check"));
}

#[test]
fn wheel_checker_accepts_exact_licences_and_rejects_missing_or_changed_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temp = std::env::temp_dir().join(format!("wheel-licence-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(&temp).unwrap();
    let make_wheel = |mode: &str| {
        let code = r#"import pathlib, sys, zipfile
root = pathlib.Path(sys.argv[1])
out = pathlib.Path(sys.argv[2])
mode = sys.argv[3]
names = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
if mode == "missing":
    names.remove("NOTICE")
with zipfile.ZipFile(out / "wheel.whl", "w") as archive:
    for name in names:
        content = (root / name).read_bytes()
        if mode == "changed" and name == "LICENSE-MIT":
            content += b"changed\n"
        archive.writestr("demo.dist-info/licenses/" + name, content)
"#;
        assert!(
            Command::new("python3")
                .arg("-I")
                .arg("-c")
                .arg(code)
                .arg(root)
                .arg(&temp)
                .arg(mode)
                .status()
                .unwrap()
                .success()
        );
    };
    let run = || {
        Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/python/check_wheel_licences.py"))
            .arg(&temp)
            .status()
            .unwrap()
            .success()
    };
    make_wheel("ok");
    assert!(run());
    make_wheel("missing");
    assert!(!run());
    make_wheel("changed");
    assert!(!run());
    fs::remove_dir_all(temp).unwrap();
}
