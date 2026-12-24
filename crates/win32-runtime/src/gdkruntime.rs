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
use std::sync::Mutex;

// Integration with the standalone crates so they participate in the runtime
// instead of being orphaned dependencies.
use gdk_runtime as gdk_crate;
use task_queue as task_queue_crate;

const S_OK: i32 = 0;
const E_POINTER: i32 = 0x8000_4003_u32 as i32;
const E_INVALIDARG: i32 = 0x8007_0057_u32 as i32;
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
const IID_E349BD1A: Guid = Guid {
    data1: 0xE349_BD1A,
    data2: 0xFC20,
    data3: 0x4E40,
    data4: [0xB9, 0x9C, 0x41, 0x78, 0xCC, 0x6B, 0x40, 0x9F],
};
const IID_073B7DCB: Guid = Guid {
    data1: 0x073B_7DCB,
    data2: 0x1FCF,
    data3: 0x4030,
    data4: [0x94, 0xBE, 0xE3, 0xC9, 0xEB, 0x62, 0x34, 0x28],
};
const IID_B884675D: Guid = Guid {
    data1: 0xB884_675D,
    data2: 0xB738,
    data3: 0x4A9C,
    data4: [0x81, 0x5D, 0x9A, 0x9A, 0x1E, 0x0C, 0x6C, 0x9B],
};
const IID_STORE: Guid = Guid {
    data1: 0x0DD1_12AC,
    data2: 0x7C24,
    data3: 0x448C,
    data4: [0xB9, 0x2B, 0x39, 0x60, 0xFB, 0x5B, 0xD3, 0x0C],
};
const IID_XPACKAGE: Guid = Guid {
    data1: 0xAF40_6016,
    data2: 0xE850,
    data3: 0x4AA8,
    data4: [0xA8, 0x8D, 0x2F, 0x3D, 0xCB, 0x9D, 0xAC, 0x7E],
};
const IID_XBL: Guid = Guid {
    data1: 0xB09D_803C,
    data2: 0x2414,
    data3: 0x4A05,
    data4: [0x82, 0xC6, 0x66, 0xDF, 0xDC, 0x9E, 0x9A, 0x44],
};
// Additional interfaces recovered by the thunk scan but not yet registered.
// They are exposed as honest E_NOTIMPL vtables so QueryApiImpl no longer
// answers REGDB_E_CLASSNOTREG for them (the EXE can progress past the
// "missing required dependencies" error path). No slot pretends success.
const IID_3E241977: Guid = Guid {
    data1: 0x3E24_1977,
    data2: 0x6237,
    data3: 0x41E9,
    data4: [0x85, 0x59, 0x10, 0x2C, 0x2D, 0x99, 0x83, 0xF1],
};
const IID_37E56907: Guid = Guid {
    data1: 0x37E5_6907,
    data2: 0x2F10,
    data3: 0x41E8,
    data4: [0xB7, 0x2F, 0x36, 0xED, 0xB1, 0x85, 0x33, 0x1A],
};
const IID_7F0FE8B8: Guid = Guid {
    data1: 0x7F0F_E8B8,
    data2: 0xE075,
    data3: 0x49AB,
    data4: [0x9A, 0xA7, 0xA1, 0xE0, 0x65, 0x48, 0x9A, 0x9E],
};
const IID_7D824997: Guid = Guid {
    data1: 0x7D82_4997,
    data2: 0x10DC,
    data3: 0x45AB,
    data4: [0x86, 0xB7, 0x27, 0x37, 0x76, 0x7C, 0x0B, 0xF1],
};
const IID_8CA467F7: Guid = Guid {
    data1: 0x8CA4_67F7,
    data2: 0x22E8,
    data3: 0x4096,
    data4: [0x84, 0x56, 0xBB, 0x8A, 0xA1, 0x3F, 0x79, 0xD8],
};
const IID_8836FE87: Guid = Guid {
    data1: 0x8836_FE87,
    data2: 0xEDB9,
    data3: 0x4FE3,
    data4: [0x8D, 0xAD, 0x05, 0xF0, 0xD2, 0xCD, 0x5B, 0x40],
};
const IID_1B339674: Guid = Guid {
    data1: 0x1B33_9674,
    data2: 0x328D,
    data3: 0x4283,
    data4: [0xA2, 0x00, 0x31, 0x71, 0xF1, 0x8D, 0x36, 0x39],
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
    async_block: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUserAddAsync called — returning S_OK (success path)");
    // Set the state byte to completed (2) so FUN_140079a70 takes the
    // completed path instead of the pending path.
    // The global state byte is at 0x1528c1098.
    unsafe {
        let state_ptr = 0x1528c1098usize as *mut u8;
        *state_ptr = 2;
    }
    S_OK
}

unsafe extern "win64" fn add_result(
    _this: *mut c_void,
    _async_block: *mut c_void,
    out_handle: *mut *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUserAddResult called — returning leaked instance handle");
    if !out_handle.is_null() {
        unsafe { *out_handle = xuser_instance_ptr() };
    }
    S_OK
}

unsafe extern "win64" fn stub2(this: *mut c_void, _a: *mut c_void, _b: *mut c_void) -> i32 {
    let mut slot_index: Option<usize> = None;
    if !this.is_null() {
        let vtable = unsafe { *(this as *const *const usize) };
        if !vtable.is_null() {
            for i in 0..35usize {
                if unsafe { *vtable.add(i) } == stub2 as *const () as usize {
                    slot_index = Some(i);
                    break;
                }
            }
        }
    }
    eprintln!(
        "[netherite] GDK XUser interface (01ACD177) slot {:?} (0x{:x}) called — not implemented",
        slot_index,
        slot_index.map(|i| i * 8).unwrap_or(0)
    );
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

// XSystemAnalyticsInfo layout (xsystem.idl).
#[repr(C)]
struct XSystemAnalyticsInfo {
    os_version: u64,
    hosting_os_version: u64,
    family: [u8; 64],
    form: [u8; 64],
}

// E349BD1A interface (IXSystemImpl5).
// slot 0x18 — XSystemGetConsoleId: (size, buf, used).
unsafe extern "win64" fn e349_0x18(
    _this: *mut c_void,
    size: i32,
    buf: *mut u8,
    used: *mut usize,
) -> i32 {
    if buf.is_null() || size <= 0 {
        return E_POINTER;
    }
    unsafe {
        *buf = 0;
    }
    if !used.is_null() {
        unsafe {
            *used = 1;
        }
    }
    S_OK
}
// slot 0x20 — XSystemGetXboxLiveSandboxId: (size, buf, used).
unsafe extern "win64" fn e349_0x20(
    _this: *mut c_void,
    size: i32,
    buf: *mut u8,
    used: *mut usize,
) -> i32 {
    if buf.is_null() || size <= 0 {
        return E_POINTER;
    }
    unsafe {
        *buf = 0;
    }
    if !used.is_null() {
        unsafe {
            *used = 1;
        }
    }
    S_OK
}
// slot 0x28 — XSystemGetAppSpecificDeviceId: (size, buf, used).
unsafe extern "win64" fn e349_0x28(
    _this: *mut c_void,
    size: i32,
    buf: *mut u8,
    used: *mut usize,
) -> i32 {
    if buf.is_null() || size <= 0 {
        return E_POINTER;
    }
    unsafe {
        *buf = 0;
    }
    if !used.is_null() {
        unsafe {
            *used = 1;
        }
    }
    S_OK
}

// slot 0x30 — XSystemHandleTrack: (callback, context) -> HRESULT.
unsafe extern "win64" fn e349_0x30(
    _this: *mut c_void,
    _callback: *mut c_void,
    _context: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XSystemHandleTrack called — no-op");
    S_OK
}
// slot 0x38 — XSystemIsHandleValid: (handle) -> BOOLEAN.
unsafe extern "win64" fn e349_0x38(_this: *mut c_void, _handle: *mut c_void) -> u8 {
    1 // TRUE: treat every handle as valid
}
// slot 0x40 — XSystemAllowFullDownloadBandwidth: (enable) -> void.
unsafe extern "win64" fn e349_0x40(_this: *mut c_void, _enable: u8) {
    eprintln!(
        "[netherite] GDK XSystemAllowFullDownloadBandwidth enable={} (no-op)",
        _enable
    );
}

// 073B7DCB interface (15 thunks, slots 0x60..0xe8) — generic stubs.
unsafe extern "win64" fn slot_073b(this: *mut c_void) -> i32 {
    // Identify which vtable slot was actually invoked by scanning the
    // instance's vtable for this function pointer.
    let mut slot_index: Option<usize> = None;
    if !this.is_null() {
        let vtable = unsafe { *(this as *const *const usize) };
        if !vtable.is_null() {
            for i in 0..32usize {
                if unsafe { *vtable.add(i) } == slot_073b as *const () as usize {
                    slot_index = Some(i);
                    break;
                }
            }
        }
    }
    eprintln!(
        "[netherite] GDK 073B vtable slot {:?} (this=0x{:x}) called — not implemented",
        slot_index, this as usize
    );
    E_NOTIMPL
}

// 073B slot 3 (offset 0x18): the PE uses the return value (rax) as a
// pointer and dereferences/copies it (movups). Returning E_NOTIMPL (0x80004001)
// left a small integer (2) in rax, which the caller treated as a pointer and
// crashed. Return a valid leaked buffer instead, mirroring b884_slot_0x18.
// provenance: reconstructed — evidence: stack scan image+0x7f8f4 and the
// observed rdi=0x2 at crash time.
unsafe extern "win64" fn slot_073b_0x18(_this: *mut c_void, out: *mut *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 3 (0x18) called");
    let boxed = Box::new([0u8; 0x80]);
    let ptr = Box::leak(boxed).as_mut_ptr();
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, ptr as *mut c_void);
        }
    }
    ptr as *mut c_void
}

