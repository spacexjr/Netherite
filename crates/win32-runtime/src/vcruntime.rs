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

/// `const char* __std_type_info_name(__std_type_info_data*, __type_info_node*)`.
///
/// MSVC layout: cached (demangled) name pointer at offset 0, a marker byte
/// at offset 8, and the decorated name at offset 9. Demangling (`__unDName`)
/// is not implemented, so when no cached name is present the decorated name
/// (offset 9) is returned. `_RootNode` is accepted for ABI compatibility and
/// ignored.
/// provenance: reconstructed — evidence: VCRUNTIME140.dll `exp___std_type_info_name`
/// (Hopper decompilation, offset rcx+9, cached ptr at rcx+0).
pub extern "win64" fn std_type_info_name(data: *mut u8, _root: *mut c_void) -> *const i8 {
    if data.is_null() {
        return std::ptr::null();
    }
    // SAFETY: data points at a __std_type_info_data (or compatible) buffer.
    unsafe {
        let cached = *(data as *const *const i8);
        if !cached.is_null() {
            return cached;
        }
        // Demangle and cache in the _UndecoratedName slot (offset 0).
        let demangled = un_dname(
            std::ptr::null_mut(),
            data.add(9) as *const i8,
            0,
            std::ptr::null(),
            std::ptr::null(),
            0x2800,
        );
        if !demangled.is_null() {
            *(data as *mut *mut i8) = demangled;
            demangled as *const i8
        } else {
            data.add(9) as *const i8
        }
    }
}

/// MSVC `__unDName` — demangle a decorated name into a human-readable form.
///
/// Signature matches MSVC VCRUNTIME: output buffer (or null to allocate),
/// decorated name, max length, malloc/free callbacks, flags. The callbacks
/// are accepted for ABI compatibility and ignored (we use our own heap).
///
/// provenance: reimplemented — evidence: MSVC VCRUNTIME140.dll undecorator
/// (observed via fixtures: typeid(int).name()=="int", typeid(Foo).name()=="struct Foo").
pub extern "win64" fn un_dname(
    output: *mut i8,
    name: *const i8,
    _max_len: i32,
    _malloc_fn: *const c_void,
    _free_fn: *const c_void,
    flags: u16,
) -> *mut i8 {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    let demangled = demangle_msvc(name, flags);
    let bytes = demangled.as_bytes();
    let len = bytes.len() + 1;
    let buf = if output.is_null() {
        crate::heap::malloc(len) as *mut i8
    } else {
        output
    };
    if buf.is_null() {
        return std::ptr::null_mut();
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, bytes.len());
        *buf.add(bytes.len()) = 0;
    }
    buf
}

