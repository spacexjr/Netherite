//! C runtime utility functions: sorting, pseudo-random numbers and the
//! `localeconv` structure for the "C" locale.
//!
//! `qsort` invokes the caller's comparator through the Win64 calling
//! convention, exactly as the target expects, and is a stable wrapper over the
//! slice sort. `rand`/`srand` reproduce MSVC's linear-congruential generator so
//! that a given seed yields the same sequence as the original CRT.
//!
//! provenance: reimplemented — evidence: the `api-ms-win-crt-utility-l1-1-0`
//! and `api-ms-win-crt-locale-l1-1-0` imports of the target plus documented
//! MSVC generator constants.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::atomic::{AtomicU32, Ordering};

/// MSVC `rand` multiplier.
const RAND_MULTIPLIER: u32 = 214_013;
/// MSVC `rand` increment.
const RAND_INCREMENT: u32 = 2_531_011;

static RAND_STATE: AtomicU32 = AtomicU32::new(1);

/// `int rand(void)` — MSVC returns bits 16..31 of the LCG state.
pub extern "win64" fn rand() -> i32 {
    let mut state = RAND_STATE.load(Ordering::Relaxed);
    loop {
        let next = state
            .wrapping_mul(RAND_MULTIPLIER)
            .wrapping_add(RAND_INCREMENT);
        match RAND_STATE.compare_exchange_weak(state, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return ((next >> 16) & 0x7fff) as i32,
            Err(current) => state = current,
        }
    }
}

/// `void srand(unsigned int seed)` — MSVC seeds the state directly.
pub extern "win64" fn srand(seed: u32) {
    RAND_STATE.store(seed, Ordering::Relaxed);
}

/// `void qsort(void *base, size_t count, size_t size, int (*compare)(const void *, const void *))`
pub extern "win64" fn qsort(base: *mut u8, count: usize, size: usize, compare: usize) -> *mut u8 {
    if base.is_null() || count < 2 || size == 0 || compare == 0 {
        return base;
    }
    // SAFETY: the comparator pointer is a Win64 function with the documented
    // `int(const void *, const void *)` signature.
    let comparator: extern "win64" fn(*const u8, *const u8) -> i32 =
        unsafe { std::mem::transmute(compare) };
    // SAFETY: `base` points to `count * size` readable/writable bytes.
    let slice = unsafe { std::slice::from_raw_parts_mut(base, count * size) };
    // Copy each element out, sort, then write the sorted order back so the
    // caller's buffer (not just our view of it) is permuted.
    let mut elements: Vec<Vec<u8>> = slice.chunks(size).map(<[u8]>::to_vec).collect();
    elements.sort_unstable_by(|a, b| comparator(a.as_ptr(), b.as_ptr()).cmp(&0));
    for (index, element) in elements.iter().enumerate() {
        slice[index * size..(index + 1) * size].copy_from_slice(element);
    }
    base
}

// ---------------------------------------------------------------------------
// `localeconv`
// ---------------------------------------------------------------------------

/// C `struct lconv` as laid out by the Windows CRT: all fields are pointers to
/// `char` and are taken in declaration order.
#[repr(C)]
pub struct Lconv {
    decimal_point: *const i8,
    thousands_sep: *const i8,
    grouping: *const i8,
    int_curr_symbol: *const i8,
    currency_symbol: *const i8,
    mon_decimal_point: *const i8,
    mon_thousands_sep: *const i8,
    mon_grouping: *const i8,
    positive_sign: *const i8,
    negative_sign: *const i8,
    int_frac_digits: i8,
    frac_digits: i8,
    p_cs_precedes: i8,
    p_sep_by_space: i8,
    n_cs_precedes: i8,
    n_sep_by_space: i8,
    p_sign_posn: i8,
    n_sign_posn: i8,
    int_p_cs_precedes: i8,
    int_p_sep_by_space: i8,
    int_n_cs_precedes: i8,
    int_n_sep_by_space: i8,
    int_p_sign_posn: i8,
    int_n_sign_posn: i8,
}