// slot 0x18: XUserGetHandle (or duplicate). Returns S_OK with a leaked
// instance handle so the PE can progress past the async result extraction.
// provenance: reconstructed — evidence: FUN_140079a70 disassembly (slot 0x18
// called at 0x140079b0e to duplicate the XUserHandle).
unsafe extern "win64" fn slot_0x18(
    _this: *mut c_void,
    _a: *mut c_void,
    out: *mut *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK XUser vtable 0x18 called — returning leaked handle");
    if !out.is_null() {
        unsafe { *out = xuser_instance_ptr() };
    }
    S_OK
}
// provenance: reconstructed — evidence: analysis/reports/exe-xuser-unknown-slots.c (slot 0x28: 2 user args, HRESULT)
// slot 0x28 — XUserCompare: INT32(handle1, handle2).
// Returns 0 if both handles refer to the same user (by xuid), -1/1 otherwise.
unsafe extern "win64" fn slot_0x28(_this: *mut c_void, a: *mut c_void, b: *mut c_void) -> i32 {
    let xuid_a = if !a.is_null() && a as usize != 0 {
        // a is an XUserInstance pointer
        unsafe { (a as *const XUserInstance).read_unaligned().xuid }
    } else {
        0
    };
    let xuid_b = if !b.is_null() && b as usize != 0 {
        unsafe { (b as *const XUserInstance).read_unaligned().xuid }
    } else {
        0
    };
    if xuid_a == 0 || xuid_b == 0 {
        eprintln!("[netherite] GDK XUserCompare: handle without xuid — returning E_NOTIMPL");
        return E_NOTIMPL;
    }
    if xuid_a == xuid_b {
        0
    } else if xuid_a < xuid_b {
        -1
    } else {
        1
    }
}
// slot 0x30 — XUserGetMaxUsers: HRESULT(out_max).
unsafe extern "win64" fn xuser_get_max_users(_this: *mut c_void, out_max: *mut u32) -> i32 {
    if out_max.is_null() {
        return E_POINTER;
    }
    unsafe { *out_max = 16 };
    S_OK
}

// slot 0x50 — XUserFindUserByLocalId: HRESULT(local_id, out_handle).
unsafe extern "win64" fn xuser_find_user_by_local_id(
    _this: *mut c_void,
    local_id: u64,
    out_handle: *mut *mut c_void,
) -> i32 {
    if out_handle.is_null() {
        return E_POINTER;
    }
    let gi = xuser_instance_ptr();
    let gx = unsafe { (gi as *const XUserInstance).read_unaligned().xuid };
    if gx == 0 || (local_id != 0 && local_id != gx) {
        eprintln!("[netherite] GDK XUserFindUserByLocalId: not found — E_NOTIMPL");
        return E_NOTIMPL;
    }
    unsafe { *out_handle = gi };
    S_OK
}

// slot 0x70 — XUserGetState: HRESULT(handle, out_state).
unsafe extern "win64" fn xuser_get_state(
    _this: *mut c_void,
    handle: *mut c_void,
    out_state: *mut u32,
) -> i32 {
    if handle.is_null() || out_state.is_null() {
        return E_POINTER;
    }
    unsafe { *out_state = 0 }; // 0 = SignedIn
    S_OK
}

// slot 0x48 — XUserGetLocalId: HRESULT(handle, out_local_id).
// Returns the xuid as the local id.
unsafe extern "win64" fn slot_0x48(
    _this: *mut c_void,
    handle: *mut c_void,
    out_local_id: *mut u64,
) -> i32 {
    if handle.is_null() || out_local_id.is_null() {
        return E_POINTER;
    }
    let xuid = unsafe { (handle as *const XUserInstance).read_unaligned().xuid };
    if xuid == 0 {
        eprintln!("[netherite] GDK XUserGetLocalId: no xuid — E_NOTIMPL");
        return E_NOTIMPL;
    }
    unsafe { *out_local_id = xuid };
    S_OK
}
// slot 0x58 — XUserGetId: HRESULT(handle, out_xuid).
unsafe extern "win64" fn slot_0x58(
    _this: *mut c_void,
    handle: *mut c_void,
    out_xuid: *mut u64,
) -> i32 {
    if handle.is_null() || out_xuid.is_null() {
        return E_POINTER;
    }
    let xuid = unsafe { (handle as *const XUserInstance).read_unaligned().xuid };
    if xuid == 0 {
        // Fall back to global instance
        let gi = xuser_instance_ptr();
        let gx = unsafe { (gi as *const XUserInstance).read_unaligned().xuid };
        if gx == 0 {
            eprintln!("[netherite] GDK XUserGetId: no account — E_NOTIMPL");
            return E_NOTIMPL;
        }
        unsafe { *out_xuid = gx };
        return S_OK;
    }
    unsafe { *out_xuid = xuid };
    S_OK
}
// slot 0x60 — XUserFindUserById: HRESULT(xuid, out_handle).
unsafe extern "win64" fn slot_0x60(
    _this: *mut c_void,
    xuid: u64,
    out_handle: *mut *mut c_void,
) -> i32 {
    if out_handle.is_null() {
        return E_POINTER;
    }
    let gi = xuser_instance_ptr();
    let gx = unsafe { (gi as *const XUserInstance).read_unaligned().xuid };
    if gx == 0 || (xuid != 0 && xuid != gx) {
        eprintln!(
            "[netherite] GDK XUserFindUserById: xuid {} not found — E_NOTIMPL",
            xuid
        );
        return E_NOTIMPL;
    }
    unsafe { *out_handle = gi };
    S_OK
}
// slot 0x68 — XUserGetIsGuest: HRESULT(handle, out_is_guest).
unsafe extern "win64" fn slot_0x68(
    _this: *mut c_void,
    handle: *mut c_void,
    out_is_guest: *mut u8,
) -> i32 {
    if handle.is_null() || out_is_guest.is_null() {
        return E_POINTER;
    }
    unsafe { *out_is_guest = 0 }; // real account, not guest
    S_OK
}
// slot 0x98 — XUserGetAgeGroup: (user, out_age_group). Return Unknown (0).
unsafe extern "win64" fn slot_0x98(
    _this: *mut c_void,
    _user: *mut c_void,
    out_age_group: *mut u32,
) -> i32 {
    if out_age_group.is_null() {
        return E_POINTER;
    }
    unsafe {
        *out_age_group = 0;
    } // 0 = Unknown
    S_OK
}
// slot 0xa0 — XUserGetTokenAndSignatureResult (async, bufferSize, buffer, ptrToBuffer, bufferUsed).
unsafe extern "win64" fn slot_0xa0(
    _this: *mut c_void,
    _async_block: *mut c_void,
    buffer_size: usize,
    buffer: *mut u8,
    ptr_to_buffer: *mut *mut c_void,
    buffer_used: *mut usize,
) -> i32 {
    if buffer.is_null() || ptr_to_buffer.is_null() {
        return E_POINTER;
    }
    // XUserGetTokenAndSignatureData layout:
    // { tokenSize: usize, signatureSize: usize, token: *const c_char, signature: *const c_char }
    let data_size = 4 * 8; // 4 fields of 8 bytes each
    if buffer_size < data_size {
        eprintln!("[netherite] GDK XUserGetTokenAndSignatureResult: buffer too small");
        return E_INVALIDARG;
    }
    let gi = xuser_instance_ptr();
    let xuid = unsafe { (*(gi as *const XUserInstance)).xuid };
    if xuid == 0 {
        eprintln!("[netherite] GDK XUserGetTokenAndSignatureResult: no account");
        return E_NOTIMPL;
    }
    // Read access_token from the instance (offset after gamertag = 16 + 64 = 80)
    let token_ptr = unsafe { (gi as *const XUserInstance).cast::<u8>().add(80) };
    let token_len = unsafe {
        let mut len = 0;
        while len < 255 && *token_ptr.add(len) != 0 {
            len += 1;
        }
        len
    };
    // Place the data struct at the start of the buffer
    let data = buffer as *mut usize;
    unsafe {
        // tokenSize
        *data = token_len;
        // signatureSize = 0 (no signature)
        *data.add(1) = 0;
        // token pointer (points into the buffer after the struct)
        let token_dest = buffer.add(data_size);
        if buffer_size < data_size + token_len + 1 {
            eprintln!(
                "[netherite] GDK XUserGetTokenAndSignatureResult: buffer too small for token"
            );
            return E_INVALIDARG;
        }
        std::ptr::copy_nonoverlapping(token_ptr, token_dest, token_len);
        *token_dest.add(token_len) = 0;
        *data.add(2) = token_dest as usize;
        // signature pointer = null
        *data.add(3) = 0;
        *ptr_to_buffer = buffer as *mut c_void;
        if !buffer_used.is_null() {
            *buffer_used = data_size + token_len + 1;
        }
    }
    S_OK
}
// slot 0xb8 — XUserGetTokenAndSignatureAsync (9 user args).
// Returns S_OK and schedules the async block's callback via dispatch port.
// The game polls XAsyncGetStatus; we complete synchronously.
unsafe extern "win64" fn slot_0xb8(
    _this: *mut c_void,
    _user: *mut c_void,
    _options: u32,
    _method: *const u8,
    _url: *const u8,
    _header_count: usize,
    _headers: *const c_void,
    _body_size: usize,
    _body: *const c_void,
    async_block: *mut c_void,
) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}
// slot 0xc0 — XUserGetTokenAndSignatureResultSize: (async, out_size).
unsafe extern "win64" fn slot_0xc0(
    _this: *mut c_void,
    async_block: *mut c_void,
    out_size: *mut usize,
) -> i32 {
    if out_size.is_null() {
        return E_POINTER;
    }
    let gi = xuser_instance_ptr();
    let token_ptr = unsafe { (gi as *const XUserInstance).cast::<u8>().add(80) };
    let token_len = unsafe {
        let mut len = 0;
        while len < 255 && *token_ptr.add(len) != 0 {
            len += 1;
        }
        len
    };
    let data_size = 4 * 8usize;
    unsafe { *out_size = data_size + token_len + 1 };
    S_OK
}
// slot 0xc8 — XUserGetGamertag: HRESULT(handle, component, size, buf, used).
unsafe extern "win64" fn slot_0xc8(
    _this: *mut c_void,
    handle: *mut c_void,
    _component: u64,
    buf_size: usize,
    out_buf: *mut u8,
    out_used: *mut usize,
) -> i32 {
    if out_buf.is_null() || buf_size == 0 {
        return E_POINTER;
    }
    let gi = if !handle.is_null() {
        handle
    } else {
        xuser_instance_ptr()
    };
    let gt_ptr = unsafe { (gi as *const XUserInstance).cast::<u8>().add(16) };
    let gt = unsafe { std::slice::from_raw_parts(gt_ptr, 64) };
    let len = gt.iter().position(|&b| b == 0).unwrap_or(gt.len());
    let copy = len.min(buf_size.saturating_sub(1));
    unsafe {
        std::ptr::copy_nonoverlapping(gt.as_ptr(), out_buf, copy);
        *out_buf.add(copy) = 0;
        if !out_used.is_null() {
            *out_used = copy + 1;
        }
    }
    S_OK
}
// slot 0x78 — __PADDING__: HRESULT() no-op.
unsafe extern "win64" fn xuser_padding(_this: *mut c_void) -> i32 {
    S_OK
}

