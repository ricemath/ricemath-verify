//! On Linux the shared library names itself (SONAME), so a program linked with its full path needs only the short name.
#![cfg(all(test, target_os = "linux"))]
use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const SHORT: &str = "libricemath_verify_capi.so";

/// The built shared library in the workspace target folder (debug or release).
fn built_library() -> Result<Option<PathBuf>, Box<dyn Error>> {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    };
    let triple = std::env::var_os("RICEMATH_TARGET_TRIPLE");
    let mut roots = Vec::new();
    if let Some(triple) = triple {
        roots.push(target.join(triple));
    }
    roots.push(target.clone());
    roots.push(PathBuf::from("release"));
    for root in roots {
        for profile in ["debug", "release"] {
            let path = root.join(profile).join(SHORT);
            if path.is_file() {
                return Ok(Some(path));
            }
        }
    }
    if cfg!(target_env = "musl") || std::env::var_os("RICEMATH_CROSS_TARGET").is_some() {
        use std::io::Write as _;
        let _ = writeln!(
            std::io::stderr().lock(),
            "{SHORT} is not available for this musl or emulated target; soname check skipped"
        );
        return Ok(None);
    }
    Err(format!(
        "{SHORT} not found under {}; build the capi package first",
        target.display()
    )
    .into())
}

fn run(program: &str, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let out = Command::new(program).args(args).output()?;
    if !out.status.success() {
        return Err(format!(
            "{program} {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

/// The names of the NEEDED entries of an ELF file, as printed by readelf.
fn needed(path: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let text = run(
        "readelf",
        &["-d", path.to_str().ok_or("path is not utf-8")?],
    )?;
    Ok(text
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1).and_then(|s| s.split(']').next()))
        .map(str::to_owned)
        .collect())
}

#[test]
fn given_linux_build_when_read_then_soname_is_short_name() -> TestResult {
    // Given the built library, when readelf reads its dynamic section, then the SONAME is lib<name>.so.
    let Some(lib) = built_library()? else {
        return Ok(());
    };
    let text = run("readelf", &["-d", lib.to_str().ok_or("path is not utf-8")?])?;
    let soname = text.lines().find_map(|l| {
        l.split("Library soname: [")
            .nth(1)
            .and_then(|s| s.split(']').next())
    });
    assert_eq!(soname, Some(SHORT));
    Ok(())
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_is_short_name() -> TestResult {
    // Given a program linked with the full path of the library, when readelf reads it, then NEEDED lists only the short name.
    let Some(lib) = built_library()? else {
        return Ok(());
    };
    let dir = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let src = dir.join("main.c");
    let exe = dir.join("main");
    std::fs::write(&src, "int main(void) { return 0; }\n")?;
    let lib_path = lib.to_str().ok_or("path is not utf-8")?;
    let exe_path = exe.to_str().ok_or("path is not utf-8")?;
    let src_path = src.to_str().ok_or("path is not utf-8")?;
    let linked = run(
        "cc",
        &[
            "-o",
            exe_path,
            src_path,
            "-Wl,--no-as-needed",
            lib_path,
            "-lm",
            "-ldl",
            "-lpthread",
        ],
    );
    let names = match linked {
        Ok(_) => needed(&exe),
        Err(e) => Err(e),
    };
    let _ = std::fs::remove_dir_all(&dir);
    let names = names?;
    assert!(names.iter().any(|n| n == SHORT), "NEEDED is {names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
    Ok(())
}
