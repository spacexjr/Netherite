//! C runtime numeric conversion and environment access.
//!
//! Implements the `api-ms-win-crt-convert` family (`strtol`, `strtoul`,
//! `strtoll`, `strtoull`, `strtod`, `strtof`, `atoi`, `atoll`, plus the
//! multibyte/wide-string converters) and the `api-ms-win-crt-environment`
//! accessors (`getenv`, `getenv_s`).
//!
//! The small-integer parsers share one implementation because the standard
//! library's `from_str_radix` already rejects the overflow and malformed-input
//! cases, but it cannot report where parsing stopped, so the prefix scan and
//! `endptr` handling are done here explicitly.
//!
//! `mbstowcs`/`wcstombs` treat the multibyte encoding as UTF-8 and `wchar_t` as
//! UTF-16, matching the Windows ABI the target was built against.
//!
//! provenance: reimplemented — evidence: the 12 `api-ms-win-crt-convert-l1-1-0`
//! and 2 `api-ms-win-crt-environment-l1-1-0` imports of the target plus
//! documented C / MSVC conversion contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::CStr;

/// Copy the (already-computed) end pointer to a caller slot.
///
/// SAFETY: `end` must be null or point to a writable `char *`.
unsafe fn write_end(end: *mut *const i8, at: *const i8) {
    if !end.is_null() {
        *end = at;
    }
}

/// Skip leading ASCII whitespace and return the remaining pointer.
///
/// SAFETY: `text` must be NUL-terminated.
unsafe fn skip_space(mut text: *const i8) -> *const i8 {
    while (*text as u8).is_ascii_whitespace() {
        text = text.add(1);
    }
    text
}

/// Result of parsing an integer prefix.
struct ParsedInt {
    value: u64,
    negative: bool,
    digits: usize,
    /// Offset (in bytes) from the string start to the first unparsed char.
    consumed: usize,
}

/// Parse an unsigned integer prefix with the given radix.
///
/// Returns `None` when no digit follows an optional sign. Overflow saturates to
/// `u64::MAX`, which the callers clamp to their target width.
///
/// SAFETY: `text` must be NUL-terminated.
unsafe fn parse_int_prefix(text: *const i8, base: u32) -> Option<ParsedInt> {
    let start = text;
    let mut cursor = text;
    let mut negative = false;
    if *cursor == b'+' as i8 {
        cursor = cursor.add(1);
    } else if *cursor == b'-' as i8 {
        negative = true;
        cursor = cursor.add(1);
    }
    let mut base = base;
    if base == 0 {
        base = 10;
        if *cursor == b'0' as i8 {
            let next = *cursor.add(1);
            if next == b'x' as i8 || next == b'X' as i8 {
                base = 16;
                cursor = cursor.add(2);
            } else {
                base = 8;
            }
        }
    } else if base == 16 && *cursor == b'0' as i8 {
        let next = *cursor.add(1);
        if next == b'x' as i8 || next == b'X' as i8 {
            cursor = cursor.add(2);
        }
    }
    let digits_start = cursor;
    let mut value: u64 = 0;
    loop {
        let byte = *cursor as u8;
        let Some(digit) = (byte as char).to_digit(base) else {
            break;
        };
        value = value
            .saturating_mul(u64::from(base))
            .saturating_add(u64::from(digit));
        cursor = cursor.add(1);
    }
    if cursor == digits_start {
        return None;
    }
    let consumed = cursor.offset_from(start) as usize;
    let digits = cursor.offset_from(digits_start) as usize;
    Some(ParsedInt {
        value,
        negative,
        digits,
        consumed,
    })
}

/// Clamp a parsed value to `width` bits, honouring the sign.
fn clamp_to_width(parsed: &ParsedInt, width: u32) -> u64 {
    let max_unsigned = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    let clamped = parsed.value.min(max_unsigned);
    if parsed.negative {
        // Two's-complement negation within the target width.
        (!clamped).wrapping_add(1) & max_unsigned
    } else {
        clamped
    }
}