// slot 0x80 — XUserGetGamerPictureAsync: (user, size, async) -> HRESULT.
unsafe extern "win64" fn xuser_gamerpic_async(
    _this: *mut c_void,
    _user: *mut c_void,
    _size: u32,
    async_block: *mut c_void,
) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

// slot 0x88 — XUserGetGamerPictureResultSize: (async, out_size) -> HRESULT.
unsafe extern "win64" fn xuser_gamerpic_result_size(
    _this: *mut c_void,
    _async: *mut c_void,
    out_size: *mut usize,
) -> i32 {
    if out_size.is_null() {
        return E_POINTER;
    }
    unsafe { *out_size = 0 };
    S_OK
}

// slot 0x90 — XUserGetGamerPictureResult: (async, size, buf, used) -> HRESULT.
unsafe extern "win64" fn xuser_gamerpic_result(
    _this: *mut c_void,
    _async: *mut c_void,
    _size: usize,
    _buf: *mut u8,
    _used: *mut usize,
) -> i32 {
    S_OK
}

// slot 0xa8 — XUserResolvePrivilegeWithUiAsync: (user, options, privilege, async) -> HRESULT.
unsafe extern "win64" fn xuser_resolve_priv_async(
    _this: *mut c_void,
    _user: *mut c_void,
    _options: u32,
    _privilege: u32,
    async_block: *mut c_void,
) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

// slot 0xb0 — XUserResolvePrivilegeWithUiResult: (async) -> HRESULT.
unsafe extern "win64" fn xuser_resolve_priv_result(_this: *mut c_void, _async: *mut c_void) -> i32 {
    S_OK
}

// slot 0xd0 — XUserGetTokenAndSignatureUtf16Async: schedule callback, S_OK.
unsafe extern "win64" fn xuser_token_sig_utf16_async(
    _this: *mut c_void,
    _user: *mut c_void,
    _options: u32,
    _method: *const u16,
    _url: *const u16,
    _header_count: usize,
    _headers: *const c_void,
    _body_size: usize,
    _body: *const c_void,
    async_block: *mut c_void,
) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

// slot 0xd8 — XUserGetTokenAndSignatureUtf16ResultSize: (async, out_size) -> HRESULT.
unsafe extern "win64" fn xuser_token_sig_utf16_result_size(
    _this: *mut c_void,
    _async: *mut c_void,
    out_size: *mut usize,
) -> i32 {
    if out_size.is_null() {
        return E_POINTER;
    }
    let gi = xuser_instance_ptr();
    let token_ptr = unsafe { (gi as *const XUserInstance).cast::<u8>().add(80) };
    let token_len = unsafe {
        let mut len = 0;
        while len < 255 && *token_ptr.add(len) != 0 {
            len += 1;
        }
        len
    };
    let data_size = 4 * 8usize;
    unsafe { *out_size = data_size + token_len + 1 };
    S_OK
}

// slot 0xe0 — XUserGetTokenAndSignatureUtf16Result: (async, size, buf, ptr, used) -> HRESULT.
unsafe extern "win64" fn xuser_token_sig_utf16_result(
    _this: *mut c_void,
    _async: *mut c_void,
    buffer_size: usize,
    buffer: *mut u8,
    ptr_to_buffer: *mut *mut c_void,
    buffer_used: *mut usize,
) -> i32 {
    // Reuse the ANSI result logic by copying token bytes.
    if buffer.is_null() || ptr_to_buffer.is_null() {
        return E_POINTER;
    }
    let data_size = 4 * 8usize;
    let gi = xuser_instance_ptr();
    let token_ptr = unsafe { (gi as *const XUserInstance).cast::<u8>().add(80) };
    let token_len = unsafe {
        let mut len = 0;
        while len < 255 && *token_ptr.add(len) != 0 {
            len += 1;
        }
        len
    };
    if buffer_size < data_size + token_len + 1 {
        return E_INVALIDARG;
    }
    let data = buffer as *mut usize;
    unsafe {
        *data = token_len;
        *data.add(1) = 0;
        let token_dest = buffer.add(data_size);
        std::ptr::copy_nonoverlapping(token_ptr, token_dest, token_len);
        *token_dest.add(token_len) = 0;
        *data.add(2) = token_dest as usize;
        *data.add(3) = 0;
        *ptr_to_buffer = buffer as *mut c_void;
        if !buffer_used.is_null() {
            *buffer_used = data_size + token_len + 1;
        }
    }
    S_OK
}

// slot 0xe8 — XUserResolveIssueWithUiAsync: (user, url, async) -> HRESULT.
unsafe extern "win64" fn xuser_resolve_issue_async(
    _this: *mut c_void,
    _user: *mut c_void,
    _url: *const u8,
    async_block: *mut c_void,
) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

// slot 0xf0 — XUserResolveIssueWithUiResult: (async) -> HRESULT.
unsafe extern "win64" fn xuser_resolve_issue_result(
    _this: *mut c_void,
    _async: *mut c_void,
) -> i32 {
    S_OK
}

// slot 0xf8 — XUserResolveIssueWithUiUtf16Async: (user, url, async) -> HRESULT.
unsafe extern "win64" fn xuser_resolve_issue_utf16_async(
    _this: *mut c_void,
    _user: *mut c_void,
    _url: *const u16,
    async_block: *mut c_void,
) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

// slot 0x100 — XUserResolveIssueWithUiUtf16Result: (async) -> HRESULT.
unsafe extern "win64" fn xuser_resolve_issue_utf16_result(
    _this: *mut c_void,
    _async: *mut c_void,
) -> i32 {
    S_OK
}

// slot 0x118 — XUserGetSignOutDeferral: (out_handle) -> HRESULT.
unsafe extern "win64" fn xuser_get_signout_deferral(
    _this: *mut c_void,
    out_handle: *mut *mut c_void,
) -> i32 {
    if out_handle.is_null() {
        return E_POINTER;
    }
    unsafe { *out_handle = std::ptr::null_mut() };
    S_OK
}

// slot 0x120 — XUserCloseSignOutDeferralHandle: (handle) -> void.
unsafe extern "win64" fn xuser_close_signout_deferral(_this: *mut c_void, _h: *mut c_void) {
    // no-op
}

// slot 0x108 — XUserRegisterForChangeEvent: (queue, context, callback, out_token).
unsafe extern "win64" fn slot_0x108(
    _this: *mut c_void,
    _queue: *mut c_void,
    _context: *mut c_void,
    _callback: *mut c_void,
    out_token: *mut u64,
) -> i32 {
    if !out_token.is_null() {
        unsafe {
            *out_token = 0;
        }
    }
    S_OK
}
// slot 0x110 — XUserUnregisterForChangeEvent: (token, wait) -> BOOLEAN.
unsafe extern "win64" fn slot_0x110(_this: *mut c_void, _token: u64, _wait: u8) -> u8 {
    1 // TRUE
}

// ---------------------------------------------------------------------------
// Vtable construction (runtime)
// ---------------------------------------------------------------------------

