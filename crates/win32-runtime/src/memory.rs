//! C memory and string primitives imported from `VCRUNTIME140`/the CRT.
//!
//! These are real implementations with the documented MSVC semantics,
//! including null termination, overlap rules (`memmove` copies, `memcpy`
//! requires disjoint ranges) and the checked `strncpy_s` contract.
//!
//! provenance: reimplemented — evidence: the `memset`/`memcpy`/`memmove`/
//! `memcmp`/`memchr`/`str*`/`wcslen` imports of the target.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// `void *memset(void *destination, int value, size_t count)`
pub extern "win64" fn memset(destination: *mut u8, value: i32, count: usize) -> *mut u8 {
    if !destination.is_null() {
        unsafe { std::ptr::write_bytes(destination, value as u8, count) };
    }
    destination
}

/// `void *memcpy(void *destination, const void *source, size_t count)`
pub extern "win64" fn memcpy(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    if count != 0 && !destination.is_null() && !source.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(source, destination, count) };
    }
    destination
}

/// `void *memmove(void *destination, const void *source, size_t count)`
pub extern "win64" fn memmove(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    if count != 0 && !destination.is_null() && !source.is_null() {
        unsafe { std::ptr::copy(source, destination, count) };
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
    let mut length = 0;
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
    }
    length
}

/// `size_t wcslen(const wchar_t *text)`
pub extern "win64" fn wcslen(text: *const u16) -> usize {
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

/// `errno_t strncpy_s(char *destination, rsize_t destination_size, const char *source, rsize_t count)`
pub extern "win64" fn strncpy_s(
    destination: *mut u8,
    destination_size: usize,
    source: *const u8,
    count: usize,
) -> i32 {
    eprintln!("[dbg] strncpy_s called: dest_size={}, count={}, first_src_byte={}", destination_size, count, unsafe { *source });
    if destination.is_null() || destination_size == 0 {
        return 22; // EINVAL
    }
    unsafe { *destination = 0 };
    eprintln!("[dbg] after init: dest[0]={}", unsafe { *destination });
    if source.is_null() {
        return 22;
    }
    eprintln!("[dbg] src not null");
    if count == 0 {
        return 0;
    }
    eprintln!("[dbg] count != 0");
    // We can write at most `destination_size - 1` characters plus a NUL terminator.
    let capacity = destination_size - 1;
    eprintln!("[dbg] capacity={}", capacity);
    if capacity == 0 {
        return 0;
    }
    let to_copy = count.min(capacity);
    let mut index = 0;
    while index < to_copy {
        // SAFETY: `index < to_copy <= capacity <= destination_size - 1`,
        // and the caller must ensure `source` points to readable memory
        // of at least `to_copy` bytes.
        let byte = unsafe { *source.add(index) };
        unsafe { *destination.add(index) = byte };
        index += 1;
    }
    // NUL-terminate the destination at the position we stopped.
    unsafe { *destination.add(index) = 0 };
    // If we copied fewer than `count` bytes, the destination buffer was too small
    // to hold the full source string; return ERANGE per the Secure CRT spec.
    if index < count {
        return 34 // ERANGE
    } else {
        return 0
    }
}

/// `char *strcat(char *destination, const char *source)`
pub extern "win64" fn strcat(destination: *mut u8, source: *const u8) -> *mut u8 {
    let length = strlen(destination.cast());
    strcpy(destination.wrapping_add(length), source);
    destination
}

/// `char *strchr(const char *text, int character)`
pub extern "win64" fn strchr(text: *const u8, character: i32) -> *mut u8 {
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
