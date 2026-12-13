//! C runtime math functions imported through `api-ms-win-crt-math`.
//!
//! The target imports 69 `double`/`float` functions (`sinf`, `pow`, `fmodf`,
//! `nextafterf`, ...). They are implemented on top of Rust's float methods,
//! which follow the same IEEE-754 semantics, plus explicit bit-level helpers
//! where the standard library has no equivalent (`frexp`, `nextafterf`,
//! `modf`, the `_dclass` classification).
//!
//! provenance: reimplemented — evidence: the 69 `api-ms-win-crt-math-l1-1-0`
//! imports of the target and documented C99 / MSVC math contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

// `_dclass` return values (MSVC <float.h>).
const FPCLASS_SNAN: i32 = 0x0001;
const FPCLASS_QNAN: i32 = 0x0002;
const FPCLASS_NINF: i32 = 0x0004;
const FPCLASS_NN: i32 = 0x0008;
const FPCLASS_ND: i32 = 0x0010;
const FPCLASS_NZ: i32 = 0x0020;
const FPCLASS_PZ: i32 = 0x0040;
const FPCLASS_PD: i32 = 0x0080;
const FPCLASS_PN: i32 = 0x0100;
const FPCLASS_PINF: i32 = 0x0200;

macro_rules! unary {
    ($($name:ident($ty:ty) => $method:ident),* $(,)?) => {
        $(
            #[doc = concat!("`", stringify!($name), "`")]
            pub extern "win64" fn $name(value: $ty) -> $ty {
                value.$method()
            }
        )*
    };
}

unary! {
    acos(f64) => acos,
    acosf(f32) => acos,
    acosh(f64) => acosh,
    asin(f64) => asin,
    asinf(f32) => asin,
    asinh(f64) => asinh,
    atan(f64) => atan,
    atanf(f32) => atan,
    atanh(f64) => atanh,
    cbrt(f64) => cbrt,
    cbrtf(f32) => cbrt,
    ceil(f64) => ceil,
    ceilf(f32) => ceil,
    cos(f64) => cos,
    cosf(f32) => cos,
    cosh(f64) => cosh,
    exp(f64) => exp,
    exp2(f64) => exp2,
    exp2f(f32) => exp2,
    expf(f32) => exp,
    expm1(f64) => exp_m1,
    fabs(f64) => abs,
    floor(f64) => floor,
    floorf(f32) => floor,
    log(f64) => ln,
    log10(f64) => log10,
    log10f(f32) => log10,
    log1p(f64) => ln_1p,
    log2(f64) => log2,
    log2f(f32) => log2,
    logf(f32) => ln,
    round(f64) => round,
    roundf(f32) => round,
    sin(f64) => sin,
    sinf(f32) => sin,
    sinh(f64) => sinh,
    sqrt(f64) => sqrt,
    sqrtf(f32) => sqrt,
    tan(f64) => tan,
    tanf(f32) => tan,
    tanh(f64) => tanh,
    trunc(f64) => trunc,
    truncf(f32) => trunc,
}

macro_rules! binary {
    ($($name:ident($ty:ty) => $method:ident),* $(,)?) => {
        $(
            #[doc = concat!("`", stringify!($name), "`")]
            pub extern "win64" fn $name(left: $ty, right: $ty) -> $ty {
                left.$method(right)
            }
        )*
    };
}

binary! {
    atan2(f64) => atan2,
    atan2f(f32) => atan2,
    fmax(f64) => max,
    fmin(f64) => min,
    hypot(f64) => hypot,
    _hypotf(f32) => hypot,
    pow(f64) => powf,
    powf(f32) => powf,
}

/// `double nan(const char *tag)` — ignore the tag, return a quiet NaN.
pub extern "win64" fn nan(_tag: *const i8) -> f64 {
    f64::NAN
}

/// `double fmod(double, double)` — truncated remainder with the sign of `x`.
pub extern "win64" fn fmod(left: f64, right: f64) -> f64 {
    left % right
}

