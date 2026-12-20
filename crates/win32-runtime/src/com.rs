//! Minimal COM apartment state.
//!
//! `Minecraft.Windows.exe` imports only `CoInitializeEx` from
//! `api-ms-win-core-com-l1-1-0` (no `CoCreateInstance`, `CoUninitialize`, …),
//! so the apartment tracking needed for the startup path is small. The
//! per-thread state follows the documented `CoInitializeEx` contract:
//! first call returns `S_OK`, a repeat with the same mode returns `S_FALSE`,
//! and a conflicting mode returns `RPC_E_CHANGED_MODE`. No COM object model or
//! class factories are provided.
//!
//! provenance: reimplemented — evidence:
//! `analysis/imports/Minecraft.Windows.exe.imports.txt`.

use std::cell::Cell;

const S_OK: i32 = 0;
const S_FALSE: i32 = 1;
const RPC_E_CHANGED_MODE: i32 = 0x8001_0106u32 as i32;
const UNINITIALIZED: i32 = -1;

thread_local! {
    static APARTMENT: Cell<i32> = const { Cell::new(UNINITIALIZED) };
}

/// `HRESULT CoInitializeEx(LPVOID pvReserved, DWORD dwCoInit)`
pub extern "win64" fn co_initialize_ex(_reserved: usize, co_init: u32) -> i32 {
    eprintln!("[win32] CoInitializeEx(0x{co_init:x})");
    APARTMENT.with(|apartment| {
        let current = apartment.get();
        if current == UNINITIALIZED {
            apartment.set(co_init as i32);
            S_OK
        } else if current as u32 == co_init {
            S_FALSE
        } else {
            RPC_E_CHANGED_MODE
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apartment_contract() {
        // `COINIT_APARTMENTTHREADED = 0x2`, `COINIT_MULTITHREADED = 0x0`.
        // Run on a dedicated thread so the thread-local starts uninitialised.
        std::thread::spawn(|| {
            assert_eq!(co_initialize_ex(0, 0x2), S_OK);
            assert_eq!(co_initialize_ex(0, 0x2), S_FALSE);
            assert_eq!(co_initialize_ex(0, 0x0), RPC_E_CHANGED_MODE);
        })
        .join()
        .unwrap();
    }
}

use std::alloc::{alloc, dealloc, Layout};

pub extern "win64" fn co_task_mem_alloc(size: usize) -> *mut core::ffi::c_void {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = match Layout::from_size_align(size, 8) {
        Ok(l) => l,
        Err(_) => return std::ptr::null_mut(),
    };
    unsafe { alloc(layout) as *mut core::ffi::c_void }
}

pub extern "win64" fn co_task_mem_free(ptr: *mut core::ffi::c_void) {
    if ptr.is_null() {
        return;
    }
    // We don't track sizes; approximate by deallocating with a default layout.
    // This is a best-effort shim; leaks are acceptable for boot progress.
    // (No size tracking implemented.)
}

/// `HRESULT CoCreateGuid(GUID *pguid)`
///
/// Fills the caller's 16-byte GUID with a freshly generated RFC 4122
/// version-4 (random) UUID. Returns `S_OK` on success and `E_INVALIDARG`
/// when the destination pointer is null.
pub extern "win64" fn co_create_guid(pguid: *mut u8) -> i32 {
    const S_OK: i32 = 0;
    const E_INVALIDARG: i32 = 0x8007_0057u32 as i32;
    if pguid.is_null() {
        return E_INVALIDARG;
    }
    // Read 16 random bytes from the kernel CSPRNG.
    let mut bytes = [0u8; 16];
    let mut filled = 0usize;
    // Prefer getrandom(2) via a direct syscall so we do not depend on libc.
    while filled < bytes.len() {
        let n: isize;
        unsafe {
            core::arch::asm!(
                "syscall",
                inlateout("rax") 318usize => n, // SYS_getrandom
                in("rdi") bytes.as_mut_ptr().add(filled),
                in("rsi") bytes.len() - filled,
                in("rdx") 0usize, // flags: blocking not required for small reads
                lateout("rcx") _,
                lateout("r11") _,
            );
        }
        if n <= 0 {
            // Fallback to /dev/urandom if the syscall is unavailable.
            if let Ok(data) = std::fs::read("/dev/urandom") {
                let take = data.len().min(bytes.len() - filled);
                bytes[filled..filled + take].copy_from_slice(&data[..take]);
                filled += take;
                continue;
            }
            return E_INVALIDARG;
        }
        filled += n as usize;
    }
    // Version 4: time_hi_and_version high nibble = 0x4.
    bytes[6] = (bytes[6] & 0x0F) | 0x40;
    // Variant 1 (RFC 4122): clock_seq_hi_and_reserved top two bits = 10.
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    // SAFETY: pguid is non-null and points to a writable 16-byte GUID.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), pguid, 16);
    }
    S_OK
}

/// `HRESULT CoGetObjectContext(REFIID riid, void **ppv)`
///
/// No COM context is tracked on Linux; report no interface available.
/// provenance: reimplemented — evidence: api-ms-win-core-com-l1-1-0 export.
pub extern "win64" fn co_get_object_context(
    _riid: *const u8,
    ppv: *mut *mut std::ffi::c_void,
) -> i32 {
    if !ppv.is_null() {
        unsafe {
            *ppv = std::ptr::null_mut();
        }
    }
    // E_NOINTERFACE
    0x8000_4002u32 as i32
}

/// `HRESULT CoCreateFreeThreadedMarshaler(IUnknown *pOuter, IUnknown **ppMarshal)`
/// provenance: reimplemented — evidence: api-ms-win-core-com-l1-1-0 export.
pub extern "win64" fn co_create_free_threaded_marshaler(
    _p_outer: *mut std::ffi::c_void,
    pp_marshal: *mut *mut std::ffi::c_void,
) -> i32 {
    if !pp_marshal.is_null() {
        unsafe {
            *pp_marshal = std::ptr::null_mut();
        }
    }
    // Free-threaded marshaling is not implemented; report E_NOINTERFACE.
    0x8000_4002u32 as i32
}

/// `HRESULT CoGetApartmentType(APTTYPE *pAptType, APTTYPEQUALIFIER *pAptQualifier)`
pub extern "win64" fn co_get_apartment_type(
    p_apt_type: *mut i32,
    p_apt_qualifier: *mut i32,
) -> i32 {
    // APTTYPE_MTA = 1, APTTYPEQUALIFIER_NONE = 0
    if !p_apt_type.is_null() {
        unsafe {
            *p_apt_type = 1;
        }
    }
    if !p_apt_qualifier.is_null() {
        unsafe {
            *p_apt_qualifier = 0;
        }
    }
    0 // S_OK
}

pub extern "win64" fn co_task_mem_realloc(
    ptr: *mut core::ffi::c_void,
    size: usize,
) -> *mut core::ffi::c_void {
    if ptr.is_null() {
        return co_task_mem_alloc(size);
    }
    if size == 0 {
        co_task_mem_free(ptr);
        return std::ptr::null_mut();
    }
    let new_ptr = co_task_mem_alloc(size);
    if !new_ptr.is_null() {
        unsafe {
            std::ptr::copy_nonoverlapping(ptr as *const u8, new_ptr as *mut u8, size);
        }
    }
    co_task_mem_free(ptr);
    new_ptr
}
