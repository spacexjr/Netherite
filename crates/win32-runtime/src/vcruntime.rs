//! VCRUNTIME140.dll reconstructed surface.
//!
//! Provides the C++ runtime helpers the executable imports that are not part of
//! the core CRT (`__std_exception_*`, `__std_type_info_*`, `__std_terminate`,
//! `_purecall`, `__current_exception[_context]`, `__intrinsic_setjmp`,
//! `longjmp`).
//!
//! `setjmp`/`longjmp` cannot be implemented faithfully without the MSVC
//! `jmp_buf` layout, which is not evidenced; they fail explicitly rather than
//! silently succeeding.
//!
//! provenance: reconstructed — evidence: VCRUNTIME140.dll exports of
//! `Minecraft.Windows.exe`, `crates/win32-runtime/src/x64_eh.rs`
//! (`TypeDescriptor`), `crates/win32-runtime/src/exception.rs`.

use crate::x64_eh::TypeDescriptor;
use std::ffi::c_void;

/// `void __std_terminate()` — invoke the installed terminate handler or abort.
pub extern "win64" fn std_terminate() -> ! {
    crate::crt_runtime::terminate()
}

/// `void _purecall()` — pure virtual function call. Report and terminate.
pub extern "win64" fn purecall() -> ! {
    eprintln!("[netherite] VCRUNTIME140: pure virtual function call");
    crate::crt_runtime::terminate()
}

/// `const char* __std_type_info_name(const type_info*)`.
pub extern "win64" fn std_type_info_name(td: *const TypeDescriptor) -> *const i8 {
    if td.is_null() {
        return std::ptr::null();
    }
    // SAFETY: caller passes a valid TypeDescriptor; name starts at offset 16.
    unsafe { (td as *const u8).add(16) as *const i8 }
}

/// `int __std_type_info_compare(const type_info*, const type_info*)`.
pub extern "win64" fn std_type_info_compare(
    a: *const TypeDescriptor,
    b: *const TypeDescriptor,
) -> i32 {
    let na = std_type_info_name(a);
    let nb = std_type_info_name(b);
    if na.is_null() && nb.is_null() {
        return 0;
    }
    if na.is_null() {
        return -1;
    }
    if nb.is_null() {
        return 1;
    }
    // SAFETY: both names are NUL-terminated.
    unsafe { strcmp(na, nb) }
}

/// `size_t __std_type_info_hash(const type_info*)`.
pub extern "win64" fn std_type_info_hash(td: *const TypeDescriptor) -> usize {
    let name = std_type_info_name(td);
    if name.is_null() {
        return 0;
    }
    let mut hash: usize = 5381;
    let mut p = name;
    loop {
        // SAFETY: name is NUL-terminated.
        let c = unsafe { *p as u8 };
        if c == 0 {
            break;
        }
        hash = hash.wrapping_mul(33).wrapping_add(c as usize);
        p = unsafe { p.add(1) };
    }
    hash
}

/// `__std_exception_copy(dest, src)` — copy an MSVC `std::exception`. The
/// `_What` pointer (offset 8) is duplicated so the copy owns its buffer.
pub extern "win64" fn std_exception_copy(dest: *mut u8, src: *const u8) {
    if dest.is_null() || src.is_null() {
        return;
    }
    // SAFETY: offsets match the MSVC x64 std::exception layout (vptr@0,
    // _What@8, _DoFree@16).
    unsafe {
        let src_what = *(src.add(8) as *const *const i8);
        let new_what = if src_what.is_null() {
            std::ptr::null()
        } else {
            let len = strlen(src_what);
            let buf = malloc(len + 1);
            if !buf.is_null() {
                std::ptr::copy_nonoverlapping(src_what as *const u8, buf, len + 1);
            }
            buf as *const i8
        };
        *(dest as *mut usize) = *(src as *const usize); // vptr
        *(dest.add(8) as *mut *const i8) = new_what;
        *(dest.add(16) as *mut u8) = 1; // _DoFree
    }
}

/// `__std_exception_destroy(p)` — release the owned `_What` buffer.
pub extern "win64" fn std_exception_destroy(p: *mut u8) {
    if p.is_null() {
        return;
    }
    // SAFETY: offsets match the MSVC x64 std::exception layout.
    unsafe {
        let do_free = *p.add(16);
        if do_free != 0 {
            let what = *(p.add(8) as *const *mut u8);
            if !what.is_null() {
                free(what as *mut u8);
            }
            *(p.add(8) as *mut *const i8) = std::ptr::null();
            *(p.add(16) as *mut u8) = 0;
        }
    }
}

/// `void* __current_exception()` — the in-flight exception record, if any.
pub extern "win64" fn current_exception() -> *mut c_void {
    crate::exception::current_exception() as *mut c_void
}

/// `void* __current_exception_context()` — the captured CONTEXT, if any.
pub extern "win64" fn current_exception_context() -> *mut c_void {
    crate::exception::current_context() as *mut c_void
}

/// `int __intrinsic_setjmp(jmp_buf, int)` — not implemented; returns 0 so the
/// normal path runs. The jump buffer is never populated.
pub extern "win64" fn intrinsic_setjmp(_env: *mut u8, _target: i32) -> i32 {
    eprintln!("[netherite] VCRUNTIME140: __intrinsic_setjmp not implemented; returning 0");
    0
}

/// `void longjmp(jmp_buf, int)` — cannot restore without the MSVC jmp_buf
/// layout; fail explicitly.
pub extern "win64" fn longjmp(_env: *mut u8, _value: i32) -> ! {
    eprintln!("[netherite] VCRUNTIME140: longjmp not implemented (no jmp_buf layout evidence)");
    crate::crt_runtime::terminate()
}

// ---------------------------------------------------------------------------
// tiny helpers
// ---------------------------------------------------------------------------

unsafe fn strcmp(a: *const i8, b: *const i8) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = unsafe { *a.add(i) };
        let cb = unsafe { *b.add(i) };
        if ca != cb {
            return (ca as i32) - (cb as i32);
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

unsafe fn strlen(s: *const i8) -> usize {
    let mut n = 0usize;
    while unsafe { *s.add(n) } != 0 {
        n += 1;
    }
    n
}

unsafe fn malloc(size: usize) -> *mut u8 {
    use std::alloc::{alloc, Layout};
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = Layout::from_size_align(size, 1).unwrap();
    unsafe { alloc(layout) }
}

unsafe fn free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    // Size unknown; leak to stay sound.
    let _ = ptr;
}
