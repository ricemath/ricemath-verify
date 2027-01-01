//! Runnable guide examples and checks that guide blocks stay in sync with these tests.

#[path = "support/tool_present.rs"]
mod tool_present;
use tool_present::tool_present;

#[test]
fn absolute_and_relative_error_of_a_computed_value_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{abs_error, rel_error};

    let expected = 4.0_f64; // metres
    let got = 5.0_f64; // metres
    let absolute = abs_error(expected, got)?;
    let relative = rel_error(expected, got)?;
    println!("absolute={absolute} m; relative={relative}");
    assert_eq!((absolute, relative), (1.0, 0.25));
    assert!(rel_error(0.0_f32, 1.0).is_err());
    assert!(abs_error(f32::MAX, -f32::MAX).is_err());
    Ok(())
}

#[test]
fn ulp_distance_of_two_floats_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{class_match, ulp_distance, ulp_size};

    let expected = 0.1_f64; // dimensionless
    let got = f64::from_bits(expected.to_bits() + 2);
    let distance = ulp_distance(expected, got);
    let spacing = ulp_size(expected)?;
    println!("distance={distance:?} ULP steps; spacing={spacing}");
    assert_eq!(distance, Some(2));
    assert_eq!(ulp_distance(0.0_f32, -0.0), Some(0));
    assert!(!class_match(0.0_f32, -0.0));
    assert_eq!(ulp_distance(f64::MAX, f64::INFINITY), None);
    Ok(())
}

#[test]
fn check_result_against_tolerance_tiers_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{Tolerance, check, first_passing};

    let expected = 1.0_f64; // dimensionless
    let got = f64::from_bits(expected.to_bits() + 2);
    let tiers = [Tolerance::ulps(0), Tolerance::ulps(2)];
    let tier = first_passing(&tiers, expected, got)?;
    let bound = Tolerance::abs_rel(0.25_f64, 0.0)?;
    let passes = check(&bound, 1.0, 1.25)?;
    println!("first tier={tier:?}; absolute bound passes={passes}");
    assert_eq!(tier, Some(1));
    assert!(passes);
    let relative_only = Tolerance::abs_rel(0.0_f32, f32::EPSILON)?;
    assert!(check(&relative_only, 0.0, 0.0).is_err());
    Ok(())
}

#[test]
fn norm_errors_of_vectors_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{l2_norm, max_abs_error, rel_l2_error, rel_max_error};

    let expected = [3.0_f64, -4.0]; // metres per component
    let got = [3.0_f64, -3.0]; // metres per component
    let norm = l2_norm(&expected)?;
    let relative_l2 = rel_l2_error(&expected, &got)?;
    let relative_max = rel_max_error(&expected, &got)?;
    let largest = max_abs_error(&expected, &got)?;
    println!(
        "norm={norm} m; relative L2={relative_l2}; relative max={relative_max}; largest={largest:?} (m, index)"
    );
    assert_eq!(
        (norm, relative_l2, relative_max, largest),
        (5.0, 0.2, 0.25, (1.0, 1))
    );
    assert!(rel_l2_error(&[0.0_f32], &[1.0]).is_err());
    assert!(l2_norm(&[f32::MAX, f32::MAX]).is_err());
    Ok(())
}

#[test]
fn error_in_ulps_of_an_oracle_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::ulp_error;

    let oracle = 1.0 + f64::from(f32::EPSILON) / 4.0; // dimensionless, f64
    let got = 1.0_f32; // dimensionless, computed in f32
    let error = ulp_error(oracle, got)?;
    println!("error={error} f32 ULP");
    assert_eq!(error, 0.25);
    assert_eq!(ulp_error(0.0, -0.0_f32), Ok(0.0));
    assert!(ulp_error(f64::MAX, 1.0_f32).is_err());
    Ok(())
}

