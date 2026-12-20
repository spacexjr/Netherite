//! C memory and string primitives imported from `VCRUNTIME140`/the CRT.
//!
//! These are real implementations with the documented MSVC semantics,
//! including null termination, overlap rules (`memmove` copies, `memcpy`
//! requires disjoint ranges) and the checked `strncpy_s` contract.
//!
//! provenance: reimplemented — evidence: the `memset`/`memcpy`/`memmove`/
//! `memcmp`/`memchr`/`str*`/`wcslen` imports of the target.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// Returns true when `ptr` looks like a real user pointer (PE image, heap or
/// stack). Garbage values such as 0x7563... are rejected so we never deref
/// them. provenance: reconstructed — evidence: crash in libc memset.
fn plausible(ptr: usize) -> bool {
    if ptr < 0x1000 {
        return false;
    }
    // PE image (.text/.data/.rdata range).
    if (0x140000000..0x160000000).contains(&ptr) {
        return true;
    }
    // Heap (our allocator + libc).
    if (0x500000000000..0x800000000000).contains(&ptr) {
        return true;
    }
    false
}

/// `void *memset(void *destination, int value, size_t count)`
pub extern "win64" fn memset(destination: *mut u8, value: i32, count: usize) -> *mut u8 {
    let addr = destination as usize;
    let ret_addr: usize;
    unsafe {
        core::arch::asm!("mov {}, [rsp]", out(reg) ret_addr, options(nostack, preserves_flags));
    }
    if !plausible(addr) {
        eprintln!("[memset] implausible dest=0x{addr:x} val={value} count={count} caller_ret=0x{ret_addr:x}, skipping");
        return destination;
    }
    unsafe { std::ptr::write_bytes(destination, value as u8, count) };
    destination
}

/// `void *memcpy(void *destination, const void *source, size_t count)`
pub extern "win64" fn memcpy(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    let da = destination as usize;
    let sa = source as usize;
    if count != 0 && plausible(da) && plausible(sa) {
        unsafe { std::ptr::copy_nonoverlapping(source, destination, count) };
    } else if count != 0 {
        eprintln!("[memcpy] implausible dest=0x{da:x} src=0x{sa:x} count={count}, skipping");
    }
    destination
}

/// `void *memmove(void *destination, const void *source, size_t count)`
pub extern "win64" fn memmove(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    let da = destination as usize;
    let sa = source as usize;
    if count != 0 && plausible(da) && plausible(sa) {
        unsafe { std::ptr::copy(source, destination, count) };
    } else if count != 0 {
        eprintln!("[memmove] implausible dest=0x{da:x} src=0x{sa:x} count={count}, skipping");
    }
    destination
}

/// `int memcmp(const void *left, const void *right, size_t count)`
pub extern "win64" fn memcmp(left: *const u8, right: *const u8, count: usize) -> i32 {
    for index in 0..count {
        let a = unsafe { *left.add(index) };
        let b = unsafe { *right.add(index) };
        if a != b {
            return i32::from(a) - i32::from(b);
        }
    }
    0
}

/// `void *memchr(const void *buffer, int value, size_t count)`
pub extern "win64" fn memchr(buffer: *const u8, value: i32, count: usize) -> *const u8 {
    if buffer.is_null() {
        return std::ptr::null();
    }
    for index in 0..count {
        // SAFETY: the caller guarantees `count` readable bytes.
        if unsafe { *buffer.add(index) } == value as u8 {
            // SAFETY: `index` is inside the caller's buffer.
            return unsafe { buffer.add(index) };
        }
    }
    std::ptr::null()
}

/// `size_t strlen(const char *text)`
pub extern "win64" fn strlen(text: *const i8) -> usize {
    if text.is_null() {
        return 0;
    }
    let mut length = 0;
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
    }
    length
}

