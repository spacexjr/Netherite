//! GDK runtime (xgameruntime) interposition shims.
//!
//! The EXE statically links the GDK loader shim which calls `LoadLibraryExW("xgameruntime.dll")`
//! and resolves six exports (`QueryApiImpl`, `InitializeApiImpl`, `InitializeApiImplEx`,
//! `InitializeApiImplEx2`, `XErrorReport`, `UninitializeApiImpl`). This module provides
//! ABI-correct implementations so the loader succeeds and the boot path can progress.
//!
//! `QueryApiImpl` now hands out a vtable for the two recovered interfaces
//! (XUser `01ACD177…` and the hidden `CEF4FAC0…`), so the boot path can progress
//! past `REGDB_E_CLASSNOTREG`. Every slot is either a confirmed method or an
//! honest `E_NOTIMPL` stub; no slot pretends success.
//!
//! provenance: reimplemented — evidence: analysis/reports/exe-gdk-decompilation.md §9.1-9.3,
//! analysis/reports/xuser-iid-01acd177.md.

use std::ffi::c_void;

const S_OK: i32 = 0;
const E_POINTER: i32 = 0x8000_4003_u32 as i32;
const E_NOTIMPL: i32 = 0x8000_4001_u32 as i32;
const E_NOINTERFACE: i32 = 0x8000_4002_u32 as i32;
const REGDB_E_CLASSNOTREG: i32 = 0x8004_0154_u32 as i32;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

const IID_XUSER: Guid = Guid {
    data1: 0x01AC_D177,
    data2: 0x91F9,
    data3: 0x4763,
    data4: [0xA3, 0x8E, 0xCC, 0xBB, 0x55, 0xCE, 0x32, 0xE0],
};
const IID_HIDDEN: Guid = Guid {
    data1: 0xCEF4_FAC0,
    data2: 0x7676,
    data3: 0x4A94,
    data4: [0xA1, 0x19, 0x4C, 0x43, 0xF9, 0xEB, 0x5B, 0x74],
};

fn guid_eq(a: &Guid, b: &Guid) -> bool {
    a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
}

// ---------------------------------------------------------------------------
// Vtable functions (extern "win64")
// ---------------------------------------------------------------------------

unsafe extern "win64" fn qi(_this: *mut c_void, _riid: *const Guid, ppv: *mut *mut c_void) -> i32 {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}