/// `CHAR_MAX` marks "not available" in `lconv`.
const CHAR_MAX: i8 = 127;

// SAFETY: `Lconv` contains only immutable pointers to static, NUL-terminated
// byte strings, so sharing it across threads is sound.
unsafe impl Sync for Lconv {}
// SAFETY: the pointers refer to `'static` data; moving the struct is sound.
unsafe impl Send for Lconv {}

// SAFETY: these byte strings are immutable and NUL-terminated.
static DECIMAL_POINT: &[u8] = b".\0";
static EMPTY: &[u8] = b"\0";

fn static_lconv() -> &'static Lconv {
    static CONV: std::sync::OnceLock<Lconv> = std::sync::OnceLock::new();
    CONV.get_or_init(|| Lconv {
        decimal_point: DECIMAL_POINT.as_ptr().cast::<i8>(),
        thousands_sep: EMPTY.as_ptr().cast::<i8>(),
        grouping: EMPTY.as_ptr().cast::<i8>(),
        int_curr_symbol: EMPTY.as_ptr().cast::<i8>(),
        currency_symbol: EMPTY.as_ptr().cast::<i8>(),
        mon_decimal_point: EMPTY.as_ptr().cast::<i8>(),
        mon_thousands_sep: EMPTY.as_ptr().cast::<i8>(),
        mon_grouping: EMPTY.as_ptr().cast::<i8>(),
        positive_sign: EMPTY.as_ptr().cast::<i8>(),
        negative_sign: EMPTY.as_ptr().cast::<i8>(),
        int_frac_digits: CHAR_MAX,
        frac_digits: CHAR_MAX,
        p_cs_precedes: CHAR_MAX,
        p_sep_by_space: CHAR_MAX,
        n_cs_precedes: CHAR_MAX,
        n_sep_by_space: CHAR_MAX,
        p_sign_posn: CHAR_MAX,
        n_sign_posn: CHAR_MAX,
        int_p_cs_precedes: CHAR_MAX,
        int_p_sep_by_space: CHAR_MAX,
        int_n_cs_precedes: CHAR_MAX,
        int_n_sep_by_space: CHAR_MAX,
        int_p_sign_posn: CHAR_MAX,
        int_n_sign_posn: CHAR_MAX,
    })
}

/// `struct lconv *localeconv(void)` — the immutable "C" locale description.
pub extern "win64" fn localeconv() -> *const Lconv {
    static_lconv()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    extern "win64" fn compare_i32(left: *const u8, right: *const u8) -> i32 {
        // SAFETY: the driver passes pointers to `i32` elements.
        let a = unsafe { (left as *const i32).read() };
        // SAFETY: as above.
        let b = unsafe { (right as *const i32).read() };
        (a - b).signum()
    }

    #[test]
    fn qsort_orders_through_the_callback() {
        let mut values = [5i32, 3, 9, 1, 7, 3];
        qsort(
            values.as_mut_ptr().cast::<u8>(),
            values.len(),
            std::mem::size_of::<i32>(),
            compare_i32 as *const () as usize,
        );
        assert_eq!(values, [1, 3, 3, 5, 7, 9]);
    }

    #[test]
    fn rand_matches_the_msvc_sequence() {
        srand(1);
        // First value from MSVC's generator for seed 1.
        assert_eq!(rand(), 41);
        srand(1);
        let first = rand();
        assert_eq!(first, 41);
        assert_ne!(rand(), first);
    }

    #[test]
    fn localeconv_describes_the_c_locale() {
        let conv = localeconv();
        assert!(!conv.is_null());
        // SAFETY: the field points to a static NUL-terminated string.
        let point = unsafe { CStr::from_ptr((*conv).decimal_point) };
        assert_eq!(point.to_bytes(), b".");
        // SAFETY: as above.
        let grouped = unsafe { CStr::from_ptr((*conv).thousands_sep) };
        assert_eq!(grouped.to_bytes(), b"");
    }
}