#[test]
fn read_fixture_tsv_files_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::{Error, parse_f64, parse_table};

    let text = "# fixture\nname\tvalue\ncase_a\t0.5\ncase_b\t2\n";
    let table = parse_table(text)?;
    let mut total = 0.0_f64;
    for record in table.records() {
        let field = record.get(&table, "value").ok_or(Error::NoValue {
            reason: "no value column",
        })?;
        total += parse_f64(field)?;
    }
    println!(
        "columns={} records={} total={total}",
        table.column_count(),
        table.record_count()
    );
    assert_eq!(
        (table.header_lines(), table.record_count(), total),
        (1, 2, 2.5)
    );
    assert_eq!(table.column("value"), Some(1));
    assert!(matches!(
        parse_table("a\ta\n"),
        Err(Error::Format { line: 1, .. })
    ));
    assert!(parse_f64("not a number").is_err());
    Ok(())
}

#[test]
fn write_markdown_accuracy_report_block_1() -> Result<(), ricemath_verify::Error> {
    use ricemath_verify::histogram::{Axis, Histogram};
    use ricemath_verify::report::write_markdown;
    use ricemath_verify::score::{Score, write_summary};
    use ricemath_verify::tolerance::Tolerance;

    let histogram = Histogram::<1, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 })?;
    let mut score = Score::new([Tolerance::<f64>::ulps(0)], histogram)?;
    score.add(7, 0.5, 1.0, 1.5); // case 7, input 0.5, expected 1.0, got 1.5 (dimensionless)
    let mut text = String::new();
    write_markdown(&mut text, "sample", &score).unwrap();
    let mut line = String::new();
    write_summary(&mut line, &score).unwrap();
    println!("{text}{line}");
    assert!(text.starts_with("## sample\n\n| measure | value |\n"));
    assert!(text.contains("| largest absolute error | 0.5 (case 7) |\n"));
    assert!(Histogram::<1, 3>::new(Axis::Linear { lo: 1.0, hi: 0.0 }).is_err());
    Ok(())
}

#[test]
fn every_readme_and_guide_link_resolves() {
    // Given README.md and docs/guide pages, when links are read, then each target file exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        files.push(entry.unwrap().path());
    }
    let mut checked = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or_default();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let path = target.split('#').next().unwrap_or_default();
            let base = file.parent().unwrap();
            assert!(
                base.join(path).exists(),
                "{} links to missing {target}",
                file.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 20);
}

#[test]
fn index_lists_every_guide_page() {
    let index = include_str!("../docs/guide/index.md");
    let readme = include_str!("../README.md");
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/guide")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name != "index.md" {
            assert!(index.contains(&name), "index misses {name}");
            assert!(readme.contains(&name), "README misses {name}");
        }
    }
    assert!(index.contains("## Which function do I need?"));
}

#[test]
fn guide_pages_have_sections_and_tested_rust_blocks() {
    // Given the README tasks, when read, then each guide has a tested block.
    let pages = [
        include_str!("../docs/guide/read-tsv-data-files.md"),
        include_str!("../docs/guide/write-markdown-accuracy-report.md"),
        include_str!("../docs/guide/absolute-and-relative-error-of-a-computed-value.md"),
        include_str!("../docs/guide/ulp-distance-of-two-floats.md"),
        include_str!("../docs/guide/check-result-against-tolerance-tiers.md"),
        include_str!("../docs/guide/norm-errors-of-vectors.md"),
        include_str!("../docs/guide/error-in-ulps-of-an-oracle.md"),
    ];
    let normalize = |s: &str| s.lines().map(str::trim).collect::<Vec<_>>().join("\n");
    let tests = normalize(include_str!("doc_examples.rs"));
    for page in pages {
        assert!(page.lines().count() <= 70);
        for section in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "missing {section}");
        }
        let mut blocks = 0;
        for rest in page.split("```rust\n").skip(1) {
            let (block, _) = rest.split_once("```").unwrap_or_default();
            assert_ne!(block, "");
            assert!(
                tests.contains(&normalize(block)),
                "guide block differs from test"
            );
            blocks += 1;
        }
        assert_eq!(blocks, 1);
    }
}

/// Finds the compiled library next to the running test binary.
fn library_rlib(deps: &[std::path::PathBuf]) -> std::path::PathBuf {
    let mut best: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for entry in deps.iter().flat_map(|dir| std::fs::read_dir(dir).unwrap()) {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.starts_with("libricemath_verify-")
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("rlib"))
        {
            let time = std::fs::metadata(&path).unwrap().modified().unwrap();
            if best.as_ref().is_none_or(|(t, _)| time > *t) {
                best = Some((time, path));
            }
        }
    }
    best.expect("no compiled library found").1
}

