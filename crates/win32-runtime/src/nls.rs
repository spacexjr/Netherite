//! ICU/CLDR collation for the MSVC _Strcoll/_Strxfrm ABI.
//!
//! This is a native Linux backend, not exact Windows NLS parity. ICU is loaded
//! dynamically; missing ICU, invalid input, locale errors, and unsupported
//! code pages fail explicitly instead of falling back to byte ordering.

use std::ffi::{c_char, c_int, c_void, CString};
use std::sync::OnceLock;

type Collator = c_void;
type Open = unsafe extern "C" fn(*const c_char, *mut i32) -> *mut Collator;
type Close = unsafe extern "C" fn(*mut Collator);
type Compare = unsafe extern "C" fn(
    *const Collator,
    *const c_char,
    i32,
    *const c_char,
    i32,
    *mut i32,
) -> i32;
type SortKey =
    unsafe extern "C" fn(*const Collator, *const u16, i32, *mut u8, i32) -> i32;

#[link(name = "dl")]
extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

#[derive(Clone, Copy)]
struct Api {
    open: Open,
    close: Close,
    compare: Compare,
    sort: SortKey,
}

// Function pointers refer to immutable ICU code; each collator is local to
// one operation and is never shared between threads.
unsafe impl Send for Api {}
unsafe impl Sync for Api {}

fn lookup(handle: *mut c_void, base: &str, version: Option<u32>) -> *mut c_void {
    let name = match version {
        Some(version) => format!("{base}_{version}"),
        None => base.to_owned(),
    };
    let Ok(name) = CString::new(name) else {
        return std::ptr::null_mut();
    };
    // SAFETY: handle is live and name is NUL terminated.
    unsafe { dlsym(handle, name.as_ptr()) }
}

fn load() -> Option<Api> {
    let mut libraries = vec!["libicui18n.so".to_owned()];
    libraries.extend((60..=99).rev().map(|version| format!("libicui18n.so.{version}")));

    for library in libraries {
        let name = CString::new(library).ok()?;
        // SAFETY: name is a NUL-terminated shared-library name.
        let handle = unsafe { dlopen(name.as_ptr(), 2) };
        if handle.is_null() {
            continue;
        }

        for version in std::iter::once(None).chain((60..=99).rev().map(Some)) {
            let open = lookup(handle, "ucol_open", version);
            let close = lookup(handle, "ucol_close", version);
            let compare = lookup(handle, "ucol_strcollUTF8", version);
            let sort_key = lookup(handle, "ucol_getSortKey", version);
            if !open.is_null()
                && !close.is_null()
                && !compare.is_null()
                && !sort_key.is_null()
            {
                // SAFETY: ICU exports these functions with the declared C ABI.
                return Some(unsafe {
                    Api {
                        open: std::mem::transmute(open),
                        close: std::mem::transmute(close),
                        compare: std::mem::transmute(compare),
                        sort: std::mem::transmute(sort_key),
                    }
                });
            }
        }

        // SAFETY: no function pointer from this handle escaped.
        unsafe {
            dlclose(handle);
        }
    }
    None
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(load).as_ref()
}

/// Whether the host provides a compatible ICU collation library.
pub fn backend_available() -> bool {
    api().is_some()
}

fn locale_id(pointer: *const u16) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    let mut units = Vec::new();
    for index in 0..4096 {
        // SAFETY: _Collvec carries a NUL-terminated UTF-16 locale name.
        let unit = unsafe { *pointer.add(index) };
        if unit == 0 {
            break;
        }
        units.push(unit);
        if index == 4095 {
            return None;
        }
    }
    let name = String::from_utf16(&units).ok()?;
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    Some(
        name.split_once('.')
            .map_or(name, |(base, _)| base)
            .replace('-', "_"),
    )
}

fn decode(page: u32, bytes: &[u8]) -> Option<String> {
    match page {
        65001 => std::str::from_utf8(bytes).ok().map(str::to_owned),
        1252 => {
            const MAP: [u16; 32] = [
                0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030,
                0x0160, 0x2039, 0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C,
                0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D,
                0x017E, 0x0178,
            ];
            let mut output = String::with_capacity(bytes.len());
            for &byte in bytes {
                let code = if (0x80..=0x9F).contains(&byte) {
                    u32::from(MAP[(byte - 0x80) as usize])
                } else {
                    u32::from(byte)
                };
                output.push(char::from_u32(code)?);
            }
            Some(output)
        }
        _ => None,
    }
}