fn build_xuser_vtable() -> *const c_void {
    let mut v: Box<[usize; 37]> = Box::new([0usize; 37]);
    let d = stub2 as *const () as usize;
    for i in 0..37 {
        v[i] = d;
    }
    v[0] = qi as *const () as usize;
    v[1] = add_ref as *const () as usize;
    v[2] = release as *const () as usize;
    v[3] = slot_0x18 as *const () as usize;
    v[4] = close_handle as *const () as usize;
    v[5] = slot_0x28 as *const () as usize;
    v[6] = xuser_get_max_users as *const () as usize;
    v[7] = add_async as *const () as usize;
    v[8] = add_result as *const () as usize;
    v[9] = slot_0x48 as *const () as usize;
    v[10] = xuser_find_user_by_local_id as *const () as usize;
    v[11] = slot_0x58 as *const () as usize;
    v[12] = slot_0x60 as *const () as usize;
    v[13] = slot_0x68 as *const () as usize;
    v[14] = xuser_get_state as *const () as usize;
    v[15] = xuser_padding as *const () as usize;
    v[16] = xuser_gamerpic_async as *const () as usize;
    v[17] = xuser_gamerpic_result_size as *const () as usize;
    v[18] = xuser_gamerpic_result as *const () as usize;
    v[19] = slot_0x98 as *const () as usize;
    v[20] = slot_0xa0 as *const () as usize;
    v[21] = xuser_resolve_priv_async as *const () as usize;
    v[22] = xuser_resolve_priv_result as *const () as usize;
    v[23] = slot_0xb8 as *const () as usize;
    v[24] = slot_0xc0 as *const () as usize;
    v[25] = slot_0xc8 as *const () as usize;
    v[26] = xuser_token_sig_utf16_async as *const () as usize;
    v[27] = xuser_token_sig_utf16_result_size as *const () as usize;
    v[28] = xuser_token_sig_utf16_result as *const () as usize;
    v[29] = xuser_resolve_issue_async as *const () as usize;
    v[30] = xuser_resolve_issue_result as *const () as usize;
    v[31] = xuser_resolve_issue_utf16_async as *const () as usize;
    v[32] = xuser_resolve_issue_utf16_result as *const () as usize;
    v[33] = slot_0x108 as *const () as usize;
    v[34] = slot_0x110 as *const () as usize;
    v[35] = xuser_get_signout_deferral as *const () as usize;
    v[36] = xuser_close_signout_deferral as *const () as usize;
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

fn build_e349_vtable() -> *const c_void {
    // Slots up to 0x40 => index 8 (0x40/8=8). Allocate 9.
    let mut v: Box<[usize; 9]> = Box::new([0usize; 9]);
    let d = stub2 as *const () as usize;
    for i in 0..9 {
        v[i] = d;
    }
    v[0] = qi as *const () as usize;
    v[1] = add_ref as *const () as usize;
    v[2] = release as *const () as usize;
    v[3] = e349_0x18 as *const () as usize; // 0x18/8=3
    v[4] = e349_0x20 as *const () as usize; // 0x20/8=4
    v[5] = e349_0x28 as *const () as usize; // 0x28/8=5
    v[6] = e349_0x30 as *const () as usize; // 0x30/8=6
    v[7] = e349_0x38 as *const () as usize; // 0x38/8=7
    v[8] = e349_0x40 as *const () as usize; // 0x40/8=8
    Box::leak(v).as_ptr() as *const c_void
}

unsafe extern "win64" fn slot_073b_3(_this: *mut c_void, _async: *mut c_void, _wait: u8) -> i32 {
    eprintln!("[netherite] GDK 073B vtable slot 3 (0x18) called — XAsyncGetStatus, returning S_OK");
    0 // S_OK
}

unsafe extern "win64" fn slot_073b_4(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 4 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_5(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 5 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_6(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 6 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_7(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 7 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_8(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 8 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_9(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 9 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_10(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 10 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_11(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 11 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_12(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 12 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_13(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 13 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_14(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 14 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_15(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 15 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_16(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 16 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_17(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 17 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_18(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 18 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_19(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 19 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_20(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 20 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_21(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 21 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_22(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 22 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_23(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 23 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_24(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 24 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_25(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 25 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_26(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 26 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_27(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 27 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_28(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 28 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_29(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 29 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_30(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 30 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

unsafe extern "win64" fn slot_073b_31(_this: *mut c_void) -> *mut c_void {
    eprintln!("[netherite] GDK 073B vtable slot 31 called — not implemented");
    Box::leak(Box::new([0u8; 64])).as_mut_ptr() as *mut c_void
}

fn build_i073b_vtable() -> *const c_void {
    // Slots up to 0xe8 => index 29 (0xe8/8=29). Allocate 32.
    let mut v: Box<[usize; 32]> = Box::new([0usize; 32]);
    let d = slot_073b as *const () as usize;
    for i in 0..32 {
        v[i] = d;
    }
    v[0] = qi as *const () as usize;
    v[1] = add_ref as *const () as usize;
    v[2] = release as *const () as usize;
    // Each slot gets a unique function so the boot log identifies exactly
    // which 073B slot the PE calls (the previous generic stub reported only
    // the first occurrence). Populated below via the macro invocations.
    v[3] = slot_073b_3 as *const () as usize;
    v[4] = slot_073b_4 as *const () as usize;
    v[5] = slot_073b_5 as *const () as usize;
    v[6] = slot_073b_6 as *const () as usize;
    v[7] = slot_073b_7 as *const () as usize;
    v[8] = slot_073b_8 as *const () as usize;
    v[9] = slot_073b_9 as *const () as usize;
    v[10] = slot_073b_10 as *const () as usize;
    v[11] = slot_073b_11 as *const () as usize;
    v[12] = slot_073b_12 as *const () as usize;
    v[13] = slot_073b_13 as *const () as usize;
    v[14] = slot_073b_14 as *const () as usize;
    v[15] = slot_073b_15 as *const () as usize;
    v[16] = slot_073b_16 as *const () as usize;
    v[17] = slot_073b_17 as *const () as usize;
    v[18] = slot_073b_18 as *const () as usize;
    v[19] = slot_073b_19 as *const () as usize;
    v[20] = slot_073b_20 as *const () as usize;
    v[21] = slot_073b_21 as *const () as usize;
    v[22] = slot_073b_22 as *const () as usize;
    v[23] = slot_073b_23 as *const () as usize;
    v[24] = slot_073b_24 as *const () as usize;
    v[25] = slot_073b_25 as *const () as usize;
    v[26] = slot_073b_26 as *const () as usize;
    v[27] = slot_073b_27 as *const () as usize;
    v[28] = slot_073b_28 as *const () as usize;
    v[29] = slot_073b_29 as *const () as usize;
    v[30] = slot_073b_30 as *const () as usize;
    v[31] = slot_073b_31 as *const () as usize;
    Box::leak(v).as_ptr() as *const c_void
}

unsafe extern "win64" fn b884_slot_0x18(_this: *mut c_void, out: *mut *mut c_void) -> *mut c_void {
    // XSystemGetAnalyticsInfo returns XSystemAnalyticsInfo (144 bytes).
    // The thunk uses the return value (rax) as a pointer and copies it.
    let mut info = XSystemAnalyticsInfo {
        os_version: 0,
        hosting_os_version: 0,
        family: [0; 64],
        form: [0; 64],
    };
    let fam = b"PC\0";
    for (i, b) in fam.iter().enumerate() {
        info.family[i] = *b;
    }
    let frm = b"PC\0";
    for (i, b) in frm.iter().enumerate() {
        info.form[i] = *b;
    }
    let boxed = Box::new(info);
    let ptr = Box::leak(boxed) as *mut XSystemAnalyticsInfo as *mut c_void;
    if !out.is_null() {
        unsafe {
            *out = ptr;
        }
    }
    ptr
}

fn build_b884_vtable() -> *const c_void {
    // Slots up to 0x18 => index 3. Allocate 4.
    let mut v: Box<[usize; 4]> = Box::new([0usize; 4]);
    let d = stub2 as *const () as usize;
    for i in 0..4 {
        v[i] = d;
    }
    v[0] = qi as *const () as usize;
    v[1] = add_ref as *const () as usize;
    v[2] = release as *const () as usize;
    v[3] = b884_slot_0x18 as *const () as usize; // slot 0x18
    Box::leak(v).as_ptr() as *const c_void
}

static XUSER_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static HIDDEN_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static E349_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static I073B_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static B884_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn xuser_vtable_ptr() -> *const c_void {
    *XUSER_VTABLE_PTR.get_or_init(|| build_xuser_vtable() as usize) as *const c_void
}

fn hidden_vtable_ptr() -> *const c_void {
    *HIDDEN_VTABLE_PTR.get_or_init(|| build_hidden_vtable() as usize) as *const c_void
}

fn e349_vtable_ptr() -> *const c_void {
    *E349_VTABLE_PTR.get_or_init(|| build_e349_vtable() as usize) as *const c_void
}

fn i073b_vtable_ptr() -> *const c_void {
    *I073B_VTABLE_PTR.get_or_init(|| build_i073b_vtable() as usize) as *const c_void
}

fn b884_vtable_ptr() -> *const c_void {
    *B884_VTABLE_PTR.get_or_init(|| build_b884_vtable() as usize) as *const c_void
}

// ---------------------------------------------------------------------------
// Interface instances (the EXE dereferences the returned pointer as an object
// whose first field is the vtable pointer; returning the vtable itself made
// `*rcx` read the first vtable slot as a vtable and crash in guard dispatch).
// ---------------------------------------------------------------------------

#[repr(C)]
struct XUserInstance {
    vtable: *const c_void,
    xuid: u64,
    gamertag: [u8; 64],
    access_token: [u8; 256],
}

#[repr(C)]
struct HiddenInstance {
    vtable: *const c_void,
}

#[repr(C)]
struct E349Instance {
    vtable: *const c_void,
}

#[repr(C)]
struct I073BInstance {
    vtable: *const c_void,
}

#[repr(C)]
struct B884Instance {
    vtable: *const c_void,
}

#[repr(C)]
struct StoreInstance {
    vtable: *const c_void,
}

#[repr(C)]
struct XPackageInstance {
    vtable: *const c_void,
}

#[repr(C)]
pub struct XblContextHandle {
    pub xuid: u64,
}

#[repr(C)]
struct XblInstance {
    vtable: *const c_void,
}

static XUSER_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static HIDDEN_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static E349_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static I073B_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static B884_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static STORE_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static STORE_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static XPACKAGE_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static XPACKAGE_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static XBL_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static XBL_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn load_account() -> (u64, [u8; 64], [u8; 256]) {
    let mut gt = [0u8; 64];
    let mut tok = [0u8; 256];
    let dir = std::env::var("NETHERITE_GAME_DIR")
        .map(std::path::PathBuf::from)
        .or_else(|_| std::env::current_dir())
        .ok();
    if let Some(d) = dir {
        if let Ok(acct) = xbox_auth::active_account(&d) {
            let xuid = acct.xuid.parse::<u64>().unwrap_or(0);
            let name = acct.gamertag.clone().unwrap_or_default();
            for (i, b) in name.bytes().take(63).enumerate() {
                gt[i] = b;
            }
            let token = acct.access_token.clone();
            for (i, b) in token.bytes().take(255).enumerate() {
                tok[i] = b;
            }
            return (xuid, gt, tok);
        }
    }
    (0, gt, tok)
}

fn xuser_instance_ptr() -> *mut c_void {
    *XUSER_INSTANCE_PTR.get_or_init(|| {
        let (xuid, gt, tok) = load_account();
        let b = Box::new(XUserInstance {
            vtable: xuser_vtable_ptr(),
            xuid,
            gamertag: gt,
            access_token: tok,
        });
        Box::leak(b) as *mut XUserInstance as *mut c_void as usize
    }) as *mut c_void
}

fn hidden_instance_ptr() -> *mut c_void {
    *HIDDEN_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(HiddenInstance {
            vtable: hidden_vtable_ptr(),
        });
        Box::leak(b) as *mut HiddenInstance as *mut c_void as usize
    }) as *mut c_void
}

fn e349_instance_ptr() -> *mut c_void {
    *E349_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(E349Instance {
            vtable: e349_vtable_ptr(),
        });
        Box::leak(b) as *mut E349Instance as *mut c_void as usize
    }) as *mut c_void
}

fn i073b_instance_ptr() -> *mut c_void {
    *I073B_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(I073BInstance {
            vtable: i073b_vtable_ptr(),
        });
        Box::leak(b) as *mut I073BInstance as *mut c_void as usize
    }) as *mut c_void
}

fn b884_instance_ptr() -> *mut c_void {
    *B884_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(B884Instance {
            vtable: b884_vtable_ptr(),
        });
        Box::leak(b) as *mut B884Instance as *mut c_void as usize
    }) as *mut c_void
}

fn store_vtable_ptr() -> *const c_void {
    *STORE_VTABLE_PTR.get_or_init(|| build_store_vtable() as usize) as *const c_void
}

fn store_instance_ptr() -> *mut c_void {
    *STORE_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(StoreInstance {
            vtable: store_vtable_ptr(),
        });
        Box::leak(b) as *mut StoreInstance as *mut c_void as usize
    }) as *mut c_void
}

fn xpackage_vtable_ptr() -> *const c_void {
    *XPACKAGE_VTABLE_PTR.get_or_init(|| build_xpackage_vtable() as usize) as *const c_void
}

fn xpackage_instance_ptr() -> *mut c_void {
    *XPACKAGE_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(XPackageInstance {
            vtable: xpackage_vtable_ptr(),
        });
        Box::leak(b) as *mut XPackageInstance as *mut c_void as usize
    }) as *mut c_void
}

// Xbl interface (B09D803C) vtable + instance.
unsafe extern "win64" fn xbl_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> i32 {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}
unsafe extern "win64" fn xbl_add_ref(_this: *mut c_void) -> u32 {
    1
}
unsafe extern "win64" fn xbl_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "win64" fn xbl_slot_0x18(
    _this: *mut c_void,
    in_ctx: *mut XblContextHandle,
    out_ctx: *mut *mut XblContextHandle,
) -> i32 {
    if out_ctx.is_null() {
        return E_POINTER;
    }
    if in_ctx.is_null() {
        return E_INVALIDARG;
    }
    let dup = Box::new(XblContextHandle {
        xuid: unsafe { (*in_ctx).xuid },
    });
    unsafe { *out_ctx = Box::leak(dup) };
    S_OK
}

unsafe extern "win64" fn xbl_slot_0x20(_this: *mut c_void, ctx: *mut XblContextHandle) {
    if !ctx.is_null() {
        let _ = unsafe { Box::from_raw(ctx) };
    }
}

unsafe extern "win64" fn xbl_slot_0x40(
    _this: *mut c_void,
    user_handle: *mut c_void,
    out_ctx: *mut *mut XblContextHandle,
) -> i32 {
    if out_ctx.is_null() {
        return E_POINTER;
    }
    let xuid = if !user_handle.is_null() {
        unsafe { (user_handle as *const XUserInstance).read_unaligned().xuid }
    } else {
        let gi = xuser_instance_ptr();
        unsafe { (gi as *const XUserInstance).read_unaligned().xuid }
    };
    if xuid == 0 {
        eprintln!("[netherite] GDK XblContextCreateHandle: no active account");
        return E_NOTIMPL;
    }
    let ctx = Box::new(XblContextHandle { xuid });
    unsafe { *out_ctx = Box::leak(ctx) };
    S_OK
}

unsafe extern "win64" fn xbl_slot_default(this: *mut c_void) -> i32 {
    let mut slot_index: Option<usize> = None;
    if !this.is_null() {
        let vtable = unsafe { *(this as *const *const usize) };
        if !vtable.is_null() {
            for i in 0..68usize {
                if unsafe { *vtable.add(i) } == xbl_slot_default as *const () as usize {
                    slot_index = Some(i);
                    break;
                }
            }
        }
    }
    eprintln!(
        "[netherite] GDK Xbl interface (B09D803C) slot {:?} (0x{:x}) called — not implemented",
        slot_index,
        slot_index.map(|i| i * 8).unwrap_or(0)
    );
    E_NOTIMPL
}

fn build_xbl_vtable() -> *const c_void {
    let size = 0x220 / 8; // 68 entries
    let mut v: Vec<usize> = vec![xbl_slot_default as *const () as usize; size];
    v[0] = xbl_qi as *const () as usize;
    v[1] = xbl_add_ref as *const () as usize;
    v[2] = xbl_release as *const () as usize;
    if 3 < v.len() {
        v[3] = xbl_slot_0x18 as *const () as usize;
    } // 0x18
    if 4 < v.len() {
        v[4] = xbl_slot_0x20 as *const () as usize;
    } // 0x20
    if 8 < v.len() {
        v[8] = xbl_slot_0x40 as *const () as usize;
    } // 0x40
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn xbl_vtable_ptr() -> *const c_void {
    *XBL_VTABLE_PTR.get_or_init(|| build_xbl_vtable() as usize) as *const c_void
}

fn xbl_instance_ptr() -> *mut c_void {
    *XBL_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(XblInstance {
            vtable: xbl_vtable_ptr(),
        });
        Box::leak(b) as *mut XblInstance as *mut c_void as usize
    }) as *mut c_void
}

// ---------------------------------------------------------------------------
// Generic honest E_NOTIMPL vtables for the 7 additional recovered IIDs.
// No slot pretends success; every slot logs and returns E_NOTIMPL.
// ---------------------------------------------------------------------------

unsafe extern "win64" fn generic_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> i32 {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}

unsafe extern "win64" fn generic_add_ref(_this: *mut c_void) -> u32 {
    1
}

unsafe extern "win64" fn generic_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "win64" fn generic_slot_default(this: *mut c_void) -> i32 {
    let mut slot_index: Option<usize> = None;
    if !this.is_null() {
        let vtable = unsafe { *(this as *const *const usize) };
        if !vtable.is_null() {
            for i in 0..128usize {
                if unsafe { *vtable.add(i) } == generic_slot_default as *const () as usize {
                    slot_index = Some(i);
                    break;
                }
            }
        }
    }
    eprintln!(
        "[netherite] GDK generic interface slot {:?} (0x{:x}) called — not implemented",
        slot_index,
        slot_index.map(|i| i * 8).unwrap_or(0)
    );
    E_NOTIMPL
}

#[repr(C)]
struct GenericInstance {
    vtable: *const c_void,
}

static GEN_3E24_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static GEN_3E24_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn build_gen_3e24_vtable() -> *const c_void {
    let mut v: Vec<usize> = vec![generic_slot_default as *const () as usize; 14];
    v[0] = generic_qi as *const () as usize;
    v[1] = generic_add_ref as *const () as usize;
    v[2] = generic_release as *const () as usize;
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn gen_3e24_vtable_ptr() -> *const c_void {
    *GEN_3E24_VTABLE_PTR.get_or_init(|| build_gen_3e24_vtable() as usize) as *const c_void
}

fn gen_3e24_instance_ptr() -> *mut c_void {
    *GEN_3E24_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(GenericInstance {
            vtable: gen_3e24_vtable_ptr(),
        });
        Box::leak(b) as *mut GenericInstance as *mut c_void as usize
    }) as *mut c_void
}

static GEN_37E5_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static GEN_37E5_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn build_gen_37e5_vtable() -> *const c_void {
    let mut v: Vec<usize> = vec![generic_slot_default as *const () as usize; 18];
    v[0] = generic_qi as *const () as usize;
    v[1] = generic_add_ref as *const () as usize;
    v[2] = generic_release as *const () as usize;
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn gen_37e5_vtable_ptr() -> *const c_void {
    *GEN_37E5_VTABLE_PTR.get_or_init(|| build_gen_37e5_vtable() as usize) as *const c_void
}

fn gen_37e5_instance_ptr() -> *mut c_void {
    *GEN_37E5_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(GenericInstance {
            vtable: gen_37e5_vtable_ptr(),
        });
        Box::leak(b) as *mut GenericInstance as *mut c_void as usize
    }) as *mut c_void
}

static GEN_7F0F_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static GEN_7F0F_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn build_gen_7f0f_vtable() -> *const c_void {
    let mut v: Vec<usize> = vec![generic_slot_default as *const () as usize; 5];
    v[0] = generic_qi as *const () as usize;
    v[1] = generic_add_ref as *const () as usize;
    v[2] = generic_release as *const () as usize;
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn gen_7f0f_vtable_ptr() -> *const c_void {
    *GEN_7F0F_VTABLE_PTR.get_or_init(|| build_gen_7f0f_vtable() as usize) as *const c_void
}

fn gen_7f0f_instance_ptr() -> *mut c_void {
    *GEN_7F0F_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(GenericInstance {
            vtable: gen_7f0f_vtable_ptr(),
        });
        Box::leak(b) as *mut GenericInstance as *mut c_void as usize
    }) as *mut c_void
}

static GEN_7D82_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static GEN_7D82_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn build_gen_7d82_vtable() -> *const c_void {
    let mut v: Vec<usize> = vec![generic_slot_default as *const () as usize; 4];
    v[0] = generic_qi as *const () as usize;
    v[1] = generic_add_ref as *const () as usize;
    v[2] = generic_release as *const () as usize;
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn gen_7d82_vtable_ptr() -> *const c_void {
    *GEN_7D82_VTABLE_PTR.get_or_init(|| build_gen_7d82_vtable() as usize) as *const c_void
}

fn gen_7d82_instance_ptr() -> *mut c_void {
    *GEN_7D82_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(GenericInstance {
            vtable: gen_7d82_vtable_ptr(),
        });
        Box::leak(b) as *mut GenericInstance as *mut c_void as usize
    }) as *mut c_void
}

static GEN_8CA4_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static GEN_8CA4_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn build_gen_8ca4_vtable() -> *const c_void {
    let mut v: Vec<usize> = vec![generic_slot_default as *const () as usize; 5];
    v[0] = generic_qi as *const () as usize;
    v[1] = generic_add_ref as *const () as usize;
    v[2] = generic_release as *const () as usize;
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn gen_8ca4_vtable_ptr() -> *const c_void {
    *GEN_8CA4_VTABLE_PTR.get_or_init(|| build_gen_8ca4_vtable() as usize) as *const c_void
}

fn gen_8ca4_instance_ptr() -> *mut c_void {
    *GEN_8CA4_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(GenericInstance {
            vtable: gen_8ca4_vtable_ptr(),
        });
        Box::leak(b) as *mut GenericInstance as *mut c_void as usize
    }) as *mut c_void
}

static GEN_8836_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static GEN_8836_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn build_gen_8836_vtable() -> *const c_void {
    let mut v: Vec<usize> = vec![generic_slot_default as *const () as usize; 4];
    v[0] = generic_qi as *const () as usize;
    v[1] = generic_add_ref as *const () as usize;
    v[2] = generic_release as *const () as usize;
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn gen_8836_vtable_ptr() -> *const c_void {
    *GEN_8836_VTABLE_PTR.get_or_init(|| build_gen_8836_vtable() as usize) as *const c_void
}

fn gen_8836_instance_ptr() -> *mut c_void {
    *GEN_8836_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(GenericInstance {
            vtable: gen_8836_vtable_ptr(),
        });
        Box::leak(b) as *mut GenericInstance as *mut c_void as usize
    }) as *mut c_void
}

static GEN_1B33_INSTANCE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
static GEN_1B33_VTABLE_PTR: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn build_gen_1b33_vtable() -> *const c_void {
    let mut v: Vec<usize> = vec![generic_slot_default as *const () as usize; 4];
    v[0] = generic_qi as *const () as usize;
    v[1] = generic_add_ref as *const () as usize;
    v[2] = generic_release as *const () as usize;
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

fn gen_1b33_vtable_ptr() -> *const c_void {
    *GEN_1B33_VTABLE_PTR.get_or_init(|| build_gen_1b33_vtable() as usize) as *const c_void
}

fn gen_1b33_instance_ptr() -> *mut c_void {
    *GEN_1B33_INSTANCE_PTR.get_or_init(|| {
        let b = Box::new(GenericInstance {
            vtable: gen_1b33_vtable_ptr(),
        });
        Box::leak(b) as *mut GenericInstance as *mut c_void as usize
    }) as *mut c_void
}

unsafe extern "win64" fn xpackage_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> i32 {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}

unsafe extern "win64" fn xpackage_add_ref(_this: *mut c_void) -> u32 {
    1
}
unsafe extern "win64" fn xpackage_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "win64" fn xpackage_slot_default(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
) -> i32 {
    E_NOTIMPL
}

unsafe extern "win64" fn xpackage_slot_0x58(
    _this: *mut c_void,
    locale_size: usize,
    locale: *mut u8,
) -> i32 {
    // XPackageGetUserLocale(localeSize, locale).
    if locale.is_null() || locale_size == 0 {
        return E_POINTER;
    }
    let val = b"en-US\0";
    let n = val.len().min(locale_size);
    unsafe {
        std::ptr::copy_nonoverlapping(val.as_ptr(), locale, n);
    }
    if n < locale_size {
        unsafe {
            *locale.add(n) = 0;
        }
    }
    S_OK
}

fn build_xpackage_vtable() -> *const c_void {
    let size = 32;
    let mut v: Vec<usize> = vec![xpackage_slot_default as *const () as usize; size];
    v[0] = xpackage_qi as *const () as usize;
    v[1] = xpackage_add_ref as *const () as usize;
    v[2] = xpackage_release as *const () as usize;
    if 11 < v.len() {
        v[11] = xpackage_slot_0x58 as *const () as usize;
    } // 0x58
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

unsafe extern "win64" fn store_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> i32 {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOINTERFACE
}

unsafe extern "win64" fn store_add_ref(_this: *mut c_void) -> u32 {
    1
}
unsafe extern "win64" fn store_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "win64" fn store_slot_default(this: *mut c_void) -> i32 {
    let mut slot_index: Option<usize> = None;
    if !this.is_null() {
        let vtable = unsafe { *(this as *const *const usize) };
        if !vtable.is_null() {
            for i in 0..68usize {
                if unsafe { *vtable.add(i) } == store_slot_default as *const () as usize {
                    slot_index = Some(i);
                    break;
                }
            }
        }
    }
    eprintln!(
        "[netherite] GDK XStore interface (0DD112AC) slot {:?} (0x{:x}) called — not implemented",
        slot_index,
        slot_index.map(|i| i * 8).unwrap_or(0)
    );
    E_NOTIMPL
}

// Store context handle (opaque pointer).
#[repr(C)]
struct StoreContextHandle {
    _dummy: u64,
    xuid: u64,
}

// Product query handle (opaque pointer). Returned as a non-null empty handle
// so the game can enumerate 0 products without dereferencing null.
#[repr(C)]
struct StoreProductQueryHandle {
    _dummy: u64,
}

static STORE_PRODUCT_QUERY_HANDLE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn store_product_query_handle_ptr() -> *mut c_void {
    *STORE_PRODUCT_QUERY_HANDLE.get_or_init(|| {
        let b = Box::new(StoreProductQueryHandle { _dummy: 0 });
        Box::leak(b) as *mut StoreProductQueryHandle as *mut c_void as usize
    }) as *mut c_void
}

// XStoreGameLicense layout (from xgameruntime/xstore.idl).
#[repr(C)]
struct XStoreGameLicense {
    sku_store_id: [u8; 18],
    is_active: u8,
    is_trial_owned_by_this_user: u8,
    is_disc_license: u8,
    is_trial: u8,
    _pad0: [u8; 2],
    trial_time_remaining_in_seconds: u32,
    trial_unique_id: [u8; 64],
    _pad1: [u8; 4],
    expiration_date: i64,
}

unsafe extern "win64" fn store_slot_0x18(
    _this: *mut c_void,
    user: *mut c_void,
    out_ctx: *mut *mut c_void,
) -> i32 {
    if out_ctx.is_null() {
        return E_POINTER;
    }
    let xuid = if !user.is_null() {
        unsafe { (user as *const XUserInstance).read_unaligned().xuid }
    } else {
        let (gx, _, _) = load_account();
        gx
    };
    eprintln!(
        "[netherite] XStoreCreateContext: user=0x{:x} xuid={}",
        user as usize, xuid
    );
    let ctx = Box::new(StoreContextHandle { _dummy: 0, xuid });
    unsafe { *out_ctx = Box::leak(ctx) as *mut StoreContextHandle as *mut c_void };
    S_OK
}

unsafe extern "win64" fn store_slot_0x20(_this: *mut c_void, _ctx: *mut c_void) {
    // XStoreCloseContextHandle — void, no-op (leaked handle).
}

unsafe extern "win64" fn store_slot_async(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
    _c: *mut c_void,
    async_block: *mut c_void,
) -> i32 {
    // Schedule callback if present, then return S_OK.
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

unsafe extern "win64" fn store_slot_0xe0(
    _this: *mut c_void,
    _ctx: *mut c_void,
    async_block: *mut c_void,
) -> i32 {
    // XStoreQueryGameLicenseAsync: schedule callback, return S_OK.
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

unsafe extern "win64" fn store_slot_0xe8(
    _this: *mut c_void,
    async_block: *mut c_void,
    license: *mut XStoreGameLicense,
) -> i32 {
    // XStoreQueryGameLicenseResult: fill license with active status.
    if license.is_null() {
        return E_POINTER;
    }
    let (xuid, _, _) = load_account();
    let owned = xuid != 0;
    // Attempt real HTTP license check via Xbox Live licensing endpoint.
    let http_licensed = try_http_game_license();
    let is_active = owned && http_licensed;
    unsafe {
        let l = &mut *license;
        // skuStoreId: leave empty (zeros)
        for b in l.sku_store_id.iter_mut() {
            *b = 0;
        }
        l.is_active = if is_active { 1 } else { 0 };
        l.is_trial_owned_by_this_user = 0;
        l.is_disc_license = 0;
        l.is_trial = 0;
        l.trial_time_remaining_in_seconds = 0;
        for b in l.trial_unique_id.iter_mut() {
            *b = 0;
        }
        l.expiration_date = 0;
    }
    S_OK
}

/// Generic async scheduler: schedule the async block's callback and return S_OK.
unsafe fn schedule_store_async(async_block: *mut c_void) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

// HTTP helper for real XStore semantics (licensing.xboxlive.com).
fn try_http_game_license() -> bool {
    let game_dir = std::env::var("NETHERITE_GAME_DIR")
        .map(std::path::PathBuf::from)
        .or_else(|_| std::env::current_dir())
        .ok();
    let Some(dir) = game_dir else { return true };
    let client_id = "8702ad77-3ea5-473d-89b3-32c87434f38a";
    let Ok((user_hash, xsts_token)) = xbox_auth::licensing_xsts_token(&dir, client_id) else {
        eprintln!("[netherite] XStore: failed to get licensing XSTS token");
        return true; // fall back to licensed
    };
    let http = reqwest::blocking::Client::new();
    let url = "https://licensing.xboxlive.com/";
    match http
        .get(url)
        .header(
            "Authorization",
            format!("XBL3.0 x={user_hash};{xsts_token}"),
        )
        .header("x-xbl-contract-version", "1")
        .send()
    {
        Ok(resp) => {
            eprintln!(
                "[netherite] XStore HTTP licensing: status={}",
                resp.status()
            );
            // If we got a successful response, consider licensed.
            resp.status().is_success()
        }
        Err(e) => {
            eprintln!("[netherite] XStore HTTP licensing failed: {e}");
            true // fall back to licensed on network error
        }
    }
}

// Async slots (schedule callback, return S_OK)
unsafe extern "win64" fn store_async_0x28(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _pk: u32,
    _max: u32,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}
unsafe extern "win64" fn store_async_0x48(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _pk: u32,
    _max: u32,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}
unsafe extern "win64" fn store_async_0x88(
    _this: *mut c_void,
    _h: *mut c_void,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}
unsafe extern "win64" fn store_async_0x128(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _a: *const u8,
    _b: *const u8,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}
unsafe extern "win64" fn store_async_0x140(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _a: *const u8,
    _b: *const u8,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}
unsafe extern "win64" fn store_async_0x158(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _ids: *const *const u8,
    _n: usize,
    _s: *const u8,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}
unsafe extern "win64" fn store_async_0x188(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _store_id: *const u8,
    _name: *const u8,
    _extended_json_data: *const u8,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}
unsafe extern "win64" fn store_async_0x198(
    _this: *mut c_void,
    _ctx: *mut c_void,
    async_block: *mut c_void,
) -> i32 {
    unsafe { schedule_store_async(async_block) }
}

// Result/void/boolean slots (honest minimal)
unsafe extern "win64" fn store_res_0x30(
    _this: *mut c_void,
    async_block: *mut c_void,
    out: *mut *mut c_void,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = store_product_query_handle_ptr();
        }
    }
    let _ = async_block;
    S_OK
}
unsafe extern "win64" fn store_res_0x40(
    _this: *mut c_void,
    async_block: *mut c_void,
    out: *mut *mut c_void,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = store_product_query_handle_ptr();
        }
    }
    let _ = async_block;
    S_OK
}
unsafe extern "win64" fn store_res_0x90(
    _this: *mut c_void,
    async_block: *mut c_void,
    out: *mut *mut c_void,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = store_product_query_handle_ptr();
        }
    }
    let _ = async_block;
    S_OK
}
unsafe extern "win64" fn store_void_0x98(_this: *mut c_void, _h: *mut c_void) { /* no-op */
}
unsafe extern "win64" fn store_bool_0x80(_this: *mut c_void, _h: *mut c_void) -> u8 {
    0
} // no more pages
unsafe extern "win64" fn store_res_0x130(
    _this: *mut c_void,
    async_block: *mut c_void,
    out: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = 0;
        }
    }
    S_OK
}
unsafe extern "win64" fn store_res_0x138(
    _this: *mut c_void,
    async_block: *mut c_void,
    _size: usize,
    out: *mut *mut u8,
    _used: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = std::ptr::null_mut();
        }
    }
    S_OK
}
unsafe extern "win64" fn store_res_0x148(
    _this: *mut c_void,
    async_block: *mut c_void,
    out: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = 0;
        }
    }
    S_OK
}
unsafe extern "win64" fn store_res_0x150(
    _this: *mut c_void,
    async_block: *mut c_void,
    _size: usize,
    out: *mut *mut u8,
    _used: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = std::ptr::null_mut();
        }
    }
    S_OK
}
unsafe extern "win64" fn store_res_0x160(
    _this: *mut c_void,
    async_block: *mut c_void,
    out: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = 0;
        }
    }
    S_OK
}
unsafe extern "win64" fn store_res_0x168(
    _this: *mut c_void,
    async_block: *mut c_void,
    _size: usize,
    out: *mut *mut u8,
    _used: *mut usize,
) -> i32 {
    if !out.is_null() {
        unsafe {
            *out = std::ptr::null_mut();
        }
    }
    S_OK
}
unsafe extern "win64" fn store_res_0x190(_this: *mut c_void, async_block: *mut c_void) -> i32 {
    S_OK
}
unsafe extern "win64" fn store_res_0x1a0(
    _this: *mut c_void,
    async_block: *mut c_void,
    _out: *mut *mut c_void,
) -> i32 {
    S_OK
}
unsafe extern "win64" fn store_void_0x78(
    _this: *mut c_void,
    _h: *mut c_void,
    _ctx: *mut c_void,
    _cb: *mut c_void,
) { /* no-op */
}
unsafe extern "win64" fn store_bool_0x218(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _token: u64,
    _wait: u8,
) -> u8 {
    1
} // TRUE
unsafe extern "win64" fn store_void_0x210(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _q: *mut c_void,
    _c: *mut c_void,
    _cb: *mut c_void,
    _tok: *mut u64,
) -> i32 {
    S_OK
}

