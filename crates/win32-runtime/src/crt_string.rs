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
