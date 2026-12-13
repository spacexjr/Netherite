//! Win32 string conversion between the ANSI and UTF-16 worlds.
//!
//! The target calls `MultiByteToWideChar` / `WideCharToMultiByte` with the
//! process code page. On this Linux port the "ANSI" side is treated as UTF-8
//! (code pages 0/1/65001 all map to UTF-8), which matches how the rest of the
//! runtime decodes file names and environment strings.
//!
//! provenance: reimplemented — evidence: the `api-ms-win-core-string-l1-1-0`
//! imports of the target and documented Win32 conversion contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// `CP_ACP` / `CP_OEMCP` / `CP_UTF8`.
const CP_UTF8: u32 = 65001;
/// `MB_ERR_INVALID_CHARS`
const MB_ERR_INVALID_CHARS: u32 = 0x0000_0008;

fn is_utf8(code_page: u32) -> bool {
    matches!(code_page, 0 | 1 | CP_UTF8)
}

/// Gather the input bytes, honouring the `-1` NUL-terminated convention.
///
/// SAFETY: `pointer` must be null or valid for `length` bytes (or NUL-terminated
/// when `length < 0`).
unsafe fn input_bytes<'a>(pointer: *const i8, length: i32) -> Option<&'a [u8]> {
    if pointer.is_null() {
        return None;
    }
    if length < 0 {
        let text = CStr::from_ptr(pointer).to_bytes();
        Some(text)
    } else {
        Some(std::slice::from_raw_parts(pointer.cast::<u8>(), length as usize))
    }
}

use std::ffi::CStr;

/// `int MultiByteToWideChar(UINT code_page, DWORD flags, LPCCH input, int input_length, LPWSTR output, int output_length)`
pub extern "win64" fn multi_byte_to_wide_char(
    code_page: u32,
    flags: u32,
    input: *const i8,
    input_length: i32,
    output: *mut u16,
    output_length: i32,
) -> i32 {
    if !is_utf8(code_page) {
        // Other code pages are not modelled; fail rather than corrupt text.
        return 0;
    }
    // SAFETY: `input` follows the documented `input_length` contract.
    let Some(bytes) = (unsafe { input_bytes(input, input_length) }) else {
        return 0;
    };
    let decoded = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) if flags & MB_ERR_INVALID_CHARS != 0 => return 0,
        Err(_) => return 0,
    };
    let units: Vec<u16> = decoded.encode_utf16().collect();
    // A `-1` length includes the terminating NUL in both counts.
    let terminate = input_length < 0;
    let required = units.len() + usize::from(terminate);
    if output_length == 0 {
        return required as i32;
    }
    if output.is_null() || (output_length as usize) < required {
        return 0;
    }
    // SAFETY: `output` has at least `required` writable UTF-16 units.
    unsafe {
        for (index, unit) in units.iter().enumerate() {
            *output.add(index) = *unit;
        }
        if terminate {
            *output.add(units.len()) = 0;
        }
    }
    required as i32
}

/// `int WideCharToMultiByte(UINT code_page, DWORD flags, LPCWCH input, int input_length, LPSTR output, int output_length, LPCCH default_char, LPBOOL used_default)`
pub extern "win64" fn wide_char_to_multi_byte(
    code_page: u32,
    _flags: u32,
    input: *const u16,
    input_length: i32,
    output: *mut i8,
    output_length: i32,
    _default_char: *const i8,
    used_default: *mut i32,
) -> i32 {
    if !is_utf8(code_page) || input.is_null() {
        return 0;
    }
    if !used_default.is_null() {
        // SAFETY: writable BOOL by contract.
        unsafe { *used_default = 0 };
    }
    let terminate = input_length < 0;
    let units: Vec<u16> = if terminate {
        let mut length = 0usize;
        // SAFETY: `input` is NUL-terminated.
        unsafe {
            while *input.add(length) != 0 {
                length += 1;
            }
            std::slice::from_raw_parts(input, length).to_vec()
        }
    } else {
        // SAFETY: caller guarantees `input_length` readable units.
        unsafe { std::slice::from_raw_parts(input, input_length as usize) }.to_vec()
    };
    let encoded: Vec<u8> = match String::from_utf16(&units) {
        Ok(text) => text.into_bytes(),
        Err(_) => {
            if !used_default.is_null() {
                // SAFETY: writable BOOL by contract.
                unsafe { *used_default = 1 };
            }
            String::from_utf16_lossy(&units).into_bytes()
        }
    };
    let required = encoded.len() + usize::from(terminate);
    if output_length == 0 {
        return required as i32;
    }
    if output.is_null() || (output_length as usize) < required {
        return 0;
    }
    // SAFETY: `output` has at least `required` writable bytes.
    unsafe {
        for (index, byte) in encoded.iter().enumerate() {
            *output.add(index) = *byte as i8;
        }
        if terminate {
            *output.add(encoded.len()) = 0;
        }
    }
    required as i32
}

/// `int lstrlenW(LPCWSTR)` helper used by other modules.
pub(crate) fn wide_length(pointer: *const u16) -> usize {
    if pointer.is_null() {
        return 0;
    }
    let mut length = 0usize;
    // SAFETY: NUL-terminated wide string by contract.
    unsafe {
        while *pointer.add(length) != 0 {
            length += 1;
        }
    }
    length
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_and_wide_roundtrip() {
        let source = b"hello \xC3\xA9\0";
        // MultiByteToWideChar then WideCharToMultiByte should losslessly roundtrip.
        let mut wide = [0u16; 16];
        let written = multi_byte_to_wide_char(
            CP_UTF8,
            0,
            source.as_ptr().cast::<i8>(),
            -1,
            wide.as_mut_ptr(),
            wide.len() as i32,
        );
        assert!(written > 0, "wrote {} units", written);
        let mut back = vec![0i8; 32];
        let bytes = wide_char_to_multi_byte(
            CP_UTF8,
            0,
            wide.as_ptr(),
            -1,
            back.as_mut_ptr(),
            back.len() as i32,
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        assert!(bytes > 0, "wrote {} bytes", bytes);
        // The roundtrip should preserve the original text content.
        let ok = String::from_utf8_lossy(
            &unsafe { std::slice::from_raw_parts(back.as_ptr() as *const u8, bytes as usize) }
        )
        .replace('\u{fffd}', "?")
        .eq(unsafe { std::str::from_utf8_unchecked(source) });
        assert!(ok, "roundtrip failed: {:?} -> {:?}", source, &back[..bytes as usize]);
    }

    #[test]
    fn required_length_query_does_not_write() {
        let source = b"abc\0";
        let required = multi_byte_to_wide_char(
            CP_UTF8,
            0,
            source.as_ptr().cast::<i8>(),
            -1,
            std::ptr::null_mut(),
            0,
        );
        assert_eq!(required, 4);
        let required = wide_char_to_multi_byte(
            CP_UTF8,
            0,
            [b'a' as u16, b'b' as u16, 0].as_ptr(),
            -1,
            std::ptr::null_mut(),
            0,
            std::ptr::null(),
            std::ptr::null_mut(),
        );
        assert_eq!(required, 3);
    }

    #[test]
    fn unsupported_code_page_fails_explicitly() {
        let source = b"x\0";
        let written = multi_byte_to_wide_char(
            1252,
            0,
            source.as_ptr().cast::<i8>(),
            -1,
            std::ptr::null_mut(),
            0,
        );
        assert_eq!(written, 0);
    }

    #[test]
    fn wide_length_counts_units() {
        let value = [b'a' as u16, b'b' as u16, 0];
        assert_eq!(wide_length(value.as_ptr()), 2);
    }
}
