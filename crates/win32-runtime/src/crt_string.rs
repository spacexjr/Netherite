//! CRT string/environment helpers imported through `MallocRedirect.dll`.
//!
//! These allocate with the allocator in [`crate::heap`], so the caller can free
//! the result with `free` exactly as in MSVC.
//!
//! provenance: reimplemented — evidence: the `_strdup`, `_wcsdup`, `_dupenv_s`
//! and `_wdupenv_s` imports of the target.

use std::ffi::CStr;

/// `char *_strdup(const char *source)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn strdup(source: *const i8) -> *mut i8 {
    if source.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller passes a NUL-terminated ANSI string.
    let bytes = unsafe { CStr::from_ptr(source) }.to_bytes();
    let pointer = crate::heap::malloc(bytes.len() + 1).cast::<i8>();
    if pointer.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: `pointer` holds `bytes.len() + 1` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr().cast::<i8>(), pointer, bytes.len());
        *pointer.add(bytes.len()) = 0;
    }
    pointer
}

/// `wchar_t *_wcsdup(const wchar_t *source)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn wcsdup(source: *const u16) -> *mut u16 {
    if source.is_null() {
        return std::ptr::null_mut();
    }
    let mut length = 0;
    // SAFETY: the caller passes a NUL-terminated wide string.
    unsafe {
        while *source.add(length) != 0 {
            length += 1;
        }
    }
    let pointer = crate::heap::malloc((length + 1) * 2).cast::<u16>();
    if pointer.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: `pointer` holds `length + 1` UTF-16 units.
    unsafe {
        std::ptr::copy_nonoverlapping(source, pointer, length);
        *pointer.add(length) = 0;
    }
    pointer
}

/// `errno_t _dupenv_s(char **buffer, size_t *number_of_elements, const char *name)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn dupenv_s(
    buffer: *mut *mut i8,
    number_of_elements: *mut usize,
    name: *const i8,
) -> i32 {
    if buffer.is_null() {
        return 22; // EINVAL
    }
    // SAFETY: every out pointer is checked; the caller owns them.
    unsafe {
        *buffer = std::ptr::null_mut();
        if !number_of_elements.is_null() {
            *number_of_elements = 0;
        }
    }
    if name.is_null() {
        return 22;
    }
    // SAFETY: `name` is NUL-terminated.
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let Some(value) = std::env::var_os(name.as_ref()) else {
        // Variable not found: null buffer, zero length, no error.
        return 0;
    };
    let value = value.to_string_lossy();
    let bytes = value.as_bytes();
    let pointer = crate::heap::malloc(bytes.len() + 1).cast::<i8>();
    if pointer.is_null() {
        return 12; // ENOMEM
    }
    // SAFETY: `pointer` holds `bytes.len() + 1` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr().cast::<i8>(), pointer, bytes.len());
        *pointer.add(bytes.len()) = 0;
        *buffer = pointer;
        if !number_of_elements.is_null() {
            *number_of_elements = bytes.len() + 1;
        }
    }
    0
}

/// `errno_t _wdupenv_s(wchar_t **buffer, size_t *number_of_elements, const wchar_t *name)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn wdupenv_s(
    buffer: *mut *mut u16,
    number_of_elements: *mut usize,
    name: *const u16,
) -> i32 {
    if buffer.is_null() {
        return 22; // EINVAL
    }
    // SAFETY: every out pointer is checked; the caller owns them.
    unsafe {
        *buffer = std::ptr::null_mut();
        if !number_of_elements.is_null() {
            *number_of_elements = 0;
        }
    }
    if name.is_null() {
        return 22;
    }
    let mut length = 0;
    // SAFETY: `name` is NUL-terminated.
    unsafe {
        while *name.add(length) != 0 {
            length += 1;
        }
    }
    let name = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(name, length) });
    let Some(value) = std::env::var_os(name) else {
        return 0;
    };
    let wide: Vec<u16> = value.to_string_lossy().encode_utf16().collect();
    let pointer = crate::heap::malloc((wide.len() + 1) * 2).cast::<u16>();
    if pointer.is_null() {
        return 12; // ENOMEM
    }
    // SAFETY: `pointer` holds `wide.len() + 1` UTF-16 units.
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr(), pointer, wide.len());
        *pointer.add(wide.len()) = 0;
        *buffer = pointer;
        if !number_of_elements.is_null() {
            *number_of_elements = wide.len() + 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// Case-insensitive comparison and C-locale character classification
// ---------------------------------------------------------------------------

/// ASCII-only lowercasing (the C locale of this runtime).
fn ascii_lower(byte: u8) -> u8 {
    byte.to_ascii_lowercase()
}

/// ASCII-only lowercasing for a UTF-16 code unit.
fn ascii_lower_wide(unit: u16) -> u16 {
    if (u16::from(b'A')..=u16::from(b'Z')).contains(&unit) {
        unit + u16::from(b'a' - b'A')
    } else {
        unit
    }
}

/// `int _stricmp(const char *a, const char *b)` — case-insensitive compare.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn stricmp(left: *const i8, right: *const i8) -> i32 {
    if left.is_null() || right.is_null() {
        return i32::from(right.is_null() as i8) - i32::from(left.is_null() as i8);
    }
    let mut index = 0usize;
    loop {
        // SAFETY: both inputs are NUL-terminated strings by contract.
        let a = unsafe { *left.add(index) } as u8;
        // SAFETY: as above.
        let b = unsafe { *right.add(index) } as u8;
        let la = ascii_lower(a);
        let lb = ascii_lower(b);
        if la != lb {
            return i32::from(la) - i32::from(lb);
        }
        if a == 0 {
            return 0;
        }
        index += 1;
    }
}

