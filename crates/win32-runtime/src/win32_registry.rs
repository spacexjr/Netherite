//! Minimal Win32 registry functions for `api-ms-win-core-registry-l1-1-0`.
//!
//! The target uses the registry to probe for installed components. Netherite
//! does not emulate the Windows registry; every key is reported as absent so
//! callers receive the same `ERROR_FILE_NOT_FOUND` they would get on a clean
//! machine without the requested component. No fabricated success values.
//!
//! provenance: reimplemented — evidence: the `api-ms-win-core-registry-l1-1-0`
//! imports of the target and documented Win32 registry contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

pub const ERROR_FILE_NOT_FOUND: i32 = 2;
pub const ERROR_SUCCESS: i32 = 0;

pub extern "win64" fn reg_open_key_ex_a(
    _hkey: usize,
    _lp_sub_key: *const i8,
    _ul_options: u32,
    _sam_desired: u32,
    _phk_result: *mut usize,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}

pub extern "win64" fn reg_open_key_ex_w(
    _hkey: usize,
    _lp_sub_key: *const u16,
    _ul_options: u32,
    _sam_desired: u32,
    _phk_result: *mut usize,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}

pub extern "win64" fn reg_query_value_ex_a(
    _hkey: usize,
    _lp_value_name: *const i8,
    _lp_reserved: *mut u32,
    _lp_type: *mut u32,
    _lp_data: *mut u8,
    _lpcb_data: *mut u32,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}

pub extern "win64" fn reg_query_value_ex_w(
    _hkey: usize,
    _lp_value_name: *const u16,
    _lp_reserved: *mut u32,
    _lp_type: *mut u32,
    _lp_data: *mut u8,
    _lpcb_data: *mut u32,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}

pub extern "win64" fn reg_close_key(_hkey: usize) -> i32 {
    ERROR_SUCCESS
}

pub extern "win64" fn reg_enum_key_ex_a(
    _hkey: usize,
    _dw_index: u32,
    _lp_name: *mut i8,
    _lpc_name: *mut u32,
    _lp_reserved: *mut u32,
    _lp_class: *mut i8,
    _lpc_class: *mut u32,
    _lp_ft_last_write_time: *mut u8,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}

pub extern "win64" fn reg_create_key_ex_a(
    _hkey: usize,
    _lp_sub_key: *const i8,
    _reserved: u32,
    _lp_class: *const i8,
    _dw_options: u32,
    _sam_desired: u32,
    _lp_security_attributes: *mut u8,
    _phk_result: *mut usize,
    _lpdw_disposition: *mut u32,
) -> i32 {
    // Creating keys is not supported; report access denied honestly.
    5 // ERROR_ACCESS_DENIED
}

pub extern "win64" fn reg_set_value_ex_a(
    _hkey: usize,
    _lp_value_name: *const i8,
    _reserved: u32,
    _dw_type: u32,
    _lp_data: *const u8,
    _cb_data: u32,
) -> i32 {
    5 // ERROR_ACCESS_DENIED
}

pub extern "win64" fn reg_open_key_w(
    _hkey: usize,
    _lp_sub_key: *const u16,
    _phk_result: *mut usize,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}

pub extern "win64" fn reg_enum_value_a(
    _hkey: usize,
    _dw_index: u32,
    _lp_value_name: *mut i8,
    _lpc_value_name: *mut u32,
    _lp_reserved: *mut u32,
    _lp_type: *mut u32,
    _lp_data: *mut u8,
    _lpcb_data: *mut u32,
) -> i32 {
    ERROR_FILE_NOT_FOUND
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_reports_absent() {
        assert_eq!(
            reg_open_key_ex_a(0, std::ptr::null(), 0, 0, std::ptr::null_mut()),
            ERROR_FILE_NOT_FOUND
        );
        assert_eq!(reg_close_key(0), ERROR_SUCCESS);
    }
}
