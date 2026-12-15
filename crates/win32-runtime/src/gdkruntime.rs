//! GDK runtime (xgameruntime) interposition shims.
//!
//! The EXE statically links the GDK loader shim which calls `LoadLibraryExW("xgameruntime.dll")`
//! and resolves six exports (`QueryApiImpl`, `InitializeApiImpl`, `InitializeApiImplEx`,
//! `InitializeApiImplEx2`, `XErrorReport`, `UninitializeApiImpl`). This module provides
//! ABI-correct implementations so the loader succeeds and the boot path can progress.
//!
//! `QueryApiImpl` answers `REGDB_E_CLASSNOTREG` for every IID (no interface implemented yet),
//! matching the original runtime's behaviour for a missing class; the EXE then calls
//! `XErrorReport(0x89240107, ...)`. `InitializeApiImpl*` return `S_OK` so that
//! `XGameRuntimeInitialize` succeeds.
//!
//! provenance: reimplemented — evidence: analysis/reports/exe-gdk-decompilation.md §9.1-9.3.

use std::ffi::c_void;

const S_OK: i32 = 0;
const REGDB_E_CLASSNOTREG: i32 = 0x8004_0154_u32 as i32;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

/// `HRESULT QueryApiImpl(const GUID*, const GUID*, void**)`
pub extern "win64" fn query_api_impl(
    iid: *const Guid,
    _iid2: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    if iid.is_null() || out.is_null() {
        return 0x8000_4003_u32 as i32; // E_POINTER
    }
    REGDB_E_CLASSNOTREG
}

/// `HRESULT InitializeApiImpl(uint64, uint64)` (2-arg form)
pub extern "win64" fn initialize_api_impl(_a: u64, _b: u64) -> i32 {
    S_OK
}

/// `HRESULT InitializeApiImplEx(uint64, uint64, uint32)`
pub extern "win64" fn initialize_api_impl_ex(_a: u64, _b: u64, _flags: u32) -> i32 {
    S_OK
}

/// `HRESULT InitializeApiImplEx2(uint64, uint64, uint32, void*)`
pub extern "win64" fn initialize_api_impl_ex2(
    _a: u64,
    _b: u64,
    _flags: u32,
    _options: *mut c_void,
) -> i32 {
    S_OK
}

/// `void XErrorReport(uint32, const void*)`
pub extern "win64" fn x_error_report(code: u32, message: *const u8) {
    let msg = if message.is_null() {
        String::new()
    } else {
        // Best-effort: treat as null-terminated UTF-8/ASCII.
        let mut len = 0usize;
        unsafe {
            while *message.add(len) != 0 {
                len += 1;
                if len > 4096 {
                    break;
                }
            }
            String::from_utf8_lossy(std::slice::from_raw_parts(message, len)).into_owned()
        }
    };
    eprintln!("[netherite] XErrorReport(0x{code:08x}, {msg})");
}

/// `HRESULT UninitializeApiImpl()`
pub extern "win64" fn uninitialize_api_impl() -> i32 {
    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_returns_ok() {
        assert_eq!(initialize_api_impl_ex2(0x6336_0000_2712, 0x65f4_0000_1ea9, 2, std::ptr::null_mut()), S_OK);
    }
    #[test]
    fn query_returns_classnotreg() {
        let iid = Guid { data1: 0, data2: 0, data3: 0, data4: [0; 8] };
        let mut out: *mut c_void = std::ptr::null_mut();
        assert_eq!(query_api_impl(&iid, &iid, &mut out), REGDB_E_CLASSNOTREG);
    }
}