/// `int _strnicmp(const char *a, const char *b, size_t count)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn strnicmp(left: *const i8, right: *const i8, count: usize) -> i32 {
    if left.is_null() || right.is_null() {
        return i32::from(right.is_null() as i8) - i32::from(left.is_null() as i8);
    }
    for index in 0..count {
        // SAFETY: both inputs are valid for `count` bytes by contract.
        let a = unsafe { *left.add(index) } as u8;
        // SAFETY: as above.
        let b = unsafe { *right.add(index) } as u8;
        let la = ascii_lower(a);
        let lb = ascii_lower(b);
        if la != lb {
            return i32::from(la) - i32::from(lb);
        }
        if a == 0 {
            return 0;
        }
    }
    0
}

/// `int _wcsnicmp(const wchar_t *a, const wchar_t *b, size_t count)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn wcsnicmp(left: *const u16, right: *const u16, count: usize) -> i32 {
    if left.is_null() || right.is_null() {
        return i32::from(right.is_null() as i8) - i32::from(left.is_null() as i8);
    }
    for index in 0..count {
        // SAFETY: both inputs are valid for `count` units by contract.
        let a = unsafe { *left.add(index) };
        // SAFETY: as above.
        let b = unsafe { *right.add(index) };
        let la = ascii_lower_wide(a);
        let lb = ascii_lower_wide(b);
        if la != lb {
            return i32::from(la) - i32::from(lb);
        }
        if a == 0 {
            return 0;
        }
    }
    0
}

macro_rules! ctype_predicate {
    ($($name:ident => $method:ident),* $(,)?) => {
        $(
            #[doc = concat!("`", stringify!($name), "`")]
            pub extern "win64" fn $name(value: i32) -> i32 {
                let byte = value as u8;
                // EOF (-1) and non-ASCII never classify as printable classes.
                if value < 0 || value > 255 {
                    i32::from(0)
                } else {
                    i32::from(byte.$method())
                }
            }
        )*
    };
}

ctype_predicate! {
    isalnum => is_ascii_alphanumeric,
    isalpha => is_ascii_alphabetic,
    iscntrl => is_ascii_control,
    isdigit => is_ascii_digit,
    islower => is_ascii_lowercase,
    ispunct => is_ascii_punctuation,
    isspace => is_ascii_whitespace,
    isupper => is_ascii_uppercase,
    isxdigit => is_ascii_hexdigit,
}

/// `int iswcntrl(wint_t value)`
pub extern "win64" fn iswcntrl(value: i32) -> i32 {
    i32::from((0..=0x1f).contains(&value) || value == 0x7f)
}

/// `int iswspace(wint_t value)`
pub extern "win64" fn iswspace(value: i32) -> i32 {
    i32::from(matches!(value, 0x20 | 0x09..=0x0d))
}

/// `int tolower(int value)`
pub extern "win64" fn tolower(value: i32) -> i32 {
    if (0..=255).contains(&value) {
        i32::from((value as u8).to_ascii_lowercase())
    } else {
        value
    }
}

/// `int toupper(int value)`
pub extern "win64" fn toupper(value: i32) -> i32 {
    if (0..=255).contains(&value) {
        i32::from((value as u8).to_ascii_uppercase())
    } else {
        value
    }
}

/// `size_t strcspn(const char *s, const char *reject)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn strcspn(text: *const i8, reject: *const i8) -> usize {
    if text.is_null() || reject.is_null() {
        return 0;
    }
    // SAFETY: both inputs are NUL-terminated strings by contract.
    let reject = unsafe { CStr::from_ptr(reject) }.to_bytes();
    let mut index = 0usize;
    loop {
        // SAFETY: `text` is NUL-terminated.
        let byte = unsafe { *text.add(index) } as u8;
        if byte == 0 || reject.contains(&byte) {
            return index;
        }
        index += 1;
    }
}

/// `size_t strspn(const char *s, const char *accept)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn strspn(text: *const i8, accept: *const i8) -> usize {
    if text.is_null() || accept.is_null() {
        return 0;
    }
    // SAFETY: both inputs are NUL-terminated strings by contract.
    let accept = unsafe { CStr::from_ptr(accept) }.to_bytes();
    let mut index = 0usize;
    loop {
        // SAFETY: `text` is NUL-terminated.
        let byte = unsafe { *text.add(index) } as u8;
        if byte == 0 || !accept.contains(&byte) {
            return index;
        }
        index += 1;
    }
}