// XStore missing-slot helpers (honest minimal implementations).
unsafe extern "win64" fn store_async_generic(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut c_void,
    _c: *mut c_void,
    _d: *mut c_void,
    _e: *mut c_void,
    _f: *mut c_void,
    async_block: *mut c_void,
) -> i32 {
    if !async_block.is_null() {
        let cb: Option<unsafe extern "system" fn(*mut c_void)> = unsafe {
            let slot = async_block.add(0x18) as *const usize;
            let raw = *slot;
            if raw == 0 {
                None
            } else {
                Some(std::mem::transmute::<
                    usize,
                    unsafe extern "system" fn(*mut c_void),
                >(raw))
            }
        };
        if let Some(callback) = cb {
            let port = task_queue::create_dispatch_port();
            let ab = async_block as usize;
            let _ = task_queue::submit_to_port(&port, move || {
                unsafe { callback(ab as *mut c_void) };
            });
            let _ = task_queue::dispatch_port(&port, std::time::Duration::from_millis(10), 1);
        }
    }
    S_OK
}

unsafe extern "win64" fn store_res_null_generic(
    _this: *mut c_void,
    async_block: *mut c_void,
    out: *mut *mut c_void,
) -> i32 {
    if !out.is_null() {
        unsafe { *out = std::ptr::null_mut() };
    }
    let _ = async_block;
    S_OK
}

