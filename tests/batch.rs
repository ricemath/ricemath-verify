//! Batch calls preserve scalar results and isolate element failures.
mod common;
use ricemath_verify::{Error, abs_error, batch, fractional, rel_error, ulp_size};

type Binary = fn(&[f64], &[f64], &mut [f64]) -> Result<(), batch::BatchError>;
type Scalar = fn(f64, f64) -> Result<f64, Error>;

fn binary_calls() -> [(Binary, Scalar); 4] {
    [
        (batch::abs_error_batch, abs_error),
        (batch::rel_error_batch, rel_error),
        (batch::ulp_error_batch, fractional::ulp_error),
        (batch::signed_ulp_error_batch, fractional::signed_ulp_error),
    ]
}

fn replay_binary(call: Binary, text: &str) -> Result<f64, Error> {
    let inputs = common::floats::<f64>(text);
    let mut output = [0.0];
    call(&inputs[..1], &inputs[1..], &mut output).map_err(|error| match error {
        batch::BatchError::Element { error, .. } => error,
        batch::BatchError::Length { .. } => Error::InvalidInput {
            name: "fixture",
            reason: "wrong arity",
        },
    })?;
    Ok(output[0])
}

#[test]
fn batch_replays_scalar_oracles_o_and_x() {
    let exact = common::replay_exact("abs_error", "f64", |s| {
        replay_binary(batch::abs_error_batch, s).map(common::hex)
    });
    assert_eq!(exact.counts(), (173, 71, 102));
    let calls: [(&str, Binary); 2] = [
        ("rel_error", batch::rel_error_batch),
        ("ulp_error", batch::ulp_error_batch),
    ];
    for (name, call) in calls {
        let replay = common::replay_values::<f64, _>(name, |s| replay_binary(call, s));
        assert!(replay.worst <= 2.0);
        assert!(replay.counts().0 > 0);
    }
    let replay = common::replay_exact("ulp_size", "f64", |s| {
        let mut output = [0.0];
        batch::ulp_size_batch(&[common::float::<f64>(s)], &mut output).map_err(
            |error| match error {
                batch::BatchError::Element { error, .. } => error,
                batch::BatchError::Length { .. } => Error::InvalidInput {
                    name: "fixture",
                    reason: "wrong arity",
                },
            },
        )?;
        Ok(common::hex(output[0]))
    });
    assert_eq!(replay.counts(), (68, 8, 60));
}

#[test]
fn scalar_bits_at_each_length() -> Result<(), batch::BatchError> {
    for len in [0, 1, 63, 64, 65, 200] {
        let expected: Vec<_> = (0..len).map(|i| f64::from(i) + 1.0).collect();
        let got: Vec<_> = expected.iter().map(|x| x + f64::EPSILON * x).collect();
        for (call, scalar) in binary_calls() {
            let mut output = vec![-1.0; expected.len()];
            call(&expected, &got, &mut output)?;
            for ((&e, &g), value) in expected.iter().zip(&got).zip(output) {
                assert_eq!(Ok(value.to_bits()), scalar(e, g).map(f64::to_bits));
            }
        }
        let mut output = vec![-1.0; expected.len()];
        batch::ulp_size_batch(&expected, &mut output)?;
        for (&x, value) in expected.iter().zip(output) {
            assert_eq!(Ok(value.to_bits()), ulp_size(x).map(f64::to_bits));
        }
    }
    Ok(())
}

#[test]
fn element_errors_keep_first_index_and_finish_output() {
    for (call, scalar) in binary_calls() {
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for len in [1, 63, 64, 65, 200] {
                for position in [0, len / 2, len - 1] {
                    for argument in 0..2 {
                        let mut expected = vec![1.0; len];
                        let mut got = vec![2.0; len];
                        if argument == 0 {
                            *expected.get_mut(position).unwrap() = invalid;
                        } else {
                            *got.get_mut(position).unwrap() = invalid;
                        }
                        let mut output = vec![0.0; len];
                        let result = call(&expected, &got, &mut output);
                        assert_eq!(
                            result,
                            scalar(expected[position], got[position])
                                .map(|_| ())
                                .map_err(|error| batch::BatchError::Element {
                                    index: position,
                                    error
                                })
                        );
                        for (index, ((&e, &g), value)) in
                            expected.iter().zip(&got).zip(output).enumerate()
                        {
                            if index == position {
                                assert!(value.is_nan());
                            } else {
                                assert_eq!(Ok(value.to_bits()), scalar(e, g).map(f64::to_bits));
                            }
                        }
                    }
                }
            }
        }
        let mut output = [0.0; 3];
        let expected = [1.0, f64::NAN, f64::INFINITY];
        let result = call(&expected, &[2.0; 3], &mut output);
        assert_eq!(
            result,
            scalar(f64::NAN, 2.0)
                .map(|_| ())
                .map_err(|error| batch::BatchError::Element { index: 1, error })
        );
        assert!(output.iter().skip(1).all(|x| x.is_nan()));
    }
}