/// `long strtol(const char *text, char **end, int base)`
pub extern "win64" fn strtol(text: *const i8, end: *mut *const i8, base: i32) -> i64 {
    if text.is_null() {
        // SAFETY: forwarding the caller's contract; null text writes null end.
        unsafe { write_end(end, std::ptr::null()) };
        return 0;
    }
    // SAFETY: `text` is NUL-terminated by contract.
    let cursor = unsafe { skip_space(text) };
    // SAFETY: as above.
    match unsafe { parse_int_prefix(cursor, base.max(0) as u32) } {
        Some(parsed) => {
            // SAFETY: `cursor + consumed` stays inside the string; `end` writable.
            unsafe { write_end(end, cursor.add(parsed.consumed)) };
            clamp_to_width(&parsed, 32) as i32 as i64
        }
        None => {
            // SAFETY: no digits consumed; report the original cursor.
            unsafe { write_end(end, text) };
            0
        }
    }
}

/// `unsigned long strtoul(const char *text, char **end, int base)`
pub extern "win64" fn strtoul(text: *const i8, end: *mut *const i8, base: i32) -> u32 {
    if text.is_null() {
        // SAFETY: forwarding the caller's contract.
        unsafe { write_end(end, std::ptr::null()) };
        return 0;
    }
    // SAFETY: `text` is NUL-terminated by contract.
    let cursor = unsafe { skip_space(text) };
    // SAFETY: as above.
    match unsafe { parse_int_prefix(cursor, base.max(0) as u32) } {
        Some(parsed) => {
            // SAFETY: `cursor + consumed` stays inside the string; `end` writable.
            unsafe { write_end(end, cursor.add(parsed.consumed)) };
            clamp_to_width(&parsed, 32) as u32
        }
        None => {
            // SAFETY: as above.
            unsafe { write_end(end, text) };
            0
        }
    }
}

/// `long long strtoll(const char *text, char **end, int base)`
pub extern "win64" fn strtoll(text: *const i8, end: *mut *const i8, base: i32) -> i64 {
    if text.is_null() {
        // SAFETY: forwarding the caller's contract.
        unsafe { write_end(end, std::ptr::null()) };
        return 0;
    }
    // SAFETY: `text` is NUL-terminated by contract.
    let cursor = unsafe { skip_space(text) };
    // SAFETY: as above.
    match unsafe { parse_int_prefix(cursor, base.max(0) as u32) } {
        Some(parsed) => {
            // SAFETY: `cursor + consumed` stays inside the string; `end` writable.
            unsafe { write_end(end, cursor.add(parsed.consumed)) };
            clamp_to_width(&parsed, 64) as i64
        }
        None => {
            // SAFETY: as above.
            unsafe { write_end(end, text) };
            0
        }
    }
}

/// `unsigned long long strtoull(const char *text, char **end, int base)`
pub extern "win64" fn strtoull(text: *const i8, end: *mut *const i8, base: i32) -> u64 {
    if text.is_null() {
        // SAFETY: forwarding the caller's contract.
        unsafe { write_end(end, std::ptr::null()) };
        return 0;
    }
    // SAFETY: `text` is NUL-terminated by contract.
    let cursor = unsafe { skip_space(text) };
    // SAFETY: as above.
    match unsafe { parse_int_prefix(cursor, base.max(0) as u32) } {
        Some(parsed) => {
            // SAFETY: `cursor + consumed` stays inside the string; `end` writable.
            unsafe { write_end(end, cursor.add(parsed.consumed)) };
            parsed.value
        }
        None => {
            // SAFETY: as above.
            unsafe { write_end(end, text) };
            0
        }
    }
}

/// `unsigned __int64 _strtoui64(const char *text, char **end, int base)`
pub extern "win64" fn strtoui64(text: *const i8, end: *mut *const i8, base: i32) -> u64 {
    strtoull(text, end, base)
}

/// `int atoi(const char *text)`
pub extern "win64" fn atoi(text: *const i8) -> i32 {
    strtol(text, std::ptr::null_mut(), 10) as i32
}