/// `float fmodf(float, float)`
pub extern "win64" fn fmodf(left: f32, right: f32) -> f32 {
    left % right
}

/// `int __setusermatherr(void *handler)` — accepted and ignored, returns 0.
pub extern "win64" fn setusermatherr(_handler: usize) -> i32 {
    0
}

/// `double frexp(double value, int *exponent)` — returns a significand in
/// `[0.5, 1)` and stores the binary exponent.
pub extern "win64" fn frexp(mut value: f64, exponent: *mut i32) -> f64 {
    if !exponent.is_null() {
        // SAFETY: the caller passes a writable int by contract.
        unsafe { *exponent = 0 };
    }
    if value == 0.0 || !value.is_finite() {
        return value;
    }
    let mut adjustment = 0i32;
    // Bring subnormals into the normal range (multiply by 2^54).
    if value.abs() < f64::MIN_POSITIVE {
        value *= f64::from_bits(0x4350_0000_0000_0000);
        adjustment -= 54;
    }
    let bits = value.to_bits();
    let sign = bits & 0x8000_0000_0000_0000;
    let raw_exponent = ((bits >> 52) & 0x7ff) as i32;
    let mantissa = f64::from_bits(sign | (1022u64 << 52) | (bits & 0x000F_FFFF_FFFF_FFFF));
    if !exponent.is_null() {
        // SAFETY: as above.
        unsafe { *exponent = adjustment + raw_exponent - 1022 };
    }
    mantissa
}

/// `double ldexp(double value, int exponent)` — `value * 2^exponent`.
pub extern "win64" fn ldexp(value: f64, exponent: i32) -> f64 {
    value * 2f64.powi(exponent)
}

/// `double modf(double value, double *integral)` — integral part via the out
/// pointer, fractional part as the return value.
pub extern "win64" fn modf(value: f64, integral: *mut f64) -> f64 {
    if value.is_infinite() {
        if !integral.is_null() {
            // SAFETY: writable double by contract.
            unsafe { *integral = value };
        }
        return 0.0f64.copysign(value);
    }
    let whole = value.trunc();
    if !integral.is_null() {
        // SAFETY: writable double by contract.
        unsafe { *integral = whole };
    }
    value - whole
}

/// `float modff(float value, float *integral)`
pub extern "win64" fn modff(value: f32, integral: *mut f32) -> f32 {
    if value.is_infinite() {
        if !integral.is_null() {
            // SAFETY: writable float by contract.
            unsafe { *integral = value };
        }
        return 0.0f32.copysign(value);
    }
    let whole = value.trunc();
    if !integral.is_null() {
        // SAFETY: writable float by contract.
        unsafe { *integral = whole };
    }
    value - whole
}

/// `float nextafterf(float from, float to)` — next representable value.
pub extern "win64" fn nextafterf(from: f32, to: f32) -> f32 {
    if from.is_nan() || to.is_nan() {
        return from + to;
    }
    if from == to {
        return to;
    }
    if from == 0.0 {
        return if to > 0.0 {
            f32::from_bits(1)
        } else {
            -f32::from_bits(1)
        };
    }
    let bits = from.to_bits();
    let bits = if (to > from) == (from > 0.0) {
        bits + 1
    } else {
        bits - 1
    };
    f32::from_bits(bits)
}

/// `long lrint(double)` — round to nearest, ties to even (default mode).
pub extern "win64" fn lrint(value: f64) -> i64 {
    value.round_ties_even() as i64
}

/// `long lround(double)` — round half away from zero.
pub extern "win64" fn lround(value: f64) -> i64 {
    value.round() as i64
}

/// `long lroundf(float)`
pub extern "win64" fn lroundf(value: f32) -> i64 {
    value.round() as i64
}

/// `long long llround(double)`
pub extern "win64" fn llround(value: f64) -> i64 {
    value.round() as i64
}