#[test]
fn unary_element_errors_keep_scalar_bits_at_each_length() {
    for len in [1, 63, 64, 65, 200] {
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let position = len / 2;
            let mut input = vec![1.0; len];
            input[position] = invalid;
            let mut output = vec![0.0; len];
            assert_eq!(
                batch::ulp_size_batch(&input, &mut output),
                ulp_size(invalid).map(|_| ()).map_err(|error| {
                    batch::BatchError::Element {
                        index: position,
                        error,
                    }
                })
            );
            for (index, value) in output.into_iter().enumerate() {
                if index == position {
                    assert!(value.is_nan());
                } else {
                    assert_eq!(Ok(value.to_bits()), ulp_size(1.0).map(f64::to_bits));
                }
            }
        }
    }
}

#[test]
fn isolated_zero_domain_error_at_each_length() {
    for len in [1, 63, 64, 65, 200] {
        let mut expected = vec![1.0; len];
        expected[len / 2] = 0.0;
        let mut output = vec![0.0; len];
        assert_eq!(
            batch::rel_error_batch(&expected, &vec![2.0; len], &mut output),
            rel_error(0.0, 2.0).map(|_| ()).map_err(|error| {
                batch::BatchError::Element {
                    index: len / 2,
                    error,
                }
            })
        );
        for (index, value) in output.into_iter().enumerate() {
            if index == len / 2 {
                assert!(value.is_nan());
            } else {
                assert_eq!(Ok(value.to_bits()), rel_error(1.0, 2.0).map(f64::to_bits));
            }
        }
    }
}

#[test]
fn domain_overflow_and_signed_zero_match_scalar() {
    for (call, scalar) in binary_calls() {
        let expected = [0.0, -0.0, f64::MAX, f64::from_bits(1), 1.0];
        let got = [-0.0, 0.0, -f64::MAX, f64::MAX, 1.0];
        let mut output = [0.0; 5];
        let mut first = None;
        for (index, (&e, &g)) in expected.iter().zip(&got).enumerate() {
            if let Err(error) = scalar(e, g) {
                first.get_or_insert(batch::BatchError::Element { index, error });
            }
        }
        assert_eq!(
            call(&expected, &got, &mut output),
            first.map_or(Ok(()), Err)
        );
        for ((&e, &g), value) in expected.iter().zip(&got).zip(output) {
            match scalar(e, g) {
                Ok(want) => assert_eq!(value.to_bits(), want.to_bits()),
                Err(_) => assert!(value.is_nan()),
            }
        }
    }
}

#[test]
fn length_errors_leave_output_unchanged() {
    for (call, _) in binary_calls() {
        for (left, right, out_len) in [
            (0, 1, 1),
            (2, 1, 1),
            (1, 0, 1),
            (1, 2, 1),
            (1, 1, 0),
            (1, 1, 2),
        ] {
            let mut output = vec![-7.0; out_len];
            assert!(matches!(
                call(&vec![1.0; left], &vec![2.0; right], &mut output),
                Err(batch::BatchError::Length { .. })
            ));
            assert!(output.iter().all(|v| v.to_bits() == (-7.0_f64).to_bits()));
        }
    }
    for out_len in [0, 2] {
        let mut output = vec![-7.0; out_len];
        assert!(matches!(
            batch::ulp_size_batch(&[1.0], &mut output),
            Err(batch::BatchError::Length { .. })
        ));
        assert!(output.iter().all(|v| v.to_bits() == (-7.0_f64).to_bits()));
    }
}

#[test]
fn benchmark_page_covers_every_chosen_function() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() {
        println!("SKIP: benchmark page is absent from the packaged crate");
        return;
    }
    let page = std::fs::read_to_string(root.join("docs/benchmarks.md")).unwrap();
    for name in [
        "abs_error",
        "rel_error",
        "ulp_size",
        "ulp_error",
        "signed_ulp_error",
    ] {
        let prefix = format!("| `{name}` | `{name}_batch` |");
        let row = page.lines().find(|line| line.starts_with(&prefix)).unwrap();
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(
            cells
                .get(3)
                .is_some_and(|s| s.starts_with("Yes") || s.starts_with("No"))
        );
        assert!(cells.get(4).is_some_and(|s| s.len() > 30));
    }
    assert!(page.contains("This run measures no speed and implements no SIMD kernel."));
}