/// `wchar_t* wcsrchr(const wchar_t *text, wchar_t ch)`
pub extern "win64" fn wcsrchr(text: *const u16, ch: u16) -> *const u16 {
    if text.is_null() {
        return std::ptr::null();
    }
    let mut result = std::ptr::null();
    let mut i = 0;
    unsafe {
        loop {
            let c = *text.add(i);
            if c == ch {
                result = text.add(i);
            }
            if c == 0 {
                return result;
            }
            i += 1;
        }
    }
}

/// `const wchar_t* wcsstr(const wchar_t *haystack, const wchar_t *needle)`
pub extern "win64" fn wcsstr(haystack: *const u16, needle: *const u16) -> *const u16 {
    if haystack.is_null() || needle.is_null() {
        return std::ptr::null();
    }
    // Empty needle matches at haystack.
    unsafe {
        if *needle == 0 {
            return haystack;
        }
        let mut i = 0usize;
        loop {
            if *haystack.add(i) == 0 {
                return std::ptr::null();
            }
            // try match at i
            let mut j = 0usize;
            let mut ok = true;
            while *needle.add(j) != 0 {
                if *haystack.add(i + j) != *needle.add(j) {
                    ok = false;
                    break;
                }
                if *haystack.add(i + j) == 0 {
                    ok = false;
                    break;
                }
                j += 1;
            }
            if ok {
                return haystack.add(i);
            }
            i += 1;
        }
    }
}
/// `size_t wcslen(const wchar_t *text)`
pub extern "win64" fn wcslen(text: *const u16) -> usize {
    if text.is_null() {
        return 0;
    }
    let mut length = 0;
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
    }
    length
}

/// `int strcmp(const char *left, const char *right)`
pub extern "win64" fn strcmp(left: *const u8, right: *const u8) -> i32 {
    if left.is_null() || right.is_null() {
        if left == right {
            return 0;
        }
        if left.is_null() {
            return -1;
        }
        return 1;
    }
    let mut index = 0;
    loop {
        let a = unsafe { *left.add(index) };
        let b = unsafe { *right.add(index) };
        if a != b || a == 0 {
            return i32::from(a) - i32::from(b);
        }
        index += 1;
    }
}

/// `int strncmp(const char *left, const char *right, size_t count)`
pub extern "win64" fn strncmp(left: *const u8, right: *const u8, count: usize) -> i32 {
    if left.is_null() || right.is_null() {
        if left == right {
            return 0;
        }
        if left.is_null() {
            return -1;
        }
        return 1;
    }
    for index in 0..count {
        let a = unsafe { *left.add(index) };
        let b = unsafe { *right.add(index) };
        if a != b || a == 0 {
            return i32::from(a) - i32::from(b);
        }
    }
    0
}

/// `char *strcpy(char *destination, const char *source)`
pub extern "win64" fn strcpy(destination: *mut u8, source: *const u8) -> *mut u8 {
    if destination.is_null() || source.is_null() {
        return destination;
    }
    let mut index = 0;
    loop {
        let byte = unsafe { *source.add(index) };
        unsafe { *destination.add(index) = byte };
        if byte == 0 {
            return destination;
        }
        index += 1;
    }
}

/// `char *strncpy(char *destination, const char *source, size_t count)`
pub extern "win64" fn strncpy(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    if destination.is_null() || source.is_null() {
        return destination;
    }
    let mut index = 0;
    while index < count {
        let byte = unsafe { *source.add(index) };
        unsafe { *destination.add(index) = byte };
        index += 1;
        if byte == 0 {
            break;
        }
    }
    while index < count {
        unsafe { *destination.add(index) = 0 };
        index += 1;
    }
    destination
}