unsafe extern "win64" fn add_ref(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "win64" fn release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "win64" fn close_handle(_this: *mut c_void, _handle: *mut c_void) {
    eprintln!("[netherite] GDK XUserCloseHandle called (no-op)");
}

unsafe extern "win64" fn add_async(
    _this: *mut c_void,
    _options: u32,
    _async_block: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUserAddAsync called — not implemented (no Xbox auth handle yet)");
    E_NOTIMPL
}

unsafe extern "win64" fn add_result(
    _this: *mut c_void,
    _async_block: *mut c_void,
    _out_handle: *mut *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUserAddResult called — not implemented");
    E_NOTIMPL
}

unsafe extern "win64" fn stub2(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    E_NOTIMPL
}

unsafe extern "win64" fn stub5(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: u32,
    _d: *mut c_void,
    _e: *mut c_void,
) -> i32 {
    E_NOTIMPL
}

unsafe extern "win64" fn stub9(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
    _f: *mut c_void,
    _g: *mut c_void,
    _h: *mut c_void,
    _i: *mut c_void,
) -> i32 {
    E_NOTIMPL
}

unsafe extern "win64" fn stub_c8(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u64,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
) -> i32 {
    E_NOTIMPL
}

unsafe extern "win64" fn stub_108(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
    _c: *mut c_void,
    _d: *mut c_void,
) -> i32 {
    E_NOTIMPL
}

unsafe extern "win64" fn stub_110(_this: *mut c_void, _a: *mut c_void, _b: u8) -> u8 {
    0
}

unsafe extern "win64" fn hidden_0x18(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK hidden interface (CEF4FAC0) slot 0x18 called — not implemented");
    E_NOTIMPL
}

// slot-specific logging stubs for tracked slots
unsafe extern "win64" fn slot_0x18(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x18 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x28(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x28 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x48(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x48 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x58(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x58 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x60(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x60 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x68(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x68 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x98(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x98 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0xa0(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: u32,
    _d: *mut c_void,
    _e: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0xa0 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0xb8(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u32,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
    _f: *mut c_void,
    _g: *mut c_void,
    _h: *mut c_void,
    _i: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0xb8 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0xc0(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0xc0 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0xc8(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u64,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0xc8 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x108(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
    _c: *mut c_void,
    _d: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x108 called — not implemented");
    E_NOTIMPL
}
unsafe extern "win64" fn slot_0x110(_this: *mut c_void, _a: *mut c_void, _b: u8) -> u8 {
    eprintln!("[netherite] GDK XUser vtable 0x110 called — not implemented");
    0
}

// ---------------------------------------------------------------------------
// Vtable construction (runtime)
// ---------------------------------------------------------------------------

fn build_xuser_vtable() -> *const c_void {
    let mut v: Box<[usize; 35]> = Box::new([0usize; 35]);
    let d = stub2 as *const () as usize;
    for i in 0..35 {
        v[i] = d;
    }
    v[0] = qi as *const () as usize;
    v[1] = add_ref as *const () as usize;
    v[2] = release as *const () as usize;
    v[3] = slot_0x18 as *const () as usize;
    v[4] = close_handle as *const () as usize;
    v[5] = slot_0x28 as *const () as usize;
    v[6] = d;
    v[7] = add_async as *const () as usize;
    v[8] = add_result as *const () as usize;
    v[9] = slot_0x48 as *const () as usize;
    v[10] = d;
    v[11] = slot_0x58 as *const () as usize;
    v[12] = slot_0x60 as *const () as usize;
    v[13] = slot_0x68 as *const () as usize;
    v[19] = slot_0x98 as *const () as usize;
    v[20] = slot_0xa0 as *const () as usize;
    v[23] = slot_0xb8 as *const () as usize;
    v[24] = slot_0xc0 as *const () as usize;
    v[25] = slot_0xc8 as *const () as usize;
    v[33] = slot_0x108 as *const () as usize;
    v[34] = slot_0x110 as *const () as usize;
    Box::leak(v).as_ptr() as *const c_void
}

fn build_hidden_vtable() -> *const c_void {
    let mut v: Box<[usize; 4]> = Box::new([0usize; 4]);
    v[0] = qi as *const () as usize;
    v[1] = add_ref as *const () as usize;
    v[2] = release as *const () as usize;
    v[3] = hidden_0x18 as *const () as usize;
    Box::leak(v).as_ptr() as *const c_void
}

static XUSER_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static HIDDEN_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn xuser_vtable_ptr() -> *const c_void {
    *XUSER_VTABLE_PTR.get_or_init(|| build_xuser_vtable() as usize) as *const c_void
}

fn hidden_vtable_ptr() -> *const c_void {
    *HIDDEN_VTABLE_PTR.get_or_init(|| build_hidden_vtable() as usize) as *const c_void
}

// ---------------------------------------------------------------------------
// Exports
// ---------------------------------------------------------------------------

pub extern "win64" fn query_api_impl(
    iid: *const Guid,
    iid2: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    if iid.is_null() || iid2.is_null() || out.is_null() {
        return E_POINTER;
    }
    let (a, b) = unsafe { (*iid, *iid2) };
    let table = if guid_eq(&b, &IID_XUSER) || guid_eq(&b, &IID_HIDDEN) {
        if guid_eq(&b, &IID_XUSER) {
            Some(xuser_vtable_ptr())
        } else {
            Some(hidden_vtable_ptr())
        }
    } else if guid_eq(&a, &IID_XUSER) {
        Some(xuser_vtable_ptr())
    } else if guid_eq(&a, &IID_HIDDEN) {
        Some(hidden_vtable_ptr())
    } else {
        None
    };
    match table {
        Some(t) => {
            unsafe { *out = t as *mut c_void };
            S_OK
        }
        None => REGDB_E_CLASSNOTREG,
    }
}

pub extern "win64" fn initialize_api_impl(_a: u64, _b: u64) -> i32 {
    S_OK
}

pub extern "win64" fn initialize_api_impl_ex(_a: u64, _b: u64, _flags: u32) -> i32 {
    S_OK
}

pub extern "win64" fn initialize_api_impl_ex2(
    _a: u64,
    _b: u64,
    _flags: u32,
    _options: *mut c_void,
) -> i32 {
    S_OK
}

pub extern "win64" fn x_error_report(code: u32, message: *const u8) {
    let msg = if message.is_null() {
        String::new()
    } else {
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

pub extern "win64" fn uninitialize_api_impl() -> i32 {
    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_returns_ok() {
        assert_eq!(
            initialize_api_impl_ex2(0x6336_0000_2712, 0x65f4_0000_1ea9, 2, std::ptr::null_mut()),
            S_OK
        );
    }
    #[test]
    fn unknown_iid_returns_classnotreg() {
        let iid = Guid {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        };
        let mut out: *mut c_void = std::ptr::null_mut();
        assert_eq!(query_api_impl(&iid, &iid, &mut out), REGDB_E_CLASSNOTREG);
        assert!(out.is_null());
    }
    #[test]
    fn xuser_iid_returns_vtable() {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = query_api_impl(&IID_XUSER, &IID_XUSER, &mut out);
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
    }
}