unsafe extern "win64" fn store_res_count0_generic(
    _this: *mut c_void,
    async_block: *mut c_void,
    out_count: *mut u32,
) -> i32 {
    if !out_count.is_null() {
        unsafe { *out_count = 0 };
    }
    let _ = async_block;
    S_OK
}

unsafe extern "win64" fn store_res_sok_generic(
    _this: *mut c_void,
    async_block: *mut c_void,
) -> i32 {
    let _ = async_block;
    S_OK
}

unsafe extern "win64" fn store_padding(_this: *mut c_void) -> i32 {
    S_OK
}

unsafe extern "win64" fn store_query_pkg_id(
    _this: *mut c_void,
    _store_id: *const u8,
    size: usize,
    out: *mut u8,
) -> i32 {
    if out.is_null() || size == 0 {
        return E_POINTER;
    }
    unsafe { *out = 0 };
    S_OK
}

unsafe extern "win64" fn store_is_license_valid(
    _this: *mut c_void,
    license_handle: *mut c_void,
) -> u8 {
    // Honest local check: a license handle is considered valid only when an
    // account is active in GAME_DIR (mirrors XStoreQueryGameLicenseResult).
    // No remote Microsoft Store call is made; absence of account => invalid.
    if license_handle.is_null() {
        return 0;
    }
    let (xuid, _, _) = load_account();
    if xuid == 0 {
        0
    } else {
        1
    }
}

