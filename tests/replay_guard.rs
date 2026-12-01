//! The replay helpers accept the oracle and reject wrong results: each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helpers the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

mod common;

use std::collections::HashMap;

use ricemath_verify::metric::{abs_error, rel_error};
use ricemath_verify::ulp::ulp_distance;
use ricemath_verify::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_a_distance_off_by_one() {
    common::replay_exact("ulp_distance", "f64", |s| {
        let a = common::floats::<f64>(s);
        Ok(ulp_distance(a[0], a[1]).map_or_else(|| "none".to_string(), |d| (d + 1).to_string()))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_a_missing_input_check() {
    common::replay_exact("abs_error", "f32", |s| {
        let a = common::floats::<f32>(s);
        Ok(common::hex((a[1] - a[0]).abs()))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn value_replay_rejects_a_value_off_by_a_small_factor() {
    common::replay_values::<f64, _>("rel_error", |s| {
        let a = common::floats::<f64>(s);
        rel_error(a[0], a[1]).map(|v| v * (1.0 + 1e-14))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn value_replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay_values::<f32, _>("rel_error", |s| {
        let a = common::floats::<f32>(s);
        rel_error(a[0], a[1]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn value_replay_rejects_a_wrong_error_name() {
    common::replay_values::<f64, _>("rel_error", |s| {
        let a = common::floats::<f64>(s);
        rel_error(a[0], a[1]).map_err(|e| match e {
            Error::InvalidInput { .. } => Error::InvalidInput {
                name: "x",
                reason: "test",
            },
            other => other,
        })
    });
}

/// The relative error without the overflow path: `|g - e|` overflows for values near `MAX`,
/// and the fixture rows (PLAN.md, hard cases) reject that form.
#[test]
#[should_panic(expected = "failed rows")]
fn value_replay_rejects_the_relative_error_without_the_overflow_path() {
    common::replay_values::<f64, _>("rel_error", |s| {
        let a = common::floats::<f64>(s);
        rel_error(a[0], a[1]).and_then(|_| {
            let r = (a[1] - a[0]).abs() / a[0].abs();
            if r.is_finite() {
                Ok(r)
            } else {
                Err(Error::NoValue { reason: "test" })
            }
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn exact_replay_rejects_an_abs_error_of_the_wrong_sign() {
    common::replay_exact("abs_error", "f64", |s| {
        let a = common::floats::<f64>(s);
        abs_error(a[0], a[1]).map(|_| common::hex(a[1] - a[0]))
    });
}

/// An error of the token of a fixture row (the reasons are test texts).
fn error_of(token: &str) -> Error {
    if token == "NoValue" {
        Error::NoValue { reason: "oracle" }
    } else if token == "Io" {
        Error::Io { reason: "oracle" }
    } else if let Some(line) = token.strip_prefix("Format:") {
        Error::Format {
            line: line.parse().unwrap_or_else(|e| panic!("{token}: {e}")),
            reason: "oracle",
        }
    } else if let Some(name) = token.strip_prefix("InvalidInput:") {
        Error::InvalidInput {
            name: Box::leak(name.to_string().into_boxed_str()),
            reason: "oracle",
        }
    } else {
        panic!("bad token {token:?}")
    }
}

#[test]
fn exact_replay_accepts_the_oracle_of_every_function() {
    let rows = common::exact_rows();
    let mut keys: Vec<(String, String)> = rows
        .iter()
        .map(|r| (r.function.clone(), r.ty.clone()))
        .collect();
    keys.dedup();
    assert_eq!(keys.len(), 29, "function and type pairs of exact.tsv");
    for (function, ty) in keys {
        let mine: HashMap<String, Result<String, String>> = rows
            .iter()
            .filter(|r| r.function == function && r.ty == ty)
            .map(|r| {
                let v = r.error.clone().map_or_else(|| Ok(r.value.clone()), Err);
                (r.args.clone(), v)
            })
            .collect();
        common::replay_exact(&function, &ty, |s| match &mine[s] {
            Ok(v) => Ok(v.clone()),
            Err(t) => Err(error_of(t)),
        });
    }
}

fn accept_values<T: Float>() -> usize {
    let rows = common::value_rows();
    let ty = common::type_name::<T>();
    let mut names: Vec<String> = rows
        .iter()
        .filter(|r| r.ty == ty)
        .map(|r| r.function.clone())
        .collect();
    names.sort();
    names.dedup();
    for function in &names {
        let mine: HashMap<String, Result<f64, String>> = rows
            .iter()
            .filter(|r| r.function == *function && r.ty == ty)
            .map(|r| {
                let v = r.error.clone().map_or(Ok(r.o), Err);
                (r.args.clone(), v)
            })
            .collect();
        if function == "ulp_error" {
            // The result of ulp_error is f64 in every row.
            common::replay_values_in::<f64, _>(function, ty, |s| match &mine[s] {
                Ok(v) => Ok(*v),
                Err(t) => Err(error_of(t)),
            });
        } else {
            common::replay_values::<T, _>(function, |s| match &mine[s] {
                Ok(v) => Ok(T::from_f64(*v)),
                Err(t) => Err(error_of(t)),
            });
        }
    }
    names.len()
}

#[test]
fn value_replay_accepts_the_oracle_of_every_function() {
    assert_eq!(accept_values::<f64>(), 5);
    assert_eq!(accept_values::<f32>(), 5);
}