fn open(api: &Api, locale: &str) -> Option<*mut Collator> {
    let locale = CString::new(locale).ok()?;
    let mut status = 0;
    // SAFETY: locale is NUL terminated and status is writable.
    let collator = unsafe { (api.open)(locale.as_ptr(), &mut status) };
    if collator.is_null() || status > 0 {
        if !collator.is_null() {
            // SAFETY: ICU returned a collator despite the failure status.
            unsafe { (api.close)(collator) };
        }
        None
    } else {
        Some(collator)
    }
}

/// Compare two byte ranges using the locale and code page in _Collvec.
pub fn compare(
    page: u32,
    locale_name: *const u16,
    left: &[u8],
    right: &[u8],
) -> Option<i32> {
    if left.contains(&0) || right.contains(&0) {
        return None;
    }
    let locale = locale_id(locale_name)?;
    let left = CString::new(decode(page, left)?).ok()?;
    let right = CString::new(decode(page, right)?).ok()?;
    let left_len = i32::try_from(left.as_bytes().len()).ok()?;
    let right_len = i32::try_from(right.as_bytes().len()).ok()?;
    let api = api()?;
    let collator = open(api, &locale)?;
    let mut status = 0;
    // SAFETY: strings and collator remain live for the duration of the call.
    let result = unsafe {
        (api.compare)(
            collator,
            left.as_ptr(),
            left_len,
            right.as_ptr(),
            right_len,
            &mut status,
        )
    };
    // SAFETY: this invocation owns the collator.
    unsafe {
        (api.close)(collator);
    }
    if status > 0 {
        None
    } else {
        Some(result)
    }
}

/// Produce the locale sort key for a byte range, excluding ICU's final NUL.
pub fn sort_key(page: u32, locale_name: *const u16, source: &[u8]) -> Option<Vec<u8>> {
    if source.contains(&0) {
        return None;
    }
    let locale = locale_id(locale_name)?;
    let source = decode(page, source)?;
    let utf16: Vec<u16> = source.encode_utf16().collect();
    let source_len = i32::try_from(utf16.len()).ok()?;
    let api = api()?;
    let collator = open(api, &locale)?;

    // ICU's size query returns the required count including its terminating NUL.
    // SAFETY: null output with capacity zero is ICU's documented size query.
    let required = unsafe {
        (api.sort)(
            collator,
            utf16.as_ptr(),
            source_len,
            std::ptr::null_mut(),
            0,
        )
    };
    if required <= 0 {
        // SAFETY: this invocation owns the collator.
        unsafe {
            (api.close)(collator);
        }
        return None;
    }

    let mut key = vec![0u8; required as usize];
    // SAFETY: key has the capacity reported by ICU.
    let written = unsafe {
        (api.sort)(
            collator,
            utf16.as_ptr(),
            source_len,
            key.as_mut_ptr(),
            required,
        )
    };
    // SAFETY: this invocation owns the collator.
    unsafe {
        (api.close)(collator);
    }
    if written <= 0 || written as usize > key.len() || key[written as usize - 1] != 0 {
        return None;
    }
    key.truncate(written as usize - 1);
    Some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_code_pages_decode_strictly() {
        assert_eq!(
            decode(65001, "ação".as_bytes()).as_deref(),
            Some("ação")
        );
        assert_eq!(decode(65001, &[0xFF]), None);
        assert_eq!(decode(1252, &[0xE9]).as_deref(), Some("é"));
        assert_eq!(decode(932, b"abc"), None);
    }

    #[test]
    fn windows_locale_names_are_normalized() {
        let name: Vec<u16> = "pt-BR.1252\0".encode_utf16().collect();
        assert_eq!(locale_id(name.as_ptr()).as_deref(), Some("pt_BR"));
    }

    #[test]
    fn named_locale_uses_icu_or_fails_explicitly() {
        let name: Vec<u16> = "en-US\0".encode_utf16().collect();
        let result = compare(65001, name.as_ptr(), b"alpha", b"beta");
        if backend_available() {
            assert!(matches!(result, Some(value) if value < 0));
            let key = sort_key(65001, name.as_ptr(), b"alpha").expect("ICU sort key");
            assert!(!key.is_empty());
            assert!(!key.contains(&0));
        } else {
            assert_eq!(result, None);
            assert_eq!(sort_key(65001, name.as_ptr(), b"alpha"), None);
        }
    }
}