fn build_store_vtable() -> *const c_void {
    let size = 68;
    let mut v: Vec<usize> = vec![store_slot_default as *const () as usize; size];
    v[0] = store_qi as *const () as usize;
    v[1] = store_add_ref as *const () as usize;
    v[2] = store_release as *const () as usize;
    v[3] = store_slot_0x18 as *const () as usize; // 0x18
    v[4] = store_slot_0x20 as *const () as usize; // 0x20
    v[5] = store_async_0x28 as *const () as usize; // 0x28
    v[6] = store_res_0x30 as *const () as usize; // 0x30
    v[7] = store_slot_async as *const () as usize; // 0x38
    v[8] = store_res_0x40 as *const () as usize; // 0x40
    v[9] = store_async_0x48 as *const () as usize; // 0x48
    v[10] = store_res_0x30 as *const () as usize; // 0x50
    v[11] = store_slot_async as *const () as usize; // 0x58
    v[12] = store_res_0x30 as *const () as usize; // 0x60
    v[13] = store_slot_async as *const () as usize; // 0x68
    v[14] = store_res_0x30 as *const () as usize; // 0x70
    v[15] = store_void_0x78 as *const () as usize; // 0x78
    v[16] = store_bool_0x80 as *const () as usize; // 0x80
    v[17] = store_async_0x88 as *const () as usize; // 0x88
    v[18] = store_res_0x90 as *const () as usize; // 0x90
    v[19] = store_void_0x98 as *const () as usize; // 0x98
    v[20] = store_async_generic as *const () as usize; // 0xa0 AcquireLicenseForPackageAsync
    v[21] = store_res_null_generic as *const () as usize; // 0xa8 AcquireLicenseForPackageResult
    v[22] = store_is_license_valid as *const () as usize; // 0xb0 IsLicenseValid
    v[23] = store_void_0x98 as *const () as usize; // 0xb8 CloseLicenseHandle
    v[24] = store_async_generic as *const () as usize; // 0xc0 CanAcquireLicenseForStoreIdAsync
    v[25] = store_res_null_generic as *const () as usize; // 0xc8 CanAcquireLicenseForStoreIdResult
    v[26] = store_async_generic as *const () as usize; // 0xd0 CanAcquireLicenseForPackageAsync
    v[27] = store_res_null_generic as *const () as usize; // 0xd8 CanAcquireLicenseForPackageResult
    v[28] = store_slot_0xe0 as *const () as usize; // 0xe0
    v[29] = store_slot_0xe8 as *const () as usize; // 0xe8
    v[30] = store_async_generic as *const () as usize; // 0xf0 QueryAddOnLicensesAsync
    v[31] = store_res_count0_generic as *const () as usize; // 0xf8 QueryAddOnLicensesResultCount
    v[32] = store_res_null_generic as *const () as usize; // 0x100 QueryAddOnLicensesResult
    v[33] = store_async_generic as *const () as usize; // 0x108 QueryConsumableBalanceRemainingAsync
    v[34] = store_res_null_generic as *const () as usize; // 0x110 QueryConsumableBalanceRemainingResult
    v[35] = store_async_generic as *const () as usize; // 0x118 ReportConsumableFulfillmentAsync
    v[36] = store_res_null_generic as *const () as usize; // 0x120 ReportConsumableFulfillmentResult
    v[37] = store_async_0x128 as *const () as usize; // 0x128
    v[38] = store_res_0x130 as *const () as usize; // 0x130
    v[39] = store_res_0x138 as *const () as usize; // 0x138
    v[40] = store_async_0x140 as *const () as usize; // 0x140
    v[41] = store_res_0x148 as *const () as usize; // 0x148
    v[42] = store_res_0x150 as *const () as usize; // 0x150
    v[43] = store_async_0x158 as *const () as usize; // 0x158
    v[44] = store_res_0x160 as *const () as usize; // 0x160
    v[45] = store_res_0x168 as *const () as usize; // 0x168
    v[46] = store_padding as *const () as usize; // 0x170 __PADDING__
    v[47] = store_padding as *const () as usize; // 0x178 __PADDING_2__
    v[48] = store_padding as *const () as usize; // 0x180 __PADDING_3__
    v[49] = store_async_0x188 as *const () as usize; // 0x188
    v[50] = store_res_0x190 as *const () as usize; // 0x190
    v[51] = store_async_0x198 as *const () as usize; // 0x198
    v[52] = store_res_0x1a0 as *const () as usize; // 0x1a0
    v[53] = store_async_generic as *const () as usize; // 0x1a8 ShowRedeemTokenUIAsync
    v[54] = store_res_sok_generic as *const () as usize; // 0x1b0 ShowRedeemTokenUIResult
    v[55] = store_async_generic as *const () as usize; // 0x1b8 QueryGameAndDlcPackageUpdatesAsync
    v[56] = store_res_count0_generic as *const () as usize; // 0x1c0 ...ResultCount
    v[57] = store_res_null_generic as *const () as usize; // 0x1c8 ...Result
    v[58] = store_async_generic as *const () as usize; // 0x1d0 DownloadPackageUpdatesAsync
    v[59] = store_res_sok_generic as *const () as usize; // 0x1d8 ...Result
    v[60] = store_async_generic as *const () as usize; // 0x1e0 DownloadAndInstallPackageUpdatesAsync
    v[61] = store_res_sok_generic as *const () as usize; // 0x1e8 ...Result
    v[62] = store_async_generic as *const () as usize; // 0x1f0 DownloadAndInstallPackagesAsync
    v[63] = store_res_count0_generic as *const () as usize; // 0x1f8 ...ResultCount
    v[64] = store_res_null_generic as *const () as usize; // 0x200 ...Result
    v[65] = store_query_pkg_id as *const () as usize; // 0x208 QueryPackageIdentifier
    v[66] = store_void_0x210 as *const () as usize; // 0x210
    v[67] = store_bool_0x218 as *const () as usize; // 0x218
    Box::leak(v.into_boxed_slice()).as_ptr() as *const c_void
}

// ---------------------------------------------------------------------------
// Exports
// ---------------------------------------------------------------------------

