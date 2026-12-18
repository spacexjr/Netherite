//! Minimal WinRT COM infrastructure for porting.
//!
//! Provides generic IActivationFactory / IInspectable / IUnknown vtables so
//! that `RoGetActivationFactory` can return S_OK instead of REGDB_E_CLASSNOTREG.
//! All methods log and return success; instance creation returns a generic
//! object. This is a placeholder to unblock boot; real class factories will
//! replace it as they are identified.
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

#[repr(C)]
pub struct WinRtObject {
    pub vtbl: *const IActivationFactoryVtbl,
}

static FACTORY_VTBL: IActivationFactoryVtbl = IActivationFactoryVtbl {
    m0: qi_factory,
    m1: addref,
    m2: release,
    m3: get_iids,
    m4: get_runtime_class_name,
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

// Generic instance vtable (IInspectable)
static INSTANCE_VTBL: IInspectableVtbl = IInspectableVtbl {
    m0: qi_instance,
    m1: addref,
    m2: release,
    m3: get_iids,
    m4: get_runtime_class_name,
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

#[repr(C)]
pub struct WinRtInstance {
    pub vtbl: *const IInspectableVtbl,
}

extern "win64" fn qi_factory(this: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> i32 {
    if !iid.is_null() {
        let g = unsafe { &*iid };
        eprintln!("[winrt] Factory QI iid={:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}", g.data1, g.data2, g.data3, g.data4[0], g.data4[1], g.data4[2], g.data4[3], g.data4[4], g.data4[5], g.data4[6], g.data4[7]);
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
        let g = unsafe { &*iid };
        eprintln!("[winrt] Instance QI iid={:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}", g.data1, g.data2, g.data3, g.data4[0], g.data4[1], g.data4[2], g.data4[3], g.data4[4], g.data4[5], g.data4[6], g.data4[7]);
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
    if !count.is_null() {
        unsafe {
            std::ptr::write_unaligned(count, 0);
        }
    }
    if !iids.is_null() {
        unsafe {
            std::ptr::write_unaligned(iids, std::ptr::null_mut());
        }
    }
    0 // S_OK
}

// Static HSTRING for a generic runtime class name.
static CLASS_NAME_WIDE: [u16; 8] = [
    'G' as u16, 'e' as u16, 'n' as u16, 'e' as u16, 'r' as u16, 'i' as u16, 'c' as u16, 0,
];

#[repr(C)]
struct HStringHeader {
    size: u32,
    flags: u32,
    strref: usize,
}

extern "win64" fn get_runtime_class_name(_this: *mut c_void, out: *mut *mut c_void) -> i32 {
    // Build a leaked HSTRING_HEADER pointing at CLASS_NAME_WIDE.
    let hdr = Box::new(HStringHeader {
        size: 7,
        flags: 0,
        strref: CLASS_NAME_WIDE.as_ptr() as usize,
    });
    let ptr = Box::into_raw(hdr) as *mut c_void;
    if !out.is_null() {
        unsafe {
            std::ptr::write_unaligned(out, ptr);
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

extern "win64" fn activate_instance(_this: *mut c_void, out: *mut *mut c_void) -> i32 {
    eprintln!("[winrt] ActivateInstance called");
    let inst = Box::new(WinRtInstance {
        vtbl: &INSTANCE_VTBL,
    });
    let ptr = Box::into_raw(inst) as *mut c_void;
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

/// Create a factory object and return its raw pointer.
pub fn create_factory() -> *mut c_void {
    let obj = Box::new(WinRtObject {
        vtbl: &FACTORY_VTBL,
    });
    Box::into_raw(obj) as *mut c_void
}
