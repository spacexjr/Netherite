//! Minimal WinRT COM infrastructure for porting.
//!
//! Provides generic IActivationFactory / IInspectable / IUnknown vtables so
//! that `RoGetActivationFactory` can return S_OK instead of REGDB_E_CLASSNOTREG.
//! The decoded activatable class id is carried on the factory/instance so
//! `get_runtime_class_name` reports the real name instead of a placeholder.
//!
//! provenance: reimplemented — evidence: api-ms-win-core-winrt export.

use std::ffi::c_void;

// ---- GUID helpers ----

#[repr(C)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

// IUnknown vtable
#[repr(C)]
pub struct IUnknownVtbl {
    pub query_interface: extern "win64" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
    pub add_ref: extern "win64" fn(*mut c_void) -> u32,
    pub release: extern "win64" fn(*mut c_void) -> u32,
}

// IInspectable vtable (IUnknown + 3)
#[repr(C)]
pub struct IInspectableVtbl {
    pub m0: extern "win64" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
    pub m1: extern "win64" fn(*mut c_void) -> u32,
    pub m2: extern "win64" fn(*mut c_void) -> u32,
    pub m3: extern "win64" fn(*mut c_void, *mut u32, *mut *mut Guid) -> i32,
    pub m4: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m5: extern "win64" fn(*mut c_void, *mut i32) -> i32,
    pub m6: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m7: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m8: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m9: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m10: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m11: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m12: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m13: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m14: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m15: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
}

// IActivationFactory vtable (IInspectable + ActivateInstance)
#[repr(C)]
pub struct IActivationFactoryVtbl {
    pub m0: extern "win64" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
    pub m1: extern "win64" fn(*mut c_void) -> u32,
    pub m2: extern "win64" fn(*mut c_void) -> u32,
    pub m3: extern "win64" fn(*mut c_void, *mut u32, *mut *mut Guid) -> i32,
    pub m4: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m5: extern "win64" fn(*mut c_void, *mut i32) -> i32,
    pub m6: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m7: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m8: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m9: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m10: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m11: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m12: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m13: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m14: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
    pub m15: extern "win64" fn(*mut c_void, *mut *mut c_void) -> i32,
}

/// WinRT factory object carrying the decoded activatable class id as an inline
/// HSTRING handle (flags:u32, length:u32, buffer u16[length]).
#[repr(C)]
pub struct WinRtObject {
    pub vtbl: *const IActivationFactoryVtbl,
    pub class_name_hstring: *mut c_void,
}

/// WinRT instance carrying the same class name.
#[repr(C)]
pub struct WinRtInstance {
    pub vtbl: *const IInspectableVtbl,
    pub class_name_hstring: *mut c_void,
}

static FACTORY_VTBL: IActivationFactoryVtbl = IActivationFactoryVtbl {
    m0: qi_factory,
    m1: addref,
    m2: release,
    m3: get_iids,
    m4: get_runtime_class_name_factory,
    m5: get_trust_level,
    m6: activate_instance,
    m7: generic_method,
    m8: generic_method,
    m9: generic_method,
    m10: generic_method,
    m11: generic_method,
    m12: generic_method,
    m13: generic_method,
    m14: generic_method,
    m15: generic_method,
};

static INSTANCE_VTBL: IInspectableVtbl = IInspectableVtbl {
    m0: qi_instance,
    m1: addref,
    m2: release,
    m3: get_iids,
    m4: get_runtime_class_name_instance,
    m5: get_trust_level,
    m6: generic_method,
    m7: generic_method,
    m8: generic_method,
    m9: generic_method,
    m10: generic_method,
    m11: generic_method,
    m12: generic_method,
    m13: generic_method,
    m14: generic_method,
    m15: generic_method,
};

extern "win64" fn qi_factory(this: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> i32 {
    if !iid.is_null() {
        // Avoid dereferencing a potentially invalid iid pointer (crash in
        // qi_factory eprintln). Log only the pointer value.
        eprintln!("[winrt] Factory QI iid_ptr=0x{:x}", iid as usize);
    }
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, this);
        }
    }
    0 // S_OK
}

extern "win64" fn qi_instance(this: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> i32 {
    if !iid.is_null() {
        eprintln!("[winrt] Instance QI iid_ptr=0x{:x}", iid as usize);
    }
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, this);
        }
    }
    0 // S_OK
}

extern "win64" fn addref(_this: *mut c_void) -> u32 {
    1
}

extern "win64" fn release(_this: *mut c_void) -> u32 {
    0
}

extern "win64" fn get_iids(_this: *mut c_void, count: *mut u32, iids: *mut *mut Guid) -> i32 {
    // Range-check the out-pointers before writing: the PE sometimes passes a
    // small integer (e.g. 0x2400001) where a pointer is expected, which would
    // otherwise SIGSEGV. Accept only pointers that fall in plausible writable
    // regions (heap/stack/image data) of this process.
    // provenance: debugging aid — evidence: gdb SIGSEGV in get_iids.
    let count_usize = count as usize;
    let iids_usize = iids as usize;
    let valid_ptr = |p: usize| -> bool {
        if p < 0x10000 {
            return false;
        }
        let in_heap = p >= 0x5000_0000_0000usize && p < 0x8000_0000_0000usize;
        let in_image = p >= 0x1400_00000usize && p < 0x1530_00000usize;
        in_heap || in_image
    };
    if valid_ptr(count_usize) {
        unsafe {
            std::ptr::write_unaligned(count, 0);
        }
    }
    if valid_ptr(iids_usize) {
        unsafe {
            std::ptr::write_unaligned(iids, std::ptr::null_mut());
        }
    }
    0 // S_OK
}