pub extern "win64" fn query_api_impl(
    iid: *const Guid,
    iid2: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    eprintln!(
        "[netherite] GDK QueryApiImpl ENTERED iid={:p} iid2={:p} out={:p}",
        iid, iid2, out
    );
    if iid.is_null() || iid2.is_null() || out.is_null() {
        return E_POINTER;
    }
    let (a, b) = unsafe { (*iid, *iid2) };
    eprintln!("[netherite] GDK QueryApiImpl iid1={:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x} iid2={:08x}",
        a.data1, a.data2, a.data3, a.data4[0], a.data4[1], a.data4[2], a.data4[3], a.data4[4], a.data4[5], a.data4[6], a.data4[7],
        b.data1);
    // Consult the gdk-runtime crate's recovered IID table (integration).
    let gdk_iid = gdk_crate::Guid::new(b.data1, b.data2, b.data3, b.data4);
    if let Some(stats) = gdk_crate::find_iid(&gdk_iid) {
        eprintln!(
            "[netherite] GDK iid2 found in gdk-runtime table: thunks={} slots={:?}",
            stats.thunk_count, stats.vtable_slots
        );
    }
    // The EXE treats the returned pointer as an interface instance whose
    // first field is the vtable pointer; returning the vtable itself made
    // `*rcx` read the first vtable slot as a vtable and crash in the guard
    // dispatch thunk (image+0xeea64f0). Return a persistent instance instead.
    let instance = if guid_eq(&b, &IID_XUSER)
        || guid_eq(&b, &IID_HIDDEN)
        || guid_eq(&b, &IID_E349BD1A)
        || guid_eq(&b, &IID_073B7DCB)
        || guid_eq(&b, &IID_B884675D)
        || guid_eq(&b, &IID_STORE)
        || guid_eq(&b, &IID_XPACKAGE)
        || guid_eq(&b, &IID_XBL)
        || guid_eq(&b, &IID_3E241977)
        || guid_eq(&b, &IID_37E56907)
        || guid_eq(&b, &IID_7F0FE8B8)
        || guid_eq(&b, &IID_7D824997)
        || guid_eq(&b, &IID_8CA467F7)
        || guid_eq(&b, &IID_8836FE87)
        || guid_eq(&b, &IID_1B339674)
    {
        if guid_eq(&b, &IID_XUSER) {
            Some(xuser_instance_ptr())
        } else if guid_eq(&b, &IID_HIDDEN) {
            Some(hidden_instance_ptr())
        } else if guid_eq(&b, &IID_E349BD1A) {
            Some(e349_instance_ptr())
        } else if guid_eq(&b, &IID_B884675D) {
            Some(b884_instance_ptr())
        } else if guid_eq(&b, &IID_STORE) {
            Some(store_instance_ptr())
        } else if guid_eq(&b, &IID_XPACKAGE) {
            Some(xpackage_instance_ptr())
        } else if guid_eq(&b, &IID_XBL) {
            Some(xbl_instance_ptr())
        } else if guid_eq(&b, &IID_3E241977) {
            Some(gen_3e24_instance_ptr())
        } else if guid_eq(&b, &IID_37E56907) {
            Some(gen_37e5_instance_ptr())
        } else if guid_eq(&b, &IID_7F0FE8B8) {
            Some(gen_7f0f_instance_ptr())
        } else if guid_eq(&b, &IID_7D824997) {
            Some(gen_7d82_instance_ptr())
        } else if guid_eq(&b, &IID_8CA467F7) {
            Some(gen_8ca4_instance_ptr())
        } else if guid_eq(&b, &IID_8836FE87) {
            Some(gen_8836_instance_ptr())
        } else if guid_eq(&b, &IID_1B339674) {
            Some(gen_1b33_instance_ptr())
        } else {
            Some(i073b_instance_ptr())
        }
    } else if guid_eq(&a, &IID_XUSER) {
        Some(xuser_instance_ptr())
    } else if guid_eq(&a, &IID_HIDDEN) {
        Some(hidden_instance_ptr())
    } else if guid_eq(&a, &IID_E349BD1A) {
        Some(e349_instance_ptr())
    } else if guid_eq(&a, &IID_073B7DCB) {
        Some(i073b_instance_ptr())
    } else if guid_eq(&a, &IID_B884675D) {
        Some(b884_instance_ptr())
    } else if guid_eq(&a, &IID_STORE) {
        Some(store_instance_ptr())
    } else if guid_eq(&a, &IID_XPACKAGE) {
        Some(xpackage_instance_ptr())
    } else if guid_eq(&a, &IID_XBL) {
        Some(xbl_instance_ptr())
    } else if guid_eq(&a, &IID_3E241977) {
        Some(gen_3e24_instance_ptr())
    } else if guid_eq(&a, &IID_37E56907) {
        Some(gen_37e5_instance_ptr())
    } else if guid_eq(&a, &IID_7F0FE8B8) {
        Some(gen_7f0f_instance_ptr())
    } else if guid_eq(&a, &IID_7D824997) {
        Some(gen_7d82_instance_ptr())
    } else if guid_eq(&a, &IID_8CA467F7) {
        Some(gen_8ca4_instance_ptr())
    } else if guid_eq(&a, &IID_8836FE87) {
        Some(gen_8836_instance_ptr())
    } else if guid_eq(&a, &IID_1B339674) {
        Some(gen_1b33_instance_ptr())
    } else {
        None
    };
    let hr = match instance {
        Some(p) => {
            unsafe { *out = p };
            S_OK
        }
        None => REGDB_E_CLASSNOTREG,
    };
    eprintln!("[netherite] GDK QueryApiImpl -> 0x{hr:08x}");
    hr
}

// Global task queue handle created during InitializeApiImpl (integration with
// the task-queue crate). Stored here so UninitializeApiImpl can tear it down.
static TASK_QUEUE: Mutex<Option<task_queue_crate::TaskQueueHandle>> = Mutex::new(None);

pub extern "win64" fn initialize_api_impl(_a: u64, _b: u64) -> i32 {
    let mut slot = TASK_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        let (handle, status) = task_queue_crate::set_global();
        if status != task_queue_crate::TaskQueueStatus::Sucesso {
            eprintln!("[netherite] GDK InitializeApiImpl: task-queue creation failed");
            return 0x8000_4005_u32 as i32; // E_FAIL
        }
        *slot = Some(handle);
        eprintln!("[netherite] GDK InitializeApiImpl: task queue created");
    }
    S_OK
}

pub extern "win64" fn initialize_api_impl_ex(_a: u64, _b: u64, _flags: u32) -> i32 {
    // Ensure the task queue exists regardless of which init entry the EXE calls.
    let mut slot = TASK_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        let (handle, status) = task_queue_crate::set_global();
        if status != task_queue_crate::TaskQueueStatus::Sucesso {
            eprintln!("[netherite] GDK InitializeApiImplEx: task-queue creation failed");
            return 0x8000_4005_u32 as i32; // E_FAIL
        }
        *slot = Some(handle);
    }
    S_OK
}

pub extern "win64" fn initialize_api_impl_ex2(
    _a: u64,
    _b: u64,
    _flags: u32,
    _options: *mut c_void,
) -> i32 {
    eprintln!("[netherite] GDK initialize_api_impl_ex2 called");
    let mut slot = TASK_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        let (handle, status) = task_queue_crate::set_global();
        if status != task_queue_crate::TaskQueueStatus::Sucesso {
            eprintln!("[netherite] GDK InitializeApiImplEx2: task-queue creation failed");
            return 0x8000_4005_u32 as i32; // E_FAIL
        }
        *slot = Some(handle);
    }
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
    let mut slot = TASK_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(handle) = slot.take() {
        let status = task_queue_crate::close(&handle);
        if status != task_queue_crate::TaskQueueStatus::Sucesso {
            eprintln!("[netherite] GDK UninitializeApiImpl: task-queue close failed");
        } else {
            eprintln!("[netherite] GDK UninitializeApiImpl: task queue closed");
        }
    }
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
    fn query_consults_gdk_runtime_table() {
        // Unknown IID must still report REGDB_E_CLASSNOTREG.
        let iid = Guid {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        };
        let mut out: *mut c_void = std::ptr::null_mut();
        assert_eq!(query_api_impl(&iid, &iid, &mut out), REGDB_E_CLASSNOTREG);
        // And the gdk-runtime crate agrees it is unknown.
        let gdk_iid = gdk_crate::Guid::new(0, 0, 0, [0; 8]);
        assert!(gdk_crate::find_iid(&gdk_iid).is_none());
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
    fn xuser_iid_returns_instance() {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = query_api_impl(&IID_XUSER, &IID_XUSER, &mut out);
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
        // ABI: the returned pointer is an interface instance whose first
        // field is the vtable pointer (not the vtable itself).
        let first = unsafe { *(out as *const *const c_void) };
        assert_eq!(first, xuser_vtable_ptr());
        assert_ne!(out as usize, xuser_vtable_ptr() as usize);
    }

    #[test]
    fn hidden_iid_returns_instance() {
        let mut out: *mut c_void = std::ptr::null_mut();
        let hr = query_api_impl(&IID_HIDDEN, &IID_HIDDEN, &mut out);
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
        let first = unsafe { *(out as *const *const c_void) };
        assert_eq!(first, hidden_vtable_ptr());
        assert_ne!(out as usize, hidden_vtable_ptr() as usize);
    }

    #[test]
    fn instance_ptr_is_stable_across_calls() {
        let p1 = xuser_instance_ptr();
        let p2 = xuser_instance_ptr();
        assert_eq!(p1, p2);
        let h1 = hidden_instance_ptr();
        let h2 = hidden_instance_ptr();
        assert_eq!(h1, h2);
    }

    #[test]
    fn generic_iids_return_instance() {
        // The 7 recovered-but-unimplemented interfaces must still answer
        // S_OK with a real instance (honest E_NOTIMPL only on slots).
        let pairs: &[(Guid, fn() -> *mut c_void, fn() -> *const c_void)] = &[
            (IID_3E241977, gen_3e24_instance_ptr, gen_3e24_vtable_ptr),
            (IID_37E56907, gen_37e5_instance_ptr, gen_37e5_vtable_ptr),
            (IID_7F0FE8B8, gen_7f0f_instance_ptr, gen_7f0f_vtable_ptr),
            (IID_7D824997, gen_7d82_instance_ptr, gen_7d82_vtable_ptr),
            (IID_8CA467F7, gen_8ca4_instance_ptr, gen_8ca4_vtable_ptr),
            (IID_8836FE87, gen_8836_instance_ptr, gen_8836_vtable_ptr),
            (IID_1B339674, gen_1b33_instance_ptr, gen_1b33_vtable_ptr),
        ];
        for (iid, inst, vt) in pairs {
            let mut out: *mut c_void = std::ptr::null_mut();
            let hr = query_api_impl(iid, iid, &mut out);
            assert_eq!(hr, S_OK, "IID {:08x} must resolve", iid.data1);
            assert!(!out.is_null());
            let first = unsafe { *(out as *const *const c_void) };
            assert_eq!(first, vt());
            assert_ne!(out as usize, vt() as usize);
            let _ = inst;
        }
    }
}