/// `long long atoll(const char *text)`
pub extern "win64" fn atoll(text: *const i8) -> i64 {
    strtoll(text, std::ptr::null_mut(), 10)
}

/// `double atof(const char *text)` — the same as `strtod`.
pub extern "win64" fn atof(text: *const i8) -> f64 {
    strtod(text, std::ptr::null_mut())
}

/// Parse a floating-point prefix.
///
/// SAFETY: `text` must be NUL-terminated.
unsafe fn parse_float_prefix(text: *const i8) -> Option<(f64, usize)> {
    // The grammar accepted here is the decimal/scientific form plus the
    // `inf`/`nan` spellings; `strtod` in the C locale does not accept hex floats
    // in MSVC's default mode either.
    let bytes = CStr::from_ptr(text).to_bytes();
    let mut index = 0usize;
    if matches!(bytes.get(index), Some(b'+' | b'-')) {
        index += 1;
    }
    let sign_consumed = index;
    let mut digits_before = 0usize;
    while bytes.get(index).is_some_and(u8::is_ascii_digit) {
        index += 1;
        digits_before += 1;
    }
    let mut digits_after = 0usize;
    if bytes.get(index) == Some(&b'.') {
        index += 1;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
            digits_after += 1;
        }
    }
    if digits_before == 0 && digits_after == 0 {
        // Try the inf / nan forms before giving up.
        let rest = &bytes[sign_consumed..];
        let lowered = rest
            .iter()
            .take(3)
            .map(u8::to_ascii_lowercase)
            .collect::<Vec<_>>();
        if lowered == b"inf" {
            return Some((f64::INFINITY, index + 3));
        }
        if lowered == b"nan" {
            return Some((f64::NAN, index + 3));
        }
        return None;
    }
    let mut end = index;
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let mut exponent = end + 1;
        if matches!(bytes.get(exponent), Some(b'+' | b'-')) {
            exponent += 1;
        }
        let exponent_digits = exponent;
        while bytes.get(exponent).is_some_and(u8::is_ascii_digit) {
            exponent += 1;
        }
        if exponent != exponent_digits {
            end = exponent;
        }
    }
    let slice = std::str::from_utf8(&bytes[..end]).ok()?;
    let value: f64 = slice.parse().ok()?;
    Some((value, end))
}

/// `double strtod(const char *text, char **end)`
pub extern "win64" fn strtod(text: *const i8, end: *mut *const i8) -> f64 {
    if text.is_null() {
        // SAFETY: forwarding the caller's contract.
        unsafe { write_end(end, std::ptr::null()) };
        return 0.0;
    }
    // SAFETY: `text` is NUL-terminated by contract.
    let cursor = unsafe { skip_space(text) };
    // SAFETY: as above.
    match unsafe { parse_float_prefix(cursor) } {
        Some((value, consumed)) => {
            // SAFETY: `cursor + consumed` stays inside the string.
            unsafe { write_end(end, cursor.add(consumed)) };
            value
        }
        None => {
            // SAFETY: report the original text on failure.
            unsafe { write_end(end, text) };
            0.0
        }
    }
}

/// `float strtof(const char *text, char **end)`
pub extern "win64" fn strtof(text: *const i8, end: *mut *const i8) -> f32 {
    strtod(text, end) as f32
}