/// Allocate a leaked inline HSTRING (flags:u32, length:u32, buffer u16[length])
/// for the given UTF-16 name. Returns a pointer to the header (the HSTRING
/// handle). An empty name yields a null-ish handle (null pointer).
pub fn make_hstring(name: &str) -> *mut c_void {
    if name.is_empty() {
        return std::ptr::null_mut();
    }
    let units: Vec<u16> = name.encode_utf16().collect();
    let len = units.len();
    let total = 8 + len * 2;
    // Allocate a single contiguous block: header + inline buffer + NUL.
    let mut buf = vec![0u8; total + 2];
    buf[0..4].copy_from_slice(&0u32.to_le_bytes()); // flags
    buf[4..8].copy_from_slice(&(len as u32).to_le_bytes()); // length
    for (i, u) in units.iter().enumerate() {
        let off = 8 + i * 2;
        buf[off..off + 2].copy_from_slice(&u.to_le_bytes());
    }
    let ptr = buf.leak().as_mut_ptr() as *mut c_void;
    ptr
}

fn hstring_to_string(h: *mut c_void) -> String {
    if h.is_null() {
        return String::new();
    }
    let hp = h as usize;
    if hp < 0x1000 || hp >= 0x8000_0000_0000 {
        return String::new();
    }
    // SAFETY: read the HSTRING header. Supports two layouts:
    //   1. Real Windows HSTRING_HEADER: flags(u32)@0, length(u32)@4,
    //      buffer pointer(usize)@8  -> dereference the pointer.
    //   2. Inline (legacy Netherite) layout: flags(u32)@0, length(u32)@4,
    //      buffer u16[length]@8  -> read inline.
    let raw = h as *const u8;
    let length =
        unsafe { u32::from_le_bytes([*raw.add(4), *raw.add(5), *raw.add(6), *raw.add(7)]) };
    if length == 0 || length > 512 {
        return String::new();
    }
    // Always read inline to avoid dereferencing a possibly-invalid buffer
    // pointer (crash at winrt.rs:222/235). provenance: debugging aid.
    let buffer: *const u8 = unsafe { raw.add(8) };
    let mut units = Vec::with_capacity(length as usize);
    for i in 0..length as usize {
        let off = i * 2;
        let u = unsafe { u16::from_le_bytes([*buffer.add(off), *buffer.add(off + 1)]) };
        units.push(u);
    }
    String::from_utf16_lossy(&units)
}

extern "win64" fn get_runtime_class_name_factory(this: *mut c_void, out: *mut *mut c_void) -> i32 {
    let name_hstring = if this.is_null() {
        std::ptr::null_mut()
    } else {
        unsafe { (*(this as *const WinRtObject)).class_name_hstring }
    };
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, name_hstring);
        }
    }
    0 // S_OK
}

extern "win64" fn get_runtime_class_name_instance(this: *mut c_void, out: *mut *mut c_void) -> i32 {
    let name_hstring = if this.is_null() {
        std::ptr::null_mut()
    } else {
        unsafe { (*(this as *const WinRtInstance)).class_name_hstring }
    };
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, name_hstring);
        }
    }
    0 // S_OK
}

extern "win64" fn get_trust_level(_this: *mut c_void, out: *mut i32) -> i32 {
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, 0);
        } // BaseTrust
    }
    0 // S_OK
}

extern "win64" fn activate_instance(this: *mut c_void, out: *mut *mut c_void) -> i32 {
    let class_name_hstring = if this.is_null() {
        std::ptr::null_mut()
    } else {
        unsafe { (*(this as *const WinRtObject)).class_name_hstring }
    };
    eprintln!("[winrt] ActivateInstance called -> S_OK (instance created)");
    let obj = Box::new(WinRtInstance {
        vtbl: &INSTANCE_VTBL,
        class_name_hstring,
    });
    let ptr = Box::leak(obj) as *mut WinRtInstance as *mut c_void;
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, ptr);
        }
    }
    0 // S_OK
}

extern "win64" fn generic_method(_this: *mut c_void, _a1: *mut *mut c_void) -> i32 {
    0 // S_OK
}

/// Create a factory object carrying the decoded activatable class id.
pub fn create_factory(class_name: &str) -> *mut c_void {
    let hstr = make_hstring(class_name);
    eprintln!("[winrt] create_factory class={:?}", class_name);
    let obj = Box::new(WinRtObject {
        vtbl: &FACTORY_VTBL,
        class_name_hstring: hstr,
    });
    Box::into_raw(obj) as *mut c_void
}

/// Create a factory for a known class, applying class-specific handling when
/// identified. Currently all classes share the generic factory, but the name is
/// preserved and logged for future specialization.
pub fn factory_for_class(class_name: &str) -> *mut c_void {
    create_factory(class_name)
}

/// Decode an inline HSTRING handle into a Rust String.
pub fn decode_hstring(h: *mut c_void) -> String {
    hstring_to_string(h)
}