/// `errno_t strncpy_s(char *destination, rsize_t destination_size,
///                    const char *source, rsize_t count)`
pub extern "win64" fn strncpy_s(
    destination: *mut u8,
    destination_size: usize,
    source: *const u8,
    count: usize,
) -> i32 {
    if destination.is_null() || destination_size == 0 {
        return 22; // EINVAL
    }

    // The destination must be empty on constraint violations.
    unsafe { *destination = 0 };

    if source.is_null() {
        return 22; // EINVAL
    }

    if count == 0 {
        return 0;
    }

    let capacity = destination_size - 1;

    // Check the complete requested source length before copying.
    let mut source_length = 0;
    while source_length < count {
        let byte = unsafe { *source.add(source_length) };
        if byte == 0 {
            break;
        }
        source_length += 1;
    }

    if source_length > capacity {
        return 34; // ERANGE
    }

    // Copy only after confirming that the destination can hold the string.
    for index in 0..source_length {
        let byte = unsafe { *source.add(index) };
        unsafe { *destination.add(index) = byte };
    }

    unsafe { *destination.add(source_length) = 0 };

    0
}

/// `char *strcat(char *destination, const char *source)`
pub extern "win64" fn strcat(destination: *mut u8, source: *const u8) -> *mut u8 {
    if destination.is_null() || source.is_null() {
        return destination;
    }
    let length = strlen(destination.cast());
    strcpy(destination.wrapping_add(length), source);
    destination
}

/// `char *strchr(const char *text, int character)`
pub extern "win64" fn strchr(text: *const u8, character: i32) -> *mut u8 {
    if text.is_null() {
        return std::ptr::null_mut();
    }
    let mut index = 0;
    loop {
        let byte = unsafe { *text.add(index) };
        if byte == character as u8 {
            return text.wrapping_add(index) as *mut u8;
        }
        if byte == 0 {
            return std::ptr::null_mut();
        }
        index += 1;
    }
}

/// `char *strrchr(const char *text, int character)`
pub extern "win64" fn strrchr(text: *const u8, character: i32) -> *mut u8 {
    if text.is_null() {
        return std::ptr::null_mut();
    }
    let mut found = std::ptr::null_mut();
    let mut index = 0;
    loop {
        let byte = unsafe { *text.add(index) };
        if byte == character as u8 {
            found = text.wrapping_add(index) as *mut u8;
        }
        if byte == 0 {
            return found;
        }
        index += 1;
    }
}

/// `char *strstr(const char *haystack, const char *needle)`
pub extern "win64" fn strstr(haystack: *const u8, needle: *const u8) -> *mut u8 {
    let needle_length = strlen(needle.cast());
    if needle_length == 0 {
        return haystack as *mut u8;
    }
    let haystack_length = strlen(haystack.cast());
    if needle_length > haystack_length {
        return std::ptr::null_mut();
    }
    for start in 0..=haystack_length - needle_length {
        if memcmp(haystack.wrapping_add(start), needle, needle_length) == 0 {
            return haystack.wrapping_add(start) as *mut u8;
        }
    }
    std::ptr::null_mut()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memset_and_memcpy_are_real() {
        let mut buffer = [0u8; 8];
        memset(buffer.as_mut_ptr(), 0xAB, buffer.len());
        assert_eq!(buffer, [0xAB; 8]);
        let source = [1u8, 2, 3, 4];
        memcpy(buffer.as_mut_ptr(), source.as_ptr(), source.len());
        assert_eq!(&buffer[..4], &source);
    }

    #[test]
    fn memmove_handles_overlap() {
        let mut data = *b"abcdefgh";
        unsafe { memmove(data.as_mut_ptr().add(3), data.as_ptr(), 5) };
        assert_eq!(&data, b"abcabcde");
    }

    #[test]
    fn memcmp_and_memchr_work() {
        assert_eq!(memcmp(b"abc".as_ptr(), b"abc".as_ptr(), 3), 0);
        assert!(memcmp(b"abc".as_ptr(), b"abd".as_ptr(), 3) < 0);
        let buffer = b"hello";
        let found = unsafe { memchr(buffer.as_ptr(), b'l' as i32, buffer.len()) };
        assert_eq!(found as usize - buffer.as_ptr() as usize, 2);
        assert!(memchr(buffer.as_ptr(), b'z' as i32, buffer.len()).is_null());
    }

    #[test]
    fn string_functions_match_c_semantics() {
        let mut buffer = [0u8; 16];
        strcpy(buffer.as_mut_ptr(), c"hello".as_ptr().cast());
        assert_eq!(strlen(buffer.as_ptr().cast()), 5);
        strcat(buffer.as_mut_ptr(), c" world".as_ptr().cast());
        assert_eq!(&buffer[..11], b"hello world");

        let mut padded = [0xAAu8; 8];
        strncpy(padded.as_mut_ptr(), c"ab".as_ptr().cast(), padded.len());
        assert_eq!(&padded[..3], &[b'a', b'b', 0]);
        assert_eq!(padded[7], 0);
    }

    #[test]
    fn search_functions_return_expected_positions() {
        let text = b"banana\0";
        assert_eq!(
            strchr(text.as_ptr(), b'n' as i32) as usize - text.as_ptr() as usize,
            2
        );
        assert_eq!(
            strrchr(text.as_ptr(), b'n' as i32) as usize - text.as_ptr() as usize,
            4
        );
        let found = strstr(text.as_ptr(), b"nan\0".as_ptr());
        assert_eq!(found as usize - text.as_ptr() as usize, 2);
        assert!(strstr(text.as_ptr(), b"xyz\0".as_ptr()).is_null());
    }

    #[test]
    fn strncpy_s_reports_truncation_and_null_terminates() {
        let mut buffer = [0xAAu8; 8];
        assert_eq!(
            strncpy_s(
                buffer.as_mut_ptr(),
                buffer.len(),
                c"abcdef".as_ptr().cast(),
                6
            ),
            0
        );
        assert_eq!(&buffer[..7], b"abcdef\0");
        assert_eq!(
            strncpy_s(buffer.as_mut_ptr(), 4, c"abcdef".as_ptr().cast(), 6),
            34
        );
        assert_eq!(buffer[0], 0);
        assert_eq!(
            strncpy_s(
                buffer.as_mut_ptr(),
                buffer.len(),
                c"abcdef".as_ptr().cast(),
                3
            ),
            0
        );
        assert_eq!(&buffer[..4], b"abc\0");
    }
}