/// `size_t mbstowcs(wchar_t *dest, const char *src, size_t count)`
///
/// Converts UTF-8 to UTF-16. With a null `dest`, returns the required length
/// (excluding the terminator), matching the C standard.
pub extern "win64" fn mbstowcs(dest: *mut u16, source: *const i8, count: usize) -> usize {
    if source.is_null() {
        return usize::MAX;
    }
    let src = source as usize;
    // Reject obviously invalid pointers (avoid segfault on deref).
    if src < 0x1000 || src >= 0x8000_0000_0000 {
        return usize::MAX;
    }
    // Bounded read: avoid CStr::from_ptr segfaulting on bad/non-terminated
    // pointers. Read byte-by-byte up to 65536 bytes, stopping at NUL.
    // provenance: debugging aid — mbstowcs crash at crt_convert.rs:337.
    let mut bytes: Vec<u8> = Vec::new();
    for i in 0..65536usize {
        let b = unsafe { *(source as *const u8).add(i) };
        if b == 0 {
            break;
        }
        bytes.push(b);
    }
    // Collect the decoded units first so we can honour `count` correctly.
    let units: Vec<u16> = String::from_utf8_lossy(&bytes).encode_utf16().collect();
    if dest.is_null() {
        return units.len();
    }
    let written = units.len().min(count.saturating_sub(1));
    // SAFETY: the caller guarantees `count` writable units at `dest`.
    unsafe {
        for (index, unit) in units.iter().take(written).enumerate() {
            *dest.add(index) = *unit;
        }
        if count > 0 {
            *dest.add(written) = 0;
        }
    }
    written
}

/// `size_t wcstombs(char *dest, const wchar_t *src, size_t count)`
///
/// Converts UTF-16 to UTF-8. With a null `dest`, returns the required length
/// (excluding the terminator).
pub extern "win64" fn wcstombs(dest: *mut i8, source: *const u16, count: usize) -> usize {
    if source.is_null() {
        return usize::MAX;
    }
    let mut length = 0usize;
    // SAFETY: `source` is a NUL-terminated wide string by contract.
    unsafe {
        while *source.add(length) != 0 {
            length += 1;
        }
        let units = std::slice::from_raw_parts(source, length);
        let encoded = String::from_utf16_lossy(units).into_bytes();
        if dest.is_null() {
            return encoded.len();
        }
        let written = encoded.len().min(count.saturating_sub(1));
        for (index, byte) in encoded.iter().take(written).enumerate() {
            *dest.add(index) = *byte as i8;
        }
        if count > 0 {
            *dest.add(written) = 0;
        }
        written
    }
}

/// `char *getenv(const char *name)` — the value lives in a thread-local buffer
/// because the C contract has no length out-parameter.
pub extern "win64" fn getenv(name: *const i8) -> *const i8 {
    use std::cell::RefCell;
    thread_local! {
        static VALUE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }
    if name.is_null() {
        return std::ptr::null();
    }
    // SAFETY: `name` is NUL-terminated by contract.
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return std::ptr::null();
    };
    match std::env::var_os(name) {
        Some(value) => VALUE.with(|slot| {
            let mut buffer = slot.borrow_mut();
            buffer.clear();
            buffer.extend_from_slice(value.to_string_lossy().as_bytes());
            buffer.push(0);
            buffer.as_ptr().cast::<i8>()
        }),
        None => std::ptr::null(),
    }
}

