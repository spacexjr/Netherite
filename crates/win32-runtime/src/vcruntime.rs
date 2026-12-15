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
use std::ffi::{c_void, CStr};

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
            // Use the same allocator family as the rest of the Windows heap
            // surface so the matching destroy routine can release this copy.
            let bytes = CStr::from_ptr(src_what).to_bytes_with_nul();
            let buf = crate::heap::malloc(bytes.len());
            if buf.is_null() {
                // The ABI has no error return; do not publish a partial copy.
                crate::crt_runtime::terminate();
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, bytes.len());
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
                crate::heap::free(what as *mut u8);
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

/// `int __intrinsic_setjmp(jmp_buf, int)`.
///
/// The MSVC jump-buffer layout and saved-register contract have not been
/// established for this target. Returning zero without saving execution state
/// is observably incorrect, so fail explicitly until the ABI is evidenced.
pub extern "win64" fn intrinsic_setjmp(_env: *mut u8, _target: i32) -> i32 {
    eprintln!("[netherite] VCRUNTIME140: __intrinsic_setjmp unsupported (jmp_buf ABI not established)");
    crate::crt_runtime::terminate()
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



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exception_copy_and_destroy_use_the_runtime_heap() {
        let mut source = [0u64; 3];
        let mut destination = [0u64; 3];
        let source_bytes = source.as_mut_ptr().cast::<u8>();
        let destination_bytes = destination.as_mut_ptr().cast::<u8>();
        let message = b"runtime error\\0";
        let source_message = crate::heap::malloc(message.len());
        assert!(!source_message.is_null());
        unsafe {
            std::ptr::copy_nonoverlapping(message.as_ptr(), source_message, message.len());
            *(source_bytes.add(8) as *mut *const i8) = source_message.cast();
            *source_bytes.add(16) = 1;
        }

        std_exception_copy(destination_bytes, source_bytes);
        let copied = unsafe { *(destination_bytes.add(8) as *const *const i8) };
        assert!(!copied.is_null());
        assert_ne!(copied, source_message.cast());
        assert_eq!(unsafe { CStr::from_ptr(copied).to_bytes() }, b"runtime error");
        assert_eq!(unsafe { *destination_bytes.add(16) }, 1);

        std_exception_destroy(destination_bytes);
        assert!(unsafe { *(destination_bytes.add(8) as *const *const i8) }.is_null());
        assert_eq!(unsafe { *destination_bytes.add(16) }, 0);
        crate::heap::free(source_message);
    }

    #[test]
    fn exception_destroy_preserves_non_owned_message() {
        let mut object = [0u64; 3];
        let object_bytes = object.as_mut_ptr().cast::<u8>();
        let static_message = b"static\\0";
        unsafe {
            *(object_bytes.add(8) as *mut *const i8) = static_message.as_ptr().cast();
            *object_bytes.add(16) = 0;
        }
        std_exception_destroy(object_bytes);
        assert_eq!(unsafe { *object_bytes.add(16) }, 0);
        assert_eq!(
            unsafe { *(object_bytes.add(8) as *const *const i8) },
            static_message.as_ptr().cast()
        );
    }

    #[test]
    fn type_info_helpers_handle_equal_and_different_names() {
        let mut a_storage = [0u64; 4];
        let mut b_storage = [0u64; 4];
        let a_bytes = a_storage.as_mut_ptr().cast::<u8>();
        let b_bytes = b_storage.as_mut_ptr().cast::<u8>();
        unsafe {
            std::ptr::copy_nonoverlapping(b".?AVX@@\\0".as_ptr(), a_bytes.add(16), 7);
            std::ptr::copy_nonoverlapping(b".?AVX@@\\0".as_ptr(), b_bytes.add(16), 7);
        }
        let a = a_bytes.cast::<TypeDescriptor>();
        let b = b_bytes.cast::<TypeDescriptor>();
        assert_eq!(std_type_info_compare(a, b), 0);
        assert_eq!(std_type_info_hash(a), std_type_info_hash(b));
        unsafe { *b_bytes.add(19) = b'Y' };
        assert_ne!(std_type_info_compare(a, b), 0);
    }
}