/// `char *strpbrk(const char *s, const char *accept)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn strpbrk(text: *const i8, accept: *const i8) -> *const i8 {
    if text.is_null() || accept.is_null() {
        return std::ptr::null();
    }
    // SAFETY: both inputs are NUL-terminated strings by contract.
    let accept = unsafe { CStr::from_ptr(accept) }.to_bytes();
    let mut index = 0usize;
    loop {
        // SAFETY: `text` is NUL-terminated.
        let byte = unsafe { *text.add(index) } as u8;
        if byte == 0 {
            return std::ptr::null();
        }
        if accept.contains(&byte) {
            // SAFETY: `index` is within the string.
            return unsafe { text.add(index) };
        }
        index += 1;
    }
}

/// `size_t strnlen(const char *s, size_t max)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn strnlen_ascii(text: *const i8, max: usize) -> usize {
    if text.is_null() {
        return 0;
    }
    for index in 0..max {
        // SAFETY: the caller guarantees `max` readable bytes.
        if unsafe { *text.add(index) } == 0 {
            return index;
        }
    }
    max
}

/// `int wcscmp(const wchar_t *a, const wchar_t *b)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn wcscmp(left: *const u16, right: *const u16) -> i32 {
    if left.is_null() || right.is_null() {
        return i32::from(right.is_null() as i8) - i32::from(left.is_null() as i8);
    }
    let mut index = 0usize;
    loop {
        // SAFETY: both inputs are NUL-terminated wide strings.
        let a = unsafe { *left.add(index) };
        // SAFETY: as above.
        let b = unsafe { *right.add(index) };
        if a != b {
            return i32::from(a) - i32::from(b);
        }
        if a == 0 {
            return 0;
        }
        index += 1;
    }
}

/// `errno_t wcscpy_s(wchar_t *dest, size_t size, const wchar_t *src)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn wcscpy_s(dest: *mut u16, size: usize, source: *const u16) -> i32 {
    if dest.is_null() || size == 0 {
        return 22; // EINVAL
    }
    if source.is_null() {
        // SAFETY: `size >= 1`, so the first unit is writable.
        unsafe { *dest = 0 };
        return 22;
    }
    let mut index = 0usize;
    loop {
        // SAFETY: `source` is NUL-terminated.
        let unit = unsafe { *source.add(index) };
        if index >= size {
            // SAFETY: `size >= 1`.
            unsafe { *dest = 0 };
            return 34; // ERANGE
        }
        // SAFETY: `index < size`, so this unit is writable.
        unsafe { *dest.add(index) = unit };
        if unit == 0 {
            return 0;
        }
        index += 1;
    }
}

/// `errno_t wcscat_s(wchar_t *dest, size_t size, const wchar_t *src)`
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub extern "win64" fn wcscat_s(dest: *mut u16, size: usize, source: *const u16) -> i32 {
    if dest.is_null() || size == 0 {
        return 22;
    }
    let mut length = 0usize;
    // SAFETY: `dest` is a NUL-terminated wide string within `size` units.
    while length < size && unsafe { *dest.add(length) } != 0 {
        length += 1;
    }
    if length == size {
        // SAFETY: `size >= 1`.
        unsafe { *dest = 0 };
        return 22;
    }
    if source.is_null() {
        return 22;
    }
    let mut index = 0usize;
    loop {
        // SAFETY: `source` is NUL-terminated.
        let unit = unsafe { *source.add(index) };
        if length + index >= size {
            // SAFETY: `size >= 1`.
            unsafe { *dest = 0 };
            return 34;
        }
        // SAFETY: `length + index < size`.
        unsafe { *dest.add(length + index) = unit };
        if unit == 0 {
            return 0;
        }
        index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strdup_copies_the_string() {
        let pointer = strdup(c"hello".as_ptr());
        assert!(!pointer.is_null());
        // SAFETY: the result is a NUL-terminated copy.
        let copy = unsafe { CStr::from_ptr(pointer) };
        assert_eq!(copy.to_bytes(), b"hello");
        crate::heap::free(pointer.cast());
    }

    #[test]
    fn wcsdup_copies_the_wide_string() {
        let source: [u16; 4] = [b'a' as u16, b'b' as u16, 0, 0];
        let pointer = wcsdup(source.as_ptr());
        assert!(!pointer.is_null());
        // SAFETY: the result holds the same units plus a terminator.
        unsafe {
            assert_eq!(*pointer, b'a' as u16);
            assert_eq!(*pointer.add(1), b'b' as u16);
            assert_eq!(*pointer.add(2), 0);
        }
        crate::heap::free(pointer.cast());
    }

    #[test]
    fn dupenv_reports_missing_variable_as_empty() {
        let mut buffer: *mut i8 = std::ptr::null_mut();
        let mut size = 0usize;
        let code = dupenv_s(
            &mut buffer,
            &mut size,
            c"NETHERITE_DEFINITELY_UNSET_VARIABLE".as_ptr(),
        );
        assert_eq!(code, 0);
        assert!(buffer.is_null());
        assert_eq!(size, 0);
    }
}
