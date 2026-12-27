//! On Linux the shared library names itself (SONAME), so a program linked with its full path needs only the short name.
#![cfg(all(test, target_os = "linux"))]
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_verify_capi.so";

/// The built shared library in the workspace target folder (debug or release).
fn built_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("target")
        });
    for profile in ["debug", "release"] {
        let path = target.join(profile).join(SHORT);
        if path.is_file() {
            return path;
        }
    }
    panic!(
        "{SHORT} not found under {}; build the capi package first",
        target.display()
    );
}

fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("cannot run {program}: {e}"));
    assert!(
        out.status.success(),
        "{program} {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf-8 output")
}

/// The names of the NEEDED entries of an ELF file, as printed by readelf.
fn needed(path: &Path) -> Vec<String> {
    let text = run("readelf", &["-d", path.to_str().expect("utf-8 path")]);
    text.lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            l.split('[')
                .nth(1)
                .and_then(|s| s.split(']').next())
                .map(str::to_owned)
        })
        .collect()
}

#[test]
fn given_linux_build_when_read_then_soname_is_short_name() {
    // Given the built library, when readelf reads its dynamic section, then the SONAME is lib<name>.so.
    let lib = built_library();
    let text = run("readelf", &["-d", lib.to_str().expect("utf-8 path")]);
    let soname = text.lines().find_map(|l| {
        l.split("Library soname: [")
            .nth(1)
            .and_then(|s| s.split(']').next())
    });
    assert_eq!(soname, Some(SHORT));
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_is_short_name() {
    // Given a program linked with the full path of the library, when readelf reads it, then NEEDED lists only the short name.
    let lib = built_library();
    let dir = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let src = dir.join("main.c");
    let exe = dir.join("main");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    run(
        "cc",
        &[
            "-o",
            exe.to_str().expect("utf-8 path"),
            src.to_str().expect("utf-8 path"),
            "-Wl,--no-as-needed",
            lib.to_str().expect("utf-8 path"),
            "-lm",
            "-ldl",
            "-lpthread",
        ],
    );
    let names = needed(&exe);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(names.iter().any(|n| n == SHORT), "NEEDED is {names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
}
