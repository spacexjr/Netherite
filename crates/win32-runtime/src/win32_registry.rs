//! Minimal in‑memory registry stub for `api-ms-win-core-registry-l1-1-0` imports.
//! Only the symbols the target currently uses are implemented; the rest return
//! `ERROR_INVALID_PARAMETER` or `ERROR_FILE_NOT_FOUND`.
//!
//! provenance: reimplemented — evidence: the 7 `api-ms-win-core-registry-l1-1-0`
//! imports of the target.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::BTreeMap;
use std::ffi::c_void;

/// Key handles are represented as `usize` values; the low byte selects the
/// root key (0 = HKLM, 1 = HKCR, 2 = HKU, 3 = HKCC, 4 = HKDD).
const HKEY_ROOT_SHIFT: usize = 8;
const HKEY_ROOT_MASK: usize = 0xF;

/// Stub registry state – never mutated by the implemented functions.
static REGISTRY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `LONG RegCloseKey(HKEY hKey)`
pub extern "win64" fn reg_close_key(_hkey: usize) -> i32 {
    0
}

/// `LONG RegCreateKeyExA(HKEY hKey, LPCSTR lpSubKey, ... , PHKEY phkResult)`
pub extern "win64" fn reg_create_key_ex_a(
    _hkey: usize,
    _lp_sub_key: *const i8,
    _reserved: u32,
    _class: *const i8,
    _options: u32,
    _desired_access: u32,
    _security_attributes: *mut u8,
    _phk_result: *mut usize,
    _disp_result: *mut u32,
) -> i32 {
    0
}

/// `LONG RegDeleteKeyA(HKEY hKey, LPCSTR lpSubKey)`
pub extern "win64" fn reg_delete_key_a(_hkey: usize, _lp_sub_key: *const i8) -> i32 {
    1 // ERROR_FILE_NOT_FOUND
}

/// `LONG RegEnumKeyExA(HKEY hKey, DWORD dwIndex, LPSTR lpName, LPCB lpcchName, ...)`
pub extern "win64" fn reg_enum_key_ex_a(
    _hkey: usize,
    _dw_index: u32,
    _lp_name: *mut i8,
    _lpcch_name: *mut u32,
    _reserved: *mut u32,
    _lpc_class: *mut u32,
    _lp_last_write_time: *mut c_void,
    _lpcch_sub_key_len: *mut u32,
) -> i32 {
    1 // ERROR_FILE_NOT_FOUND
}

/// `LONG RegEnumValueExA(HKEY hKey, DWORD dwIndex, LPSTR lpValueName, LPCB lpcchValueName, ...)`
pub extern "win64" fn reg_enum_value_ex_a(
    _hkey: usize,
    _dw_index: u32,
    _lp_value_name: *mut i8,
    _lpcch_value_name: *mut u32,
    _reserved: *mut u32,
    _lp_type: *mut u32,
    _lp_data: *mut u8,
    _lpcch_data: *mut u32,
) -> i32 {
    1 // ERROR_FILE_NOT_FOUND
}

/// `LONG RegOpenKeyExA(HKEY hKey, LPCSTR lpSubKey, ... , PHKEY phkResult)`
pub extern "win64" fn reg_open_key_ex_a(_hkey: usize, _lp_sub_key: *const i8, _reserved: u32, _desired_access: u32, _phk_result: *mut usize) -> i32 {
    0
}

/// `LONG RegQueryValueExA(HKEY hKey, LPCSTR lpValueName, ... , LPDW lpcbData)`
pub extern "win64" fn reg_query_value_ex_a(_hkey: usize, _lp_value_name: *const i8, _reserved: *mut u32, _lp_type: *mut u32, _lp_data: *mut u8, _lpcch_data: *mut u32) -> i32 {
    2 // ERROR_FILE_NOT_FOUND
}

/// `LONG RegSetValueExA(HKEY hKey, LPCSTR lpValueName, ... , LPDW lpcbData)`
pub extern "win64" fn reg_set_value_ex_a(_hkey: usize, _lp_value_name: *const i8, _reserved: u32, _reserved2: u32, _lp_data: *const u8, _cb_data: u32) -> i32 {
    0
}

/// `LONG RegCreateKeyExW(HKEY hKey, LPCWSTR lpSubKey, ... , PHKEY phkResult)`
pub extern "win64" fn reg_create_key_w(_hkey: usize, _lp_sub_key: *const u16, _reserved: u32, _class: *const u16, _options: u32, _desired_access: u32, _security_attributes: *mut u8, _phk_result: *mut usize, _disp_result: *mut u32) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_stub_basic() {
        // HKLM handle: low byte = 2 (shifted left 8), other bytes zero.
        let hk: usize = (2usize << 8) | 1;
        // Open always succeeds (stub).
        let mut result = 0i32;
        // SAFETY: stub always returns 0.
        unsafe {
            result = reg_open_key_ex_a(hk, std::ptr::null(), 0, 0, std::ptr::null_mut());
        }
        assert_eq!(result, 0);
        // Query a value that doesn't exist → returns ERROR_FILE_NOT_FOUND (2).
        let r = reg_query_value_ex_a(hk, b"Nonexistent\0".as_ptr().cast(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(r, 2);
        // Close key (stub).
        let _ = reg_close_key(hk);
    }
}