/// Internal helper: demangle an MSVC decorated name into a String.
fn demangle_msvc(name: *const i8, flags: u16) -> String {
    let mut input = String::new();
    unsafe {
        let mut p = name;
        while *p != 0 {
            input.push(*p as u8 as char);
            p = p.add(1);
        }
    }
    let s = input.trim_start_matches('.').to_string();
    // Primitive single-char type codes.
    if s.len() == 1 {
        if let Some(p) = primitive_type_name(s.chars().next().unwrap()) {
            return p.to_string();
        }
    }
    // RTTI: ?A<typechar><name>@@  -> "class/struct/... Name"
    if let Some(rest) = s.strip_prefix("?A") {
        let typechar = rest.chars().next().unwrap_or('?');
        let namepart = rest[1..].trim_end_matches('@').trim_end_matches('@');
        let keyword = match typechar {
            'V' => "class",
            'U' => "struct",
            'W' => "enum",
            'T' => "union",
            _ => "",
        };
        let show_keyword = (flags & 0x0010) == 0;
        if keyword.is_empty() || !show_keyword || namepart.is_empty() {
            if namepart.is_empty() {
                return if keyword.is_empty() {
                    s.clone()
                } else {
                    keyword.to_string()
                };
            }
            return namepart.to_string();
        }
        return format!("{} {}", keyword, namepart);
    }
    // Template instantiations: ??$name@...@@  -> name (strip template args for readability).
    if let Some(rest) = s.strip_prefix("??$") {
        // find the closing @@
        let body = rest.trim_end_matches('@');
        // body = name + @ + template args; take first segment as name
        let name = body.split('@').next().unwrap_or(body);
        // qualifiers follow after the template close; attempt to extract trailing qualifiers
        return demangle_qualified(name);
    }
    // Standard decorated names starting with '?'.
    if let Some(rest) = s.strip_prefix('?') {
        // Operator mangling: ?0, ?1, ... ?Z (single digit/letter after '?')
        if rest.len() >= 1 {
            let first = rest.chars().next().unwrap();
            if first.is_ascii_digit() || (first >= 'A' && first <= 'Z' && rest.len() == 1) {
                // operator code possibly followed by '@'
                let op = operator_name(first);
                if let Some(opname) = op {
                    let after = rest[1..].trim_start_matches('@');
                    let quals = demangle_qualifiers(after);
                    if quals.is_empty() {
                        return opname.to_string();
                    }
                    return format!("{}::{}", quals, opname);
                }
            }
        }
        let body = rest.trim_end_matches('@');
        let parts: Vec<&str> = body.split('@').filter(|p| !p.is_empty()).collect();
        if parts.is_empty() {
            return s.clone();
        }
        let name = parts[0];
        // If name is an operator code like "0", map it.
        let name = if name.len() == 1 {
            let c = name.chars().next().unwrap();
            operator_name(c).unwrap_or(name)
        } else {
            name
        };
        let mut quals: Vec<&str> = parts[1..].to_vec();
        quals.reverse();
        if quals.is_empty() {
            return name.to_string();
        }
        // Filter out empty template markers
        let quals: Vec<&str> = quals.into_iter().filter(|q| !q.is_empty()).collect();
        if quals.is_empty() {
            return name.to_string();
        }
        return format!("{}::{}", quals.join("::"), name);
    }
    // Fallback.
    s
}

fn demangle_qualified(name: &str) -> String {
    name.to_string()
}

fn operator_name(c: char) -> Option<&'static str> {
    match c {
        '0' => Some("constructor"),
        '1' => Some("destructor"),
        '2' => Some("operator new"),
        '3' => Some("operator delete"),
        '4' => Some("operator="),
        '5' => Some("operator>>"),
        '6' => Some("operator<<"),
        '7' => Some("operator!"),
        '8' => Some("operator=="),
        '9' => Some("operator!="),
        'A' => Some("operator[]"),
        'B' => Some("operator->"),
        'C' => Some("operator*"),
        'D' => Some("operator++"),
        'E' => Some("operator--"),
        'F' => Some("operator-"),
        'G' => Some("operator+"),
        'H' => Some("operator&"),
        'I' => Some("operator->*"),
        'J' => Some("operator/"),
        'K' => Some("operator%"),
        'L' => Some("operator^"),
        'M' => Some("operator|"),
        'N' => Some("operator~"),
        'O' => Some("operator&&"),
        'P' => Some("operator||"),
        'Q' => Some("operator,"),
        'R' => Some("operator->*"),
        _ => None,
    }
}

fn demangle_qualifiers(after: &str) -> String {
    let body = after.trim_end_matches('@');
    let parts: Vec<&str> = body.split('@').filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return String::new();
    }
    let mut quals: Vec<&str> = parts.to_vec();
    quals.reverse();
    quals.join("::")
}

fn primitive_type_name(c: char) -> Option<&'static str> {
    match c {
        'X' => Some("void"),
        'C' => Some("signed char"),
        'D' => Some("char"),
        'E' => Some("unsigned char"),
        'F' => Some("short"),
        'G' => Some("unsigned short"),
        'H' => Some("int"),
        'I' => Some("unsigned int"),
        'J' => Some("long"),
        'K' => Some("unsigned long"),
        'M' => Some("float"),
        'N' => Some("double"),
        'O' => Some("long double"),
        _ => None,
    }
}

/// Helper for the internal `TypeDescriptor` (RTTI) representation, whose
/// decorated name lives at offset 16. Used by exception handling; not an
/// exported VCRUNTIME symbol.
pub fn type_descriptor_name(td: *const TypeDescriptor) -> *const i8 {
    if td.is_null() {
        return std::ptr::null();
    }
    // SAFETY: TypeDescriptor has the decorated name at offset 16.
    unsafe { (td as *const u8).add(16) as *const i8 }
}

