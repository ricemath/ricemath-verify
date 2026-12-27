//! The float trait of the crate: the operations that the metrics need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! The bit pattern of a value is available as `u64` (the `f32` pattern in the low 32 bits),
//! because the ULP distance and the class of a value come from the bit pattern. Every
//! function that is not exact in IEEE 754 arithmetic (`sqrt`), and the exact helpers `frexp`
//! and `ldexp`, go through the crate `libm`, so a function gives the same bits on every
//! platform for numbers, zeros and infinities. Whether a result is NaN is the same on every
//! platform; the sign and payload bits of a NaN can differ between platforms.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;
    /// The number of bits of the type (32 or 64).
    const BITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The bit pattern, widened to `u64` (an `f32` pattern is in the low 32 bits).
    #[must_use]
    fn to_bits_u64(self) -> u64;
    /// The value of a bit pattern; only the low [`Float::BITS`] bits of `bits` are used.
    #[must_use]
    fn from_bits_u64(bits: u64) -> Self;
    /// The absolute value (the sign bit cleared; also for NaN and -0).
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The mantissa `m` and the exponent `e` with `self = m * 2^e`, `0.5 <= |m| < 1` (libm
    /// `frexp`); `(0, 0)` for 0. Exact.
    #[must_use]
    fn frexp(self) -> (Self, i32);
    /// `self * 2^e` (libm `ldexp`): exact unless the result overflows or is subnormal.
    #[must_use]
    fn ldexp(self, e: i32) -> Self;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
    /// True when the value is NaN (any payload, any sign).
    #[must_use]
    fn is_nan(self) -> bool;
    /// True when the sign bit is set (also for -0 and for a NaN with the sign bit).
    #[must_use]
    fn is_sign_negative(self) -> bool {
        (self.to_bits_u64() >> (Self::BITS - 1)) & 1 == 1
    }
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $from_bits:path, $sqrt:path, $frexp:path, $ldexp:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;
            const BITS: u32 = <$bits>::BITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn to_bits_u64(self) -> u64 {
                u64::from(self.to_bits())
            }
            #[inline]
            fn from_bits_u64(bits: u64) -> Self {
                $from_bits(bits)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn frexp(self) -> (Self, i32) {
                $frexp(self)
            }
            #[inline]
            fn ldexp(self, e: i32) -> Self {
                $ldexp(self, e)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
#[expect(
    clippy::cast_possible_truncation,
    reason = "the narrowing to f32 is the purpose of this function"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

/// The `f32` of the low 32 bits of `bits`.
fn f32_from_bits(bits: u64) -> f32 {
    f32::from_bits(u32::try_from(bits & 0xFFFF_FFFF).unwrap_or(0))
}

impl_float!(
    f32,
    u32,
    f32_from_f64,
    f64::from,
    f32_from_bits,
    libm::sqrtf,
    libm::frexpf,
    libm::ldexpf
);
impl_float!(
    f64,
    u64,
    f64_from_f64,
    f64_from_f64,
    f64::from_bits,
    libm::sqrt,
    libm::frexp,
    libm::ldexp
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_bits_u64() == b.to_bits_u64()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(2.25_f32), 1.5));
        let (m, e) = Float::frexp(12.0_f64);
        assert!(same(m, 0.75) && e == 4);
        let (m, e) = Float::frexp(-0.375_f32);
        assert!(same(m, -0.75) && e == -1);
        let (m, e) = Float::frexp(0.0_f64);
        assert!(same(m, 0.0) && e == 0);
        assert!(same(Float::ldexp(0.75_f64, 4), 12.0));
        assert!(same(Float::ldexp(0.5_f32, 129), f32::INFINITY));
        assert!(same(Float::ldexp(0.5_f32, -148), f32::from_bits(1)));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn bits_and_signs() {
        assert_eq!(1.0_f32.to_bits_u64(), 0x3F80_0000);
        assert_eq!((-0.0_f64).to_bits_u64(), 0x8000_0000_0000_0000);
        assert!(same(<f32 as Float>::from_bits_u64(0x1_3F80_0000), 1.0));
        assert!(same(<f64 as Float>::from_bits_u64(1), 5e-324));
        assert!(Float::is_sign_negative(-0.0_f32));
        assert!(!Float::is_sign_negative(0.0_f64));
        assert!(Float::is_sign_negative(<f64 as Float>::from_bits_u64(
            0xFFF8_0000_0000_0000
        )));
        assert!(Float::is_nan(f32::NAN));
        assert!(!Float::is_nan(f64::INFINITY));
        assert_eq!(<f32 as Float>::BITS, 32);
        assert_eq!(<f64 as Float>::BITS, 64);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::ONE, 2.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
    }
}