/// `float nearbyintf(float)` — round to nearest, ties to even, no exception.
pub extern "win64" fn nearbyintf(value: f32) -> f32 {
    value.round_ties_even()
}

/// `int _dclass(double value)` — MSVC floating-point classification.
pub extern "win64" fn dclass(value: f64) -> i32 {
    if value.is_nan() {
        return FPCLASS_QNAN;
    }
    if value.is_infinite() {
        return if value < 0.0 {
            FPCLASS_NINF
        } else {
            FPCLASS_PINF
        };
    }
    let negative = value.is_sign_negative();
    if value == 0.0 {
        return if negative { FPCLASS_NZ } else { FPCLASS_PZ };
    }
    if value.abs() < f64::MIN_POSITIVE {
        return if negative { FPCLASS_ND } else { FPCLASS_PD };
    }
    if negative {
        FPCLASS_NN
    } else {
        FPCLASS_PN
    }
}

/// `int _dsign(double value)` — `1` for negative, `0` for positive/zero.
pub extern "win64" fn dsign(value: f64) -> i32 {
    i32::from(value.is_sign_negative())
}

/// `int _fdsign(float value)`
pub extern "win64" fn fdsign(value: f32) -> i32 {
    i32::from(value.is_sign_negative())
}

/// `int _ldsign(long double value)` — modelled as `f64` here.
pub extern "win64" fn ldsign(value: f64) -> i32 {
    i32::from(value.is_sign_negative())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unary_and_binary_roundtrip() {
        assert!((sqrt(4.0) - 2.0).abs() < 1e-12);
        assert!((pow(2.0, 10.0) - 1024.0).abs() < 1e-9);
        assert!((atan2(1.0, 1.0) - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
        assert_eq!(fabs(-3.5), 3.5);
        assert_eq!(ceilf(1.2), 2.0);
        assert_eq!(trunc(-1.9), -1.0);
    }

    #[test]
    fn frexp_ldexp_are_inverse() {
        for value in [0.0, 1.0, 2.5, -1234.5, 1e-300] {
            let mut exponent = 0i32;
            let mantissa = frexp(value, &mut exponent);
            if value != 0.0 {
                assert!(mantissa.abs() >= 0.5 && mantissa.abs() < 1.0);
            }
            let rebuilt = ldexp(mantissa, exponent);
            assert!((rebuilt - value).abs() <= f64::EPSILON * value.abs().max(1.0));
        }
    }

    #[test]
    fn modf_splits_integral_and_fraction() {
        let mut integral = 0.0;
        let fraction = modf(3.75, &mut integral);
        assert_eq!(integral, 3.0);
        assert!((fraction - 0.75).abs() < 1e-12);
    }

    #[test]
    fn nextafterf_steps_one_ulp() {
        let start = 1.0f32;
        let up = nextafterf(start, 2.0);
        assert!(up > start);
        assert_eq!(nextafterf(up, 1.0), start);
        assert_eq!(nextafterf(0.0, 1.0), f32::from_bits(1));
        assert_eq!(nextafterf(0.0, -1.0), -f32::from_bits(1));
    }

    #[test]
    fn rounding_helpers() {
        assert_eq!(lround(2.5), 3);
        assert_eq!(lround(-2.5), -3);
        assert_eq!(llround(3.4), 3);
        assert_eq!(lrint(2.5), 2);
        assert_eq!(nearbyintf(2.5), 2.0);
    }

    #[test]
    fn dclass_identifies_categories() {
        assert_eq!(dclass(f64::NAN), FPCLASS_QNAN);
        assert_eq!(dclass(f64::INFINITY), FPCLASS_PINF);
        assert_eq!(dclass(f64::NEG_INFINITY), FPCLASS_NINF);
        assert_eq!(dclass(0.0), FPCLASS_PZ);
        assert_eq!(dclass(-0.0), FPCLASS_NZ);
        assert_eq!(dclass(1.0), FPCLASS_PN);
        assert_eq!(dclass(-1.0), FPCLASS_NN);
    }
}