/// Reads the processor and the system of the host from the text of `rustc -vV`.
#[cfg(unix)]
fn host_arch_and_os(version: &str) -> Result<(String, String), String> {
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host:"))
        .ok_or_else(|| "rustc -vV has no host line".to_string())?
        .trim();
    let mut parts = host.split('-');
    let arch = parts.next().unwrap_or_default();
    let os = parts
        .nth(1)
        .ok_or_else(|| format!("host {host} has no system part"))?;
    let os = if os == "darwin" { "macos" } else { os };
    Ok((arch.to_string(), os.to_string()))
}

/// Says whether rustc builds for the processor `arch` and the system `os` of the running program.
#[cfg(unix)]
fn rustc_builds_for(version: &str, arch: &str, os: &str) -> Result<bool, String> {
    let (host_arch, host_os) = host_arch_and_os(version)?;
    Ok(host_arch == arch && host_os == os)
}

#[cfg(unix)]
#[test]
fn rustc_host_must_match_the_running_program() {
    let version = "rustc 1.0.0\nhost: x86_64-unknown-linux-gnu\nrelease: 1.0.0\n";
    assert_eq!(rustc_builds_for(version, "x86_64", "linux"), Ok(true));
    assert_eq!(rustc_builds_for(version, "aarch64", "linux"), Ok(false));
    assert_eq!(rustc_builds_for(version, "x86_64", "macos"), Ok(false));
    let apple = "host: aarch64-apple-darwin\n";
    assert_eq!(rustc_builds_for(apple, "aarch64", "macos"), Ok(true));
    assert!(rustc_builds_for("rustc 1.0.0\nrelease: 1.0.0\n", "x86_64", "linux").is_err());
}

/// Says whether `rustc` builds for this program's system; prints one line and says no when it does not.
#[cfg(unix)]
fn rustc_builds_for_this_system() -> bool {
    let host = std::process::Command::new("rustc")
        .arg("-vV")
        .output()
        .unwrap();
    let version = String::from_utf8_lossy(&host.stdout);
    let (arch, os) = (std::env::consts::ARCH, std::env::consts::OS);
    if rustc_builds_for(&version, arch, os).unwrap_or_else(|e| panic!("{e}")) {
        return true;
    }
    let (host_arch, host_os) = host_arch_and_os(&version).unwrap_or_else(|e| panic!("{e}"));
    println!("skipped: rustc builds for {host_arch} {host_os}; this program runs on {arch} {os}");
    false
}

