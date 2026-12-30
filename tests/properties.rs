//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_verify::field::write_repr_f32;
use ricemath_verify::fractional::{max_ulp_error, signed_ulp_error};
use ricemath_verify::histogram::{error_quantile, histogram_total, merge_histograms};
use ricemath_verify::score::growth_fit;
use ricemath_verify::tolerance::{min_abs, min_rel};
use ricemath_verify::vector::{l1_norm, max_ulp_distance};
use ricemath_verify::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The next float above `x` (x is positive and finite here).
fn next_up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

#[test]
fn ulp_distance_is_a_symmetric_metric_and_counts_neighbours() {
    law(1, [(0.001, 1000.0), (0.001, 1000.0)], |[a, b]| {
        assert_eq!(ulp_distance(a, a), Some(0));
        assert_eq!(ulp_distance(a, b), ulp_distance(b, a), "{a} {b}");
        assert_eq!(ulp_distance(a, next_up(a)), Some(1), "{a}");
        assert_eq!(ulp_distance(-a, -b), ulp_distance(a, b), "{a} {b}");
    });
}

#[test]
fn ulp_size_is_the_gap_to_the_next_float() {
    law(2, [(0.001, 1000.0)], |[a]| {
        let size = ulp_size(a).unwrap();
        assert_eq!(a + size, next_up(a), "{a}");
        assert_eq!(ulp_size(-a), Ok(size));
    });
}

#[test]
fn errors_are_symmetric_and_obey_the_scale_law() {
    law(
        3,
        [(0.5, 100.0), (0.5, 100.0), (-30.0, 30.0)],
        |[a, b, e]| {
            // A power of two scales exactly, so the relative error does not change.
            let k = libm::exp2(libm::floor(e));
            assert_eq!(abs_error(a, b), abs_error(b, a));
            assert_eq!(
                abs_error(k * a, k * b).unwrap(),
                k * abs_error(a, b).unwrap()
            );
            close(
                "rel",
                rel_error(k * a, k * b).unwrap(),
                rel_error(a, b).unwrap(),
                1e-15,
            );
            assert_eq!(abs_error(a, a), Ok(0.0));
        },
    );
}

#[test]
fn min_bounds_pass_their_own_check_and_the_next_smaller_fails() {
    law(4, [(0.5, 100.0), (0.5, 100.0)], |[a, b]| {
        let abs = min_abs(a, b).unwrap();
        assert_eq!(
            check(&Tolerance::abs_rel(abs, 0.0).unwrap(), a, b),
            Ok(true)
        );
        if abs > 0.0 {
            let smaller = Tolerance::abs_rel(f64::from_bits(abs.to_bits() - 1), 0.0).unwrap();
            assert_eq!(check(&smaller, a, b), Ok(false), "{a} {b}");
        }
        let rel = min_rel(a, b).unwrap();
        assert!(rel >= 0.0);
        let first = first_passing(
            &[Tolerance::ulps(0), Tolerance::abs_rel(abs, 0.0).unwrap()],
            a,
            b,
        );
        assert_eq!(first, Ok(Some(usize::from(a.to_bits() != b.to_bits()))));
    });
}

#[test]
fn the_vector_norm_scales_and_the_errors_are_zero_for_equal_vectors() {
    law(
        5,
        [(0.5, 10.0), (0.5, 10.0), (0.5, 10.0), (-20.0, 20.0)],
        |[a, b, c, e]| {
            let k = libm::exp2(libm::floor(e));
            let x = [a, b, c];
            let scaled = [k * a, k * b, k * c];
            close(
                "l2",
                l2_norm(&scaled).unwrap(),
                k * l2_norm(&x).unwrap(),
                1e-15,
            );
            close(
                "l1",
                l1_norm(&scaled).unwrap(),
                k * l1_norm(&x).unwrap(),
                1e-15,
            );
            let l2 = l2_norm(&x).unwrap();
            // The norms are ordered: max <= l2 <= l1, with a rounding allowance of 4 ulps.
            assert!(l2 <= l1_norm(&x).unwrap() * (1.0 + 1e-15));
            assert!(a.max(b).max(c) <= l2 * (1.0 + 1e-15));
            assert_eq!(rel_l2_error(&x, &x), Ok(0.0));
            assert_eq!(rel_max_error(&x, &x), Ok(0.0));
            assert_eq!(max_abs_error(&x, &x), Ok((0.0, 0)));
            assert_eq!(max_ulp_distance(&x, &x), Ok((0, 0)));
        },
    );
}

#[test]
fn the_signed_ulp_error_has_the_size_of_the_ulp_error() {
    law(6, [(0.5, 100.0), (-8.0, 8.0)], |[a, e]| {
        let got = a * (1.0 + e * 1e-15);
        let signed = signed_ulp_error(a, got).unwrap();
        assert_eq!(signed.abs(), ulp_error(a, got).unwrap(), "{a} {got}");
        assert_eq!(signed_ulp_error(a, a), Ok(0.0));
        assert_eq!(max_ulp_error(&[a], &[got]), Ok((signed.abs(), 0)));
    });
}

#[test]
fn the_growth_fit_recovers_a_power_law() {
    law(7, [(0.5, 3.0), (-40.0, -30.0)], |[p, c]| {
        let sizes = [8.0, 64.0, 512.0, 4096.0];
        let errors = sizes.map(|n| libm::exp2(p * libm::log2(n) + c));
        let (fit_p, fit_c) = growth_fit(&sizes, &errors).unwrap();
        // The documented method works in f64 with log2: the error stays near 1e-13 of the values.
        close("p", fit_p, p, 1e-12);
        close("c", fit_c, c, 1e-12);
    });
}

#[test]
fn the_histogram_counts_each_case_once_and_merging_adds() {
    law(
        8,
        [(-1.0, 5.0), (0.0, 12.0), (0.0, 1.0)],
        |[x, ulps, none]| {
            let axis = Axis::Linear { lo: 0.0, hi: 4.0 };
            let (mut a, mut b) = (
                Histogram::<4, 5>::new(axis).unwrap(),
                Histogram::<4, 5>::new(axis).unwrap(),
            );
            let ulps = if none < 0.1 {
                None
            } else {
                Some(ulps.to_bits() >> 60)
            };
            a.add(x, ulps);
            b.add(x + 0.5, ulps);
            b.add(x, ulps);
            assert_eq!(histogram_total(&a), 1);
            assert_eq!(histogram_total(&b), 2);
            merge_histograms(&mut a, &b).unwrap();
            assert_eq!(histogram_total(&a), 3);
            // The quantile index does not fall when the fraction grows.
            let low = error_quantile(&a, 1, 4).unwrap();
            let high = error_quantile(&a, 3, 4).unwrap();
            assert!(low <= high, "{low:?} {high:?}");
        },
    );
}

#[test]
fn the_text_of_a_float_gives_the_same_bits_back() {
    law(9, [(-1.0e6, 1.0e6), (-30.0, 30.0)], |[a, e]| {
        let x = a * libm::exp2(libm::floor(e));
        let mut text = String::new();
        write_repr_f64(&mut text, x).unwrap();
        assert_eq!(parse_f64(&text).unwrap().to_bits(), x.to_bits(), "{text}");
        let y = <f32 as Float>::from_f64(x);
        let mut text = String::new();
        write_repr_f32(&mut text, y).unwrap();
        assert_eq!(parse_f32(&text).unwrap().to_bits(), y.to_bits(), "{text}");
    });
}