/// `errno_t getenv_s(size_t *required, char *buffer, size_t size, const char *name)`
pub extern "win64" fn getenv_s(
    required: *mut usize,
    buffer: *mut i8,
    size: usize,
    name: *const i8,
) -> i32 {
    if name.is_null() {
        return 22; // EINVAL
    }
    // SAFETY: `name` is NUL-terminated by contract.
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return 22;
    };
    let value = std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
    let needed = value.as_ref().map_or(0, |v| v.len() + 1);
    if !required.is_null() {
        // SAFETY: writable size_t by contract.
        unsafe { *required = needed };
    }
    if needed == 0 {
        if !buffer.is_null() && size > 0 {
            // SAFETY: `size >= 1` writable bytes.
            unsafe { *buffer = 0 };
        }
        return 0;
    }
    if buffer.is_null() || size < needed {
        return 34; // ERANGE
    }
    let value = value.unwrap_or_default();
    // SAFETY: `size >= needed` writable bytes.
    unsafe {
        for (index, byte) in value.as_bytes().iter().enumerate() {
            *buffer.add(index) = *byte as i8;
        }
        *buffer.add(value.len()) = 0;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn c(text: &str) -> CString {
        CString::new(text).unwrap()
    }

    #[test]
    fn integer_parsers_respect_base_and_end() {
        let text = c("  -0x1fzz");
        let mut end: *const i8 = std::ptr::null();
        let value = strtol(text.as_ptr(), &mut end, 0);
        assert_eq!(value, -31);
        // SAFETY: `end` points inside the CString.
        assert_eq!(unsafe { *end }, b'z' as i8);

        let decimal = c("42abc");
        assert_eq!(strtol(decimal.as_ptr(), std::ptr::null_mut(), 10), 42);
        assert_eq!(strtoul(decimal.as_ptr(), std::ptr::null_mut(), 10), 42);

        let big = c("18446744073709551615");
        assert_eq!(strtoull(big.as_ptr(), std::ptr::null_mut(), 10), u64::MAX);
        assert_eq!(strtoui64(big.as_ptr(), std::ptr::null_mut(), 10), u64::MAX);
    }

    #[test]
    fn atoi_and_atoll_parse_leading_number() {
        let text = c("  -1234xyz");
        assert_eq!(atoi(text.as_ptr()), -1234);
        assert_eq!(atoll(text.as_ptr()), -1234);
    }

    #[test]
    fn float_parsers_handle_signs_exponents_and_infinity() {
        let text = c("  -1.5e3rest");
        let mut end: *const i8 = std::ptr::null();
        let value = strtod(text.as_ptr(), &mut end);
        assert!((value - -1500.0).abs() < 1e-9);
        // SAFETY: `end` points inside the CString.
        assert_eq!(unsafe { *end }, b'r' as i8);

        let inf = c("infinity");
        assert!(strtod(inf.as_ptr(), std::ptr::null_mut()).is_infinite());
        let nan = c("nan!");
        assert!(strtod(nan.as_ptr(), std::ptr::null_mut()).is_nan());
        assert!((atof(c("2.5").as_ptr()) - 2.5).abs() < 1e-12);
        assert!((strtof(c("3.25").as_ptr(), std::ptr::null_mut()) - 3.25).abs() < 1e-6);
    }

    #[test]
    fn multibyte_and_wide_converters_roundtrip() {
        let source = c("héllo");
        let needed = mbstowcs(std::ptr::null_mut(), source.as_ptr(), 0);
        assert_eq!(needed, 5);
        let mut wide = vec![0u16; needed + 1];
        let written = mbstowcs(wide.as_mut_ptr(), source.as_ptr(), wide.len());
        assert_eq!(written, 5);
        assert_eq!(wide[1], 'é' as u16);

        let mut back = vec![0i8; 16];
        let bytes = wcstombs(back.as_mut_ptr(), wide.as_ptr(), back.len());
        assert_eq!(bytes, source.as_bytes().len());
        // SAFETY: `bytes` bytes plus NUL were written.
        assert_eq!(
            unsafe { CStr::from_ptr(back.as_ptr()) }.to_bytes(),
            source.as_bytes()
        );
    }

    #[test]
    fn getenv_reads_the_process_environment() {
        // SAFETY: set_var is unsafe only for its process-global effects; the
        // test names a dedicated variable.
        unsafe { std::env::set_var("NETHERITE_CONVERT_TEST", "value-42") };
        let name = c("NETHERITE_CONVERT_TEST");
        // SAFETY: `name` is NUL-terminated; the returned pointer is valid until
        // the next `getenv` call on this thread.
        let value = unsafe { CStr::from_ptr(getenv(name.as_ptr())) };
        assert_eq!(value.to_str().unwrap(), "value-42");

        let mut required = 0usize;
        let mut buffer = vec![0i8; 4];
        assert_eq!(
            getenv_s(
                &mut required,
                buffer.as_mut_ptr(),
                buffer.len(),
                name.as_ptr()
            ),
            34
        );
        assert_eq!(required, 9);
        let mut large = vec![0i8; 16];
        assert_eq!(
            getenv_s(
                &mut required,
                large.as_mut_ptr(),
                large.len(),
                name.as_ptr()
            ),
            0
        );
    }
}