#[cfg(unix)]
#[test]
fn readme_examples_run_and_print_the_block_after_them() {
    if !tool_present("cc", "--version") || !rustc_builds_for_this_system() {
        return;
    }
    // Given each README example block, when it is compiled and run, then its output is the text block after it.
    let readme = include_str!("../README.md");
    let exe = std::env::current_exe().unwrap();
    // The test binary is in `<build>/<crate>/<hash>/out`; the libraries are in sibling folders.
    let build = exe.ancestors().nth(4).unwrap();
    let mut deps = Vec::new();
    for krate in std::fs::read_dir(build).unwrap() {
        for hash in std::fs::read_dir(krate.unwrap().path())
            .into_iter()
            .flatten()
        {
            let out = hash.unwrap().path().join("out");
            if out.is_dir() {
                deps.push(out);
            }
        }
    }
    deps.push(exe.parent().unwrap().to_path_buf());
    let rlib = library_rlib(&deps);
    let work = std::env::temp_dir().join(format!("readme_examples_{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let mut run = 0;
    for (index, rest) in readme.split("```rust\n").skip(1).enumerate() {
        let (code, after) = rest.split_once("```").unwrap();
        if !code.contains("fn main") {
            continue;
        }
        let after = after.trim_start_matches('\n');
        let expected = after
            .strip_prefix("```text\n")
            .and_then(|text| text.split_once("```"))
            .unwrap_or_else(|| panic!("example {index} has no output block"))
            .0;
        let source = work.join(format!("example_{index}.rs"));
        let binary = work.join(format!("example_{index}"));
        std::fs::write(&source, code).unwrap();
        let build = std::process::Command::new("rustc")
            .args(["--edition", "2024", "-o"])
            .arg(&binary)
            .args(
                deps.iter()
                    .flat_map(|dir| ["-L".to_string(), format!("dependency={}", dir.display())]),
            )
            .arg("--extern")
            .arg(format!("ricemath_verify={}", rlib.display()))
            .arg(&source)
            .output()
            .unwrap();
        // `read_file` exists with the feature `std` only, so a library file built without it cannot run this example.
        if !build.status.success()
            && code.contains("read_file")
            && String::from_utf8_lossy(&build.stderr).contains("no `read_file` in the root")
        {
            continue;
        }
        assert!(
            build.status.success(),
            "example {index} does not build: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        let output = std::process::Command::new(&binary).output().unwrap();
        assert!(output.status.success(), "example {index} fails");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "example {index} prints other text"
        );
        run += 1;
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(run >= 20, "only {run} examples ran");
}

#[test]
fn worked_examples_run_and_print_the_documented_result() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        println!("skipped: docs/pages is not in the unpacked crate");
        return;
    }
    let page_path = folder.join("examples.md");
    assert!(page_path.is_file(), "docs/pages/examples.md is missing");
    let page = std::fs::read_to_string(page_path).unwrap();
    let exe = std::env::current_exe().unwrap();
    let build = exe.ancestors().nth(4).unwrap();
    let mut deps = Vec::new();
    for krate in std::fs::read_dir(build).unwrap() {
        for hash in std::fs::read_dir(krate.unwrap().path())
            .into_iter()
            .flatten()
        {
            let out = hash.unwrap().path().join("out");
            if out.is_dir() {
                deps.push(out);
            }
        }
    }
    deps.push(exe.parent().unwrap().to_path_buf());
    let rlib = library_rlib(&deps);
    let work = std::env::temp_dir().join(format!("worked_examples_{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let sections = page.split("## ").skip(1).collect::<Vec<_>>();
    assert!(sections.len() >= 3, "page has fewer than three examples");
    for (index, section) in sections.iter().enumerate() {
        check_worked_example(section, index, &deps, &rlib, &work);
    }
    let _ = std::fs::remove_dir_all(work);
}

fn check_worked_example(
    section: &str,
    index: usize,
    deps: &[std::path::PathBuf],
    rlib: &std::path::Path,
    work: &std::path::Path,
) {
    use std::process::Command;

    let heading = section.lines().next().unwrap_or_default();
    let (rust_code, after_rust) = section
        .split_once("```rust\n")
        .unwrap_or_else(|| panic!("worked example {heading:?} has no Rust block"))
        .1
        .split_once("```")
        .unwrap();
    let (python_code, after_python) = after_rust
        .split_once("```python\n")
        .unwrap_or_else(|| panic!("worked example {heading:?} has no Python block"))
        .1
        .split_once("```")
        .unwrap();
    let expected = after_python
        .split_once("```text\n")
        .unwrap_or_else(|| panic!("worked example {heading:?} has no result block"))
        .1
        .split_once("```")
        .unwrap()
        .0;
    let source = work.join(format!("example_{index}.rs"));
    let binary = work.join(format!("example_{index}"));
    std::fs::write(&source, rust_code).unwrap();
    let compile = Command::new("rustc")
        .args(["--edition", "2024", "-o"])
        .arg(&binary)
        .args(
            deps.iter()
                .flat_map(|dir| ["-L".to_string(), format!("dependency={}", dir.display())]),
        )
        .arg("--extern")
        .arg(format!("ricemath_verify={}", rlib.display()))
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "worked example {heading:?} does not compile: {}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let rust_output = Command::new(&binary).output().unwrap();
    assert!(
        rust_output.status.success(),
        "worked example {heading:?} fails in Rust"
    );
    assert_eq!(
        String::from_utf8_lossy(&rust_output.stdout),
        expected,
        "Rust output for {heading}"
    );
    let python_output = Command::new("python3")
        .arg("-c")
        .arg(python_code)
        .output()
        .unwrap();
    assert!(
        python_output.status.success(),
        "worked example {heading:?} fails in Python"
    );
    assert_eq!(
        String::from_utf8_lossy(&python_output.stdout),
        expected,
        "Python output for {heading}"
    );
    assert!(
        python_output.stderr.is_empty(),
        "Python example {heading:?} writes to stderr"
    );
}
