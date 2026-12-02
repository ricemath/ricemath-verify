//! Route O, X and P tests of the signed and the maximum fractional ULP error.
//!
//! Rows of `data/fractional_signed.tsv`, tab-separated: kind (`signed` or `vector`), type
//! (`f64` or `f32`, the type of `got`), args (bit patterns in hex; `oracle,got` for a signed
//! row, `oracles|gots` for a vector row, `-` for an empty list), o (route O value as f64 bits,
//! `-` for an error row), x (route X value as f64 bits, `-` if none), k (the bound multiplier
//! as f64 bits), index (the first index of the maximum, `-` if none), expect (`ok` or the
//! error name: `InvalidInput:oracle`, `InvalidInput:got`, `NoValue`).

use ricemath_verify::Error;
use ricemath_verify::fractional::{max_ulp_error, signed_ulp_error, ulp_error};

const DATA: &str = include_str!("data/fractional_signed.tsv");

/// Row counts: (signed f64 rows, signed f32 rows, vector rows, error rows). The gate of the
/// generator (`tools/oracle/gen_fractional_signed.py`) writes exactly these rows.
const COUNTS: (usize, usize, usize, usize) = (34, 31, 12, 10);

struct Row<'a> {
    kind: &'a str,
    ty: &'a str,
    args: &'a str,
    o: &'a str,
    x: &'a str,
    k: &'a str,
    index: &'a str,
    expect: &'a str,
}

fn rows() -> Vec<Row<'static>> {
    DATA.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            assert_eq!(c.len(), 8, "{l}");
            Row {
                kind: c[0],
                ty: c[1],
                args: c[2],
                o: c[3],
                x: c[4],
                k: c[5],
                index: c[6],
                expect: c[7],
            }
        })
        .collect()
}

fn bits(s: &str) -> u64 {
    u64::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()
}

fn f64_of(s: &str) -> f64 {
    f64::from_bits(bits(s))
}

fn list(s: &str) -> Vec<&str> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').collect()
    }
}

fn name_of(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::NoValue { .. } => "NoValue".to_string(),
        _ => "other".to_string(),
    }
}

fn signed_of(row: &Row<'_>) -> Result<f64, Error> {
    let (o, g) = row.args.split_once(',').unwrap();
    let o = f64_of(o);
    match row.ty {
        "f64" => signed_ulp_error(o, f64::from_bits(bits(g))),
        _ => signed_ulp_error(o, f32::from_bits(bits(g) as u32)),
    }
}

fn ulp_of(row: &Row<'_>, oracle: f64, g: &str) -> Result<f64, Error> {
    match row.ty {
        "f64" => ulp_error(oracle, f64::from_bits(bits(g))),
        _ => ulp_error(oracle, f32::from_bits(bits(g) as u32)),
    }
}

fn max_of(row: &Row<'_>) -> Result<(f64, usize), Error> {
    let (os, gs) = row.args.split_once('|').unwrap();
    let oracle: Vec<f64> = list(os).into_iter().map(f64_of).collect();
    match row.ty {
        "f64" => {
            let got: Vec<f64> = list(gs)
                .into_iter()
                .map(|s| f64::from_bits(bits(s)))
                .collect();
            max_ulp_error(&oracle, &got)
        }
        _ => {
            let got: Vec<f32> = list(gs)
                .into_iter()
                .map(|s| f32::from_bits(bits(s) as u32))
                .collect();
            max_ulp_error(&oracle, &got)
        }
    }
}

fn expected_name<'a>(row: &Row<'a>) -> Option<&'a str> {
    (row.expect != "ok").then_some(row.expect)
}

#[test]
fn data_has_the_counted_rows() {
    let all = rows();
    let count = |kind: &str, ty: &str| {
        all.iter()
            .filter(|r| r.kind == kind && r.ty == ty && r.expect == "ok")
            .count()
    };
    let got = (
        count("signed", "f64"),
        count("signed", "f32"),
        all.iter()
            .filter(|r| r.kind == "max_ulp_error" && r.expect == "ok")
            .count(),
        all.iter().filter(|r| r.expect != "ok").count(),
    );
    assert_eq!(got, COUNTS);
}

