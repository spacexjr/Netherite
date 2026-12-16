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
            let buf = crate::heap::malloc(len + 1);
            if !buf.is_null() {
                std::ptr::copy_nonoverlapping(src_what as *const u8, buf, len + 1);
            }
            buf as *const i8
        };
        *(dest as *mut usize) = *(src as *const usize); // vptr
        let do_free = if new_what.is_null() && !src_what.is_null() {
            0u8
        } else {
            1u8
        };
        *(dest.add(8) as *mut *const i8) = new_what;
        *(dest.add(16) as *mut u8) = do_free; // _DoFree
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

/// `int __intrinsic_setjmp(jmp_buf, int)` — naked: saves the Windows x64
/// register state into the MSVC `_JUMP_BUFFER` layout (256 bytes), returns 0.
#[unsafe(naked)]
pub extern "win64" fn intrinsic_setjmp(_env: *mut u8, _target: i32) -> i32 {
    core::arch::naked_asm!(
        "test rcx, rcx",
        "je 2f",
        "mov [rcx + 0x08], rbx",
        "mov [rcx + 0x10], rsp",
        "mov [rcx + 0x18], rbp",
        "mov [rcx + 0x20], rsi",
        "mov [rcx + 0x28], rdi",
        "mov [rcx + 0x30], r12",
        "mov [rcx + 0x38], r13",
        "mov [rcx + 0x40], r14",
        "mov [rcx + 0x48], r15",
        "mov rax, [rsp]",
        "mov [rcx + 0x50], rax",
        "mov [rcx + 0x00], rbp",
        "stmxcsr [rcx + 0x58]",
        "fnstcw [rcx + 0x5C]",
        "movdqu [rcx + 0x60], xmm6",
        "movdqu [rcx + 0x70], xmm7",
        "movdqu [rcx + 0x80], xmm8",
        "movdqu [rcx + 0x90], xmm9",
        "movdqu [rcx + 0xA0], xmm10",
        "movdqu [rcx + 0xB0], xmm11",
        "movdqu [rcx + 0xC0], xmm12",
        "movdqu [rcx + 0xD0], xmm13",
        "movdqu [rcx + 0xE0], xmm14",
        "movdqu [rcx + 0xF0], xmm15",
        "2:",
        "xor eax, eax",
        "ret",
    )
}

/// `void longjmp(jmp_buf, int)` — naked: restores saved state and resumes.
#[unsafe(naked)]
pub extern "win64" fn longjmp(env: *mut u8, value: i32) -> i32 {
    core::arch::naked_asm!(
        "mov rbx, [rcx + 0x08]",
        "mov rsp, [rcx + 0x10]",
        "mov rbp, [rcx + 0x18]",
        "mov rsi, [rcx + 0x20]",
        "mov rdi, [rcx + 0x28]",
        "mov r12, [rcx + 0x30]",
        "mov r13, [rcx + 0x38]",
        "mov r14, [rcx + 0x40]",
        "mov r15, [rcx + 0x48]",
        "ldmxcsr [rcx + 0x58]",
        "fldcw [rcx + 0x5C]",
        "movdqu xmm6, [rcx + 0x60]",
        "movdqu xmm7, [rcx + 0x70]",
        "movdqu xmm8, [rcx + 0x80]",
        "movdqu xmm9, [rcx + 0x90]",
        "movdqu xmm10, [rcx + 0xA0]",
        "movdqu xmm11, [rcx + 0xB0]",
        "movdqu xmm12, [rcx + 0xC0]",
        "movdqu xmm13, [rcx + 0xD0]",
        "movdqu xmm14, [rcx + 0xE0]",
        "movdqu xmm15, [rcx + 0xF0]",
        "test rdx, rdx",
        "jne 1f",
        "mov rdx, 1",
        "1:",
        "mov rax, rdx",
        "ret",
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn std_exception_copy_duplicates_what_and_destroy_frees() {
        // Build a source std::exception with an owned what string.
        let mut src = [0u8; 24];
        let what = crate::heap::malloc(6);
        assert!(!what.is_null());
        unsafe {
            std::ptr::copy_nonoverlapping(b"hello\0".as_ptr(), what, 6);
            *(src.as_mut_ptr() as *mut usize) = 0; // vptr
            *(src.as_mut_ptr().add(8) as *mut *const i8) = what as *const i8;
            *src.as_mut_ptr().add(16) = 1; // _DoFree
        }
        let mut dst = [0u8; 24];
        std_exception_copy(dst.as_mut_ptr(), src.as_ptr());
        unsafe {
            let dst_what = *(dst.as_ptr().add(8) as *const *const i8);
            assert!(!dst_what.is_null());
            assert_ne!(dst_what, what as *const i8);
            // content copied
            assert_eq!(*dst_what, b'h' as i8);
            assert_eq!(*dst.as_ptr().add(16), 1);
            // destroy frees and nulls
            std_exception_destroy(dst.as_mut_ptr());
            assert!((*(dst.as_ptr().add(8) as *const *const i8)).is_null());
            assert_eq!(*dst.as_ptr().add(16), 0);
        }
        // clean up source
        crate::heap::free(what);
    }

    #[test]
    fn std_exception_destroy_null_is_noop() {
        std_exception_destroy(std::ptr::null_mut());
    }

    #[repr(C, align(16))]
    struct JmpBuf([u8; 256]);

    #[test]
    fn setjmp_longjmp_roundtrip() {
        let mut env = JmpBuf([0u8; 256]);
        let v = unsafe { intrinsic_setjmp(env.0.as_mut_ptr(), 0) };
        if v == 0 {
            unsafe { longjmp(env.0.as_mut_ptr(), 42) };
        } else {
            assert_eq!(v, 42);
        }
    }
}