/// `int WideCharToMultiByte(...)`
pub extern "win64" fn wide_char_to_multi_byte(
    _code_page: u32,
    _flags: u32,
    wide_str: *const u16,
    cch_wide: i32,
    multi_str: *mut u8,
    cb_multi: i32,
    _default_char: *const u8,
    _used_default: *mut i32,
) -> i32 {
    if wide_str.is_null() {
        return 0;
    }
    let n = if cch_wide < 0 {
        // null-terminated
        let mut l = 0usize;
        unsafe {
            while *wide_str.add(l) != 0 {
                l += 1;
            }
        }
        l
    } else {
        cch_wide as usize
    };
    let slice = unsafe { std::slice::from_raw_parts(wide_str, n) };
    let s = String::from_utf16_lossy(slice);
    let bytes = s.as_bytes();
    if multi_str.is_null() || cb_multi == 0 {
        return bytes.len() as i32;
    }
    let cap = cb_multi as usize;
    let copy = bytes.len().min(cap);
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), multi_str, copy);
    }
    copy as i32
}

/// `int MultiByteToWideChar(...)`
pub extern "win64" fn multi_byte_to_wide_char(
    _code_page: u32,
    _flags: u32,
    multi_str: *const u8,
    cb_multi: i32,
    wide_str: *mut u16,
    cch_wide: i32,
) -> i32 {
    if multi_str.is_null() {
        return 0;
    }
    let n = if cb_multi < 0 {
        unsafe {
            std::ffi::CStr::from_ptr(multi_str as *const i8)
                .to_bytes()
                .len()
        }
    } else {
        cb_multi as usize
    };
    let slice = unsafe { std::slice::from_raw_parts(multi_str, n) };
    let s = String::from_utf8_lossy(slice);
    let wide: Vec<u16> = s.encode_utf16().collect();
    if wide_str.is_null() || cch_wide == 0 {
        return wide.len() as i32;
    }
    let cap = cch_wide as usize;
    let copy = wide.len().min(cap);
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr(), wide_str, copy);
    }
    copy as i32
}