#[test]
fn signed_rows_match_route_o_and_route_x() {
    for row in rows()
        .iter()
        .filter(|r| r.kind == "signed_ulp_error" && r.expect == "ok")
    {
        let y = signed_of(row).unwrap_or(f64::NAN);
        let o = f64_of(row.o);
        let x = f64_of(row.x);
        let k = f64_of(row.k);
        let eps = if row.ty == "f64" {
            2f64.powi(-52)
        } else {
            2f64.powi(-23)
        };
        let bound = k * (eps * o.abs() + f64::MIN_POSITIVE);
        assert!((y - o).abs() <= bound, "route O {}: {y} vs {o}", row.args);
        assert!(
            (y - x).abs() <= bound + (x - o).abs(),
            "route X {}",
            row.args
        );
    }
}

#[test]
fn signed_error_rows_give_the_named_variant() {
    let mut seen = 0;
    for row in rows()
        .iter()
        .filter(|r| r.kind == "signed_ulp_error" && r.expect != "ok")
    {
        let e = signed_of(row).expect_err(row.args);
        assert_eq!(name_of(&e), expected_name(row).unwrap(), "{}", row.args);
        seen += 1;
    }
    assert!(seen > 0);
}

#[test]
fn signed_is_the_ulp_error_bit_for_bit() {
    for row in rows()
        .iter()
        .filter(|r| r.kind == "signed_ulp_error" && r.expect == "ok")
    {
        let (o, g) = row.args.split_once(',').unwrap();
        let s = signed_of(row).unwrap();
        let u = ulp_of(row, f64_of(o), g).unwrap();
        assert_eq!(s.abs().to_bits(), u.to_bits(), "{}", row.args);
    }
}

#[test]
fn reflected_got_flips_the_sign() {
    for row in rows()
        .iter()
        .filter(|r| r.kind == "signed_ulp_error" && r.ty == "f64" && r.expect == "ok")
    {
        let (o, g) = row.args.split_once(',').unwrap();
        let o = f64_of(o);
        let g = f64::from_bits(bits(g));
        let reflected = 2.0 * o - g;
        // Exact reflection only: g and o have one sign and |o| <= |g| <= 4 |o| (Sterbenz), so
        // 2 o - g is computed without rounding.
        let exact =
            o != 0.0 && g.signum() == o.signum() && o.abs() <= g.abs() && g.abs() <= 4.0 * o.abs();
        if exact {
            let a = signed_ulp_error(o, g).unwrap();
            let b = signed_ulp_error(o, reflected).unwrap();
            // Zero has no sign for the flip check (0 and -0 compare equal).
            assert_eq!(b, -a, "{o} {g}");
        }
    }
}

#[test]
fn vector_rows_give_the_largest_error_and_its_first_index() {
    let mut seen = 0;
    for row in rows().iter().filter(|r| r.kind == "max_ulp_error") {
        let result = max_of(row);
        if row.expect != "ok" {
            assert_eq!(name_of(&result.unwrap_err()), row.expect, "{}", row.args);
            continue;
        }
        let (value, index) = result.unwrap();
        // Route O is exact; the float mirror is within one rounding of it (bound of route O).
        let eps = if row.ty == "f64" {
            2f64.powi(-52)
        } else {
            2f64.powi(-23)
        };
        let o = f64_of(row.o);
        assert!(
            (value - o).abs() <= 4.0 * (eps * o.abs() + f64::MIN_POSITIVE),
            "{}",
            row.args
        );
        assert_eq!(index.to_string(), row.index, "{}", row.args);
        seen += 1;
    }
    assert!(seen > 0);
}

#[test]
fn vector_maximum_is_the_largest_entry_error() {
    for row in rows()
        .iter()
        .filter(|r| r.kind == "max_ulp_error" && r.expect == "ok")
    {
        let (os, gs) = row.args.split_once('|').unwrap();
        let errors: Vec<f64> = list(os)
            .into_iter()
            .zip(list(gs))
            .map(|(o, g)| ulp_of(row, f64_of(o), g).unwrap())
            .collect();
        let mut best = (errors[0], 0);
        for (i, &e) in errors.iter().enumerate() {
            if e > best.0 {
                best = (e, i);
            }
        }
        assert_eq!(best.1.to_string(), row.index, "{}", row.args);
    }
}