/// `int __std_type_info_compare(__std_type_info_data*, __std_type_info_data*)`.
pub extern "win64" fn std_type_info_compare(a: *const u8, b: *const u8) -> i32 {
    if a == b {
        return 0;
    }
    if a.is_null() {
        return -1;
    }
    if b.is_null() {
        return 1;
    }
    let na = unsafe { a.add(9) as *const i8 };
    let nb = unsafe { b.add(9) as *const i8 };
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

/// `size_t __std_type_info_hash(__std_type_info_data*)`.
///
/// FNV-1a 64-bit over the decorated name at offset 9, then folded
/// (`hash ^ (hash >> 32)`), matching MSVC VCRUNTIME140.
/// provenance: reconstructed — evidence: VCRUNTIME140.dll `exp___std_type_info_hash`.
pub extern "win64" fn std_type_info_hash(data: *const u8) -> usize {
    if data.is_null() {
        return 0;
    }
    let mut h: u64 = 0xcbf29ce484222325;
    let mut p = unsafe { data.add(9) };
    loop {
        let c = unsafe { *p };
        if c == 0 {
            break;
        }
        h ^= c as u64;
        h = h.wrapping_mul(0x100000001b3);
        p = unsafe { p.add(1) };
    }
    (h ^ (h >> 32)) as usize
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

    #[test]
    fn std_type_info_name_compare_hash() {
        // Build two __std_type_info_data buffers: cached ptr @0, marker '.' @8,
        // decorated name @9.
        let mut d1 = [0u8; 32];
        let mut d2 = [0u8; 32];
        unsafe {
            // marker + name
            d1[8] = b'.';
            std::ptr::copy_nonoverlapping(b"Foo\0".as_ptr(), d1.as_mut_ptr().add(9), 4);
            d2[8] = b'.';
            std::ptr::copy_nonoverlapping(b"Bar\0".as_ptr(), d2.as_mut_ptr().add(9), 4);
        }
        let p1 = d1.as_mut_ptr();
        let p2 = d2.as_mut_ptr();
        // name returns the decorated name (offset 9) when not cached
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(std_type_info_name(p1, std::ptr::null_mut())) }
                .to_str()
                .unwrap(),
            "Foo"
        );
        // compare returns nonzero for different names
        assert_ne!(std_type_info_compare(p1, p2), 0);
        assert_eq!(std_type_info_compare(p1, p1), 0);
        // hash is deterministic and differs
        assert_eq!(std_type_info_hash(p1), std_type_info_hash(p1));
        assert_ne!(std_type_info_hash(p1), std_type_info_hash(p2));
        // cached-name path: set offset 0 to a cached pointer and verify it's returned
        let cached = b"cached\0".as_ptr() as *const i8;
        unsafe {
            *(p1 as *mut *const i8) = cached;
        }
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(std_type_info_name(p1, std::ptr::null_mut())) }
                .to_str()
                .unwrap(),
            "cached"
        );
        // restore for hash check
        unsafe {
            *(p1 as *mut *const i8) = std::ptr::null();
        }
        // Known MSVC value: decorated name ".H" -> hash over "H" == 12638232278978672507
        let mut dh = [0u8; 32];
        unsafe {
            dh[8] = b'.';
            dh[9] = b'H';
            dh[10] = 0;
        }
        assert_eq!(std_type_info_hash(dh.as_ptr()), 12638232278978672507usize);
        // null handling
        assert!(std_type_info_name(std::ptr::null_mut(), std::ptr::null_mut()).is_null());
        assert_eq!(std_type_info_hash(std::ptr::null()), 0);
        assert_eq!(std_type_info_compare(std::ptr::null(), std::ptr::null()), 0);
    }

    #[test]
    fn un_dname_demangles_rtti_and_primitives() {
        let cases: &[(&[u8], &str)] = &[
            (b".H\0", "int"),
            (b".?AUFoo@@\0", "struct Foo"),
            (b".?AVBar@@\0", "class Bar"),
        ];
        for (input, expected) in cases {
            let buf = un_dname(
                std::ptr::null_mut(),
                input.as_ptr() as *const i8,
                0,
                std::ptr::null(),
                std::ptr::null(),
                0x2800,
            );
            assert!(!buf.is_null());
            let got = unsafe { std::ffi::CStr::from_ptr(buf).to_str().unwrap() };
            assert_eq!(got, *expected, "input={:?}", input);
            crate::heap::free(buf as *mut u8);
        }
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
