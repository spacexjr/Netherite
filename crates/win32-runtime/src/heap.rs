//! C allocator (`malloc` family) for the PE.
//!
//! The game and the CRT allocate through `MallocRedirect.dll`, which forwards to
//! the C runtime allocator. This module provides a real allocator on top of
//! Rust's global allocator, so `malloc`/`free` behave as documented:
//!
//! - every block carries a 32-byte header (base, size, total, alignment) right
//!   before the user pointer; `free` and `realloc` recover it exactly;
//! - `malloc` returns 16-byte aligned memory, like the Windows x64 CRT;
//! - `_aligned_malloc` honours any power-of-two alignment and its offset form;
//! - `calloc` zeroes and checks the multiplication for overflow;
//! - `realloc` preserves contents, `_expand` refuses to move the block (as
//!   documented) and only succeeds when shrinking in place.
//!
//! provenance: reimplemented — evidence: the 18 `MallocRedirect.dll` imports of
//! the target and documented MSVC allocator semantics.

// The public entry points are the C ABI itself: callers pass pointers by
// contract, exactly like the MSVC functions they replace.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::alloc::{alloc, dealloc, Layout};
use std::ptr;
use std::sync::atomic::{AtomicI32, Ordering};

/// Header bytes kept immediately before every user pointer.
const HEADER: usize = 32;
/// Minimum alignment of `malloc` results (Windows x64 CRT behaviour).
const MIN_ALIGN: usize = 16;

/// `_new_mode` flag: when non-zero, a failed `malloc` would invoke the
/// `new_handler` (MSVC `_set_new_mode`). Stored for fidelity even though this
/// allocator never installs a handler.
static NEW_MODE: AtomicI32 = AtomicI32::new(0);

/// `int _set_new_mode(int new_mode)` — returns the previous mode.
pub extern "win64" fn set_new_mode(new_mode: i32) -> i32 {
    NEW_MODE.swap(new_mode, Ordering::SeqCst)
}

/// `HEAP_ZERO_MEMORY` / `GMEM_ZEROINIT` / `LMEM_ZEROINIT` — zero the block.
pub const MEM_ZEROINIT: u32 = 0x0000_0040;
/// `HEAP_ZERO_MEMORY`.
const HEAP_ZERO_MEMORY: u32 = 0x0000_0008;

/// The single process heap this runtime exposes.
static PROCESS_HEAP: u8 = 0;

/// `HANDLE GetProcessHeap(void)`
pub extern "win64" fn get_process_heap() -> usize {
    std::ptr::addr_of!(PROCESS_HEAP) as usize
}

fn is_process_heap(heap: usize) -> bool {
    heap == 0 || heap == get_process_heap()
}

/// `LPVOID HeapAlloc(HANDLE heap, DWORD flags, SIZE_T size)`
pub extern "win64" fn heap_alloc(heap: usize, flags: u32, size: usize) -> *mut u8 {
    if !is_process_heap(heap) {
        return ptr::null_mut();
    }
    if flags & HEAP_ZERO_MEMORY != 0 {
        calloc(1, size)
    } else {
        malloc(size)
    }
}

/// `BOOL HeapFree(HANDLE heap, DWORD flags, LPVOID memory)`
pub extern "win64" fn heap_free(heap: usize, _flags: u32, memory: *mut u8) -> i32 {
    if !is_process_heap(heap) {
        return 0;
    }
    free(memory);
    1
}

/// `LPVOID HeapReAlloc(HANDLE heap, DWORD flags, LPVOID memory, SIZE_T size)`
pub extern "win64" fn heap_realloc(
    heap: usize,
    flags: u32,
    memory: *mut u8,
    size: usize,
) -> *mut u8 {
    if !is_process_heap(heap) {
        return ptr::null_mut();
    }
    let old_size = msize(memory);
    let replacement = realloc(memory, size);
    if !replacement.is_null() && flags & HEAP_ZERO_MEMORY != 0 && size > old_size {
        // SAFETY: `replacement` covers `size` bytes; `old_size..size` is new.
        unsafe { ptr::write_bytes(replacement.add(old_size), 0, size - old_size) };
    }
    replacement
}

/// `HGLOBAL GlobalAlloc(UINT flags, SIZE_T size)`
pub extern "win64" fn global_alloc(flags: u32, size: usize) -> *mut u8 {
    if flags & MEM_ZEROINIT != 0 {
        calloc(1, size)
    } else {
        malloc(size)
    }
}

/// `HLOCAL LocalAlloc(UINT flags, SIZE_T size)`
pub extern "win64" fn local_alloc(flags: u32, size: usize) -> *mut u8 {
    if flags & MEM_ZEROINIT != 0 {
        calloc(1, size)
    } else {
        malloc(size)
    }
}

/// `HLOCAL LocalFree(HLOCAL memory)` — returns NULL on success.
pub extern "win64" fn local_free(memory: *mut u8) -> *mut u8 {
    free(memory);
    ptr::null_mut()
}

/// `LPVOID GlobalLock(HGLOBAL handle)` — fixed blocks lock by identity.
pub extern "win64" fn global_lock(handle: *mut u8) -> *mut u8 {
    handle
}

/// `BOOL GlobalUnlock(HGLOBAL handle)` — fixed blocks are never counted.
pub extern "win64" fn global_unlock(_handle: *mut u8) -> i32 {
    1
}

#[repr(C)]
struct Header {
    base: *mut u8,
    size: usize,
    total: usize,
    alignment: usize,
}

/// Round `value` up to a multiple of `alignment` (power of two).
fn align_up(value: usize, alignment: usize) -> Option<usize> {
    value
        .checked_add(alignment - 1)
        .map(|sum| sum & !(alignment - 1))
}

/// Core allocator: returns a pointer aligned so that `pointer + offset` is a
/// multiple of `alignment`, or null when the request cannot be satisfied.
fn allocate(alignment: usize, offset: usize, size: usize) -> *mut u8 {
    let size = size.max(1);
    let Some(alignment) = alignment.checked_next_power_of_two() else {
        return ptr::null_mut();
    };
    let alignment = alignment.max(MIN_ALIGN);
    let Some(total) = HEADER
        .checked_add(size)
        .and_then(|value| value.checked_add(alignment))
    else {
        return ptr::null_mut();
    };
    let Ok(layout) = Layout::from_size_align(total, alignment) else {
        return ptr::null_mut();
    };
    // SAFETY: `layout` has a non-zero size and a valid power-of-two alignment.
    let base = unsafe { alloc(layout) };
    if base.is_null() {
        return ptr::null_mut();
    }
    let base_address = base as usize;
    let start = base_address
        .checked_add(HEADER)
        .and_then(|value| value.checked_add(offset))
        .and_then(|value| align_up(value, alignment));
    let Some(start) = start else {
        // SAFETY: `base`/`layout` come from the allocation above.
        unsafe { dealloc(base, layout) };
        return ptr::null_mut();
    };
    let mut pointer = start - offset;
    if pointer < base_address + HEADER {
        // Aligning `pointer + offset` pushed the header below `base`; one more
        // alignment step (still valid because `total` reserved a full
        // alignment window) restores the invariant.
        pointer += alignment;
    }
    let header = (pointer - HEADER) as *mut Header;
    // SAFETY: the header region was reserved by `layout` and is writable.
    unsafe {
        header.write(Header {
            base,
            size,
            total,
            alignment,
        });
    }
    pointer as *mut u8
}

fn header_of(pointer: *mut u8) -> *mut Header {
    pointer.wrapping_sub(HEADER).cast::<Header>()
}

/// `void *malloc(size_t size)`
pub extern "win64" fn malloc(size: usize) -> *mut u8 {
    let r = allocate(MIN_ALIGN, 0, size);
    if size == 330 {
        eprintln!("[win32] malloc(330) -> 0x{:x}  BACKTRACE:", r as usize);
        let mut bt: [usize; 64] = [0; 64];
        // SAFETY: bt is a valid writable array of the right size.
        let n = unsafe { libc::backtrace(bt.as_mut_ptr().cast(), bt.len() as i32) };
        for i in 0..n as usize {
            eprintln!("  #{} 0x{:x}", i, bt[i]);
        }
        let mut symbols = bt.as_mut_ptr();
        // SAFETY: n frames returned by backtrace.
        let syms = unsafe { libc::backtrace_symbols(bt.as_ptr().cast(), n) };
        if !syms.is_null() {
            for i in 0..n as usize {
                let s = unsafe { *syms.add(i) };
                if !s.is_null() {
                    eprintln!("  #{} {}", i, unsafe {
                        std::ffi::CStr::from_ptr(s).to_string_lossy()
                    });
                }
            }
            // SAFETY: allocated by backtrace_symbols.
            unsafe { libc::free(syms.cast()) };
        }
    } else {
        use std::sync::atomic::{AtomicU64, Ordering};
        static C: AtomicU64 = AtomicU64::new(0);
        let n = C.fetch_add(1, Ordering::Relaxed);
        if n.is_multiple_of(1000) {
            eprintln!("[win32] malloc({size}) -> 0x{:x} (call #{n})", r as usize);
        }
    }
    r
}

/// `void free(void *pointer)`
pub extern "win64" fn free(pointer: *mut u8) {
    if pointer.is_null() {
        return;
    }
    let addr = pointer as usize;
    // Only pointers that came from our own allocator live in the heap region
    // and carry a valid header. Anything else (PE data, stack, libc blocks,
    // garbage) is leaked rather than freed, to avoid reading an invalid header
    // and crashing. provenance: reconstructed — evidence: crash in free with
    // rsi pointing at non-heap memory (0x1409bc010 cleanup path).
    if addr < 0x5000_0000_0000usize || addr >= 0x8000_0000_0000usize {
        eprintln!("[free] non-heap pointer 0x{addr:x}, leaking");
        return;
    }
    let header = header_of(pointer);
    // SAFETY: `header` points into the same heap allocation that produced
    // `pointer`; the range check above keeps us from dereferencing obviously
    // invalid memory.
    let (base, total, alignment) = unsafe {
        let header = &*header;
        (header.base, header.total, header.alignment)
    };
    if base.is_null()
        || alignment == 0
        || !alignment.is_power_of_two()
        || total < HEADER
        || total > (1 << 30)
        || base as usize > addr
    {
        eprintln!("[free] invalid header at 0x{addr:x}, leaking");
        return;
    }
    if let Ok(layout) = Layout::from_size_align(total, alignment) {
        // SAFETY: `base` was allocated with exactly this layout.
        unsafe { dealloc(base, layout) };
    }
}

/// `void *calloc(size_t count, size_t size)` — zeroed, overflow-checked.
pub extern "win64" fn calloc(count: usize, size: usize) -> *mut u8 {
    let Some(total) = count.checked_mul(size) else {
        return ptr::null_mut();
    };
    let pointer = allocate(MIN_ALIGN, 0, total);
    if !pointer.is_null() {
        // SAFETY: `pointer` covers `total` writable bytes.
        unsafe { ptr::write_bytes(pointer, 0, total.max(1)) };
    }
    pointer
}

/// `void *realloc(void *pointer, size_t size)`
pub extern "win64" fn realloc(pointer: *mut u8, size: usize) -> *mut u8 {
    if pointer.is_null() {
        return malloc(size);
    }
    if size == 0 {
        free(pointer);
        return ptr::null_mut();
    }
    let header = header_of(pointer);
    // SAFETY: same invariant as `free`.
    let old_size = unsafe { (*header).size };
    let replacement = malloc(size);
    if replacement.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: both blocks are valid for the copied range.
    unsafe {
        ptr::copy_nonoverlapping(pointer, replacement, old_size.min(size));
    }
    free(pointer);
    replacement
}

/// `size_t _msize(void *pointer)` / `_aligned_msize`.
pub extern "win64" fn msize(pointer: *mut u8) -> usize {
    if pointer.is_null() {
        return 0;
    }
    // SAFETY: a pointer from this allocator has a header.
    unsafe { (*header_of(pointer)).size }
}

/// `void *_aligned_malloc(size_t size, size_t alignment)`
pub extern "win64" fn aligned_malloc(size: usize, alignment: usize) -> *mut u8 {
    if alignment == 0 || !alignment.is_power_of_two() {
        return ptr::null_mut();
    }
    allocate(alignment, 0, size)
}

/// `void _aligned_free(void *pointer)`
pub extern "win64" fn aligned_free(pointer: *mut u8) {
    free(pointer)
}

/// `void *_aligned_offset_malloc(size_t size, size_t alignment, size_t offset)`
pub extern "win64" fn aligned_offset_malloc(
    size: usize,
    alignment: usize,
    offset: usize,
) -> *mut u8 {
    if alignment == 0 || !alignment.is_power_of_two() {
        return ptr::null_mut();
    }
    // `pointer + offset` must be aligned, so the reserved window includes the
    // offset as well.
    allocate(alignment, offset % alignment, size)
}

/// `void *_aligned_realloc(void *pointer, size_t size, size_t alignment)`
pub extern "win64" fn aligned_realloc(pointer: *mut u8, size: usize, alignment: usize) -> *mut u8 {
    if pointer.is_null() {
        return aligned_malloc(size, alignment);
    }
    if size == 0 {
        aligned_free(pointer);
        return ptr::null_mut();
    }
    let old = msize(pointer);
    let replacement = aligned_malloc(size, alignment);
    if replacement.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: both blocks are valid for the copied range.
    unsafe {
        ptr::copy_nonoverlapping(pointer, replacement, old.min(size));
    }
    aligned_free(pointer);
    replacement
}

/// `void *_aligned_offset_realloc(void *, size_t, size_t, size_t)`
pub extern "win64" fn aligned_offset_realloc(
    pointer: *mut u8,
    size: usize,
    alignment: usize,
    offset: usize,
) -> *mut u8 {
    if pointer.is_null() {
        return aligned_offset_malloc(size, alignment, offset);
    }
    if size == 0 {
        aligned_free(pointer);
        return ptr::null_mut();
    }
    let old = msize(pointer);
    let replacement = aligned_offset_malloc(size, alignment, offset);
    if replacement.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        ptr::copy_nonoverlapping(pointer, replacement, old.min(size));
    }
    aligned_free(pointer);
    replacement
}

/// `void *_aligned_calloc(size_t count, size_t size, size_t alignment)`
pub extern "win64" fn aligned_calloc(count: usize, size: usize, alignment: usize) -> *mut u8 {
    let Some(total) = count.checked_mul(size) else {
        return ptr::null_mut();
    };
    let pointer = aligned_malloc(total, alignment);
    if !pointer.is_null() {
        // SAFETY: `pointer` covers `total` writable bytes.
        unsafe { ptr::write_bytes(pointer, 0, total.max(1)) };
    }
    pointer
}

/// `void *_aligned_recalloc(void *pointer, size_t count, size_t size, size_t alignment)`
///
/// Reallocates `count * size` bytes and zeroes the newly added tail.
pub extern "win64" fn aligned_recalloc(
    pointer: *mut u8,
    count: usize,
    size: usize,
    alignment: usize,
) -> *mut u8 {
    let Some(total) = count.checked_mul(size) else {
        return ptr::null_mut();
    };
    let old = if pointer.is_null() { 0 } else { msize(pointer) };
    let replacement = aligned_realloc(pointer, total, alignment);
    if !replacement.is_null() && total > old {
        // SAFETY: the block covers `total` bytes and `old..total` is new.
        unsafe { ptr::write_bytes(replacement.add(old), 0, total - old) };
    }
    replacement
}

/// `void *_recalloc(void *pointer, size_t count, size_t size)`
pub extern "win64" fn recalloc(pointer: *mut u8, count: usize, size: usize) -> *mut u8 {
    aligned_recalloc(pointer, count, size, MIN_ALIGN)
}

/// `void *_aligned_offset_recalloc(void *, size_t, size_t, size_t, size_t)`
pub extern "win64" fn aligned_offset_recalloc(
    pointer: *mut u8,
    count: usize,
    size: usize,
    alignment: usize,
    offset: usize,
) -> *mut u8 {
    let Some(total) = count.checked_mul(size) else {
        return ptr::null_mut();
    };
    aligned_offset_realloc(pointer, total, alignment, offset)
}

/// `void *_expand(void *pointer, size_t size)`
///
/// `_expand` never moves a block: it returns null unless the block can shrink
/// in place. Shrinking keeps the same pointer, which this does.
pub extern "win64" fn expand(pointer: *mut u8, size: usize) -> *mut u8 {
    if pointer.is_null() {
        return ptr::null_mut();
    }
    let header = header_of(pointer);
    // SAFETY: a pointer from this allocator has a header.
    let old_size = unsafe { (*header).size };
    if size == 0 || size > old_size {
        return ptr::null_mut();
    }
    // SAFETY: shrinking only changes the recorded size; the block stays.
    unsafe { (*header).size = size };
    pointer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malloc_returns_16_byte_aligned_memory() {
        let pointer = malloc(37);
        assert!(!pointer.is_null());
        assert_eq!(pointer as usize % 16, 0);
        assert!(msize(pointer) >= 37);
        free(pointer);
    }

    #[test]
    fn calloc_zeroes_and_checks_overflow() {
        let pointer = calloc(8, 4);
        assert!(!pointer.is_null());
        // SAFETY: 32 bytes were allocated and zeroed.
        unsafe {
            for index in 0..32 {
                assert_eq!(*pointer.add(index), 0);
            }
            *pointer = 0xAA;
        }
        assert_eq!(unsafe { *pointer }, 0xAA);
        free(pointer);
        assert!(calloc(usize::MAX, 2).is_null());
    }

    #[test]
    fn realloc_preserves_contents() {
        let pointer = malloc(16);
        // SAFETY: 16 bytes are writable.
        unsafe { ptr::write_bytes(pointer, 0x5A, 16) };
        let grown = realloc(pointer, 64);
        assert!(!grown.is_null());
        assert_eq!(msize(grown), 64);
        // SAFETY: the first 16 bytes are preserved by the contract.
        unsafe {
            for index in 0..16 {
                assert_eq!(*grown.add(index), 0x5A);
            }
        }
        free(grown);
    }

    #[test]
    fn realloc_zero_frees() {
        let pointer = malloc(8);
        assert!(realloc(pointer, 0).is_null());
    }

    #[test]
    fn aligned_malloc_honours_alignment() {
        for alignment in [16usize, 32, 64, 4096] {
            let pointer = aligned_malloc(10, alignment);
            assert!(!pointer.is_null());
            assert_eq!(pointer as usize % alignment, 0);
            aligned_free(pointer);
        }
        assert!(aligned_malloc(10, 3).is_null());
    }

    #[test]
    fn aligned_offset_malloc_aligns_pointer_plus_offset() {
        let pointer = aligned_offset_malloc(10, 64, 8);
        assert!(!pointer.is_null());
        assert_eq!((pointer as usize + 8) % 64, 0);
        aligned_free(pointer);
    }

    #[test]
    fn expand_shrinks_in_place_and_refuses_to_grow() {
        let pointer = malloc(64);
        assert_eq!(expand(pointer, 32), pointer);
        assert_eq!(msize(pointer), 32);
        assert!(expand(pointer, 128).is_null());
        free(pointer);
    }

    #[test]
    fn free_null_is_a_no_op() {
        free(ptr::null_mut());
        assert_eq!(msize(ptr::null_mut()), 0);
    }

    #[test]
    fn win32_heap_wrappers_use_the_real_allocator() {
        let heap = get_process_heap();
        assert_ne!(heap, 0);
        let block = heap_alloc(heap, HEAP_ZERO_MEMORY, 16);
        assert!(!block.is_null());
        // SAFETY: 16 zeroed bytes were returned.
        unsafe {
            for index in 0..16 {
                assert_eq!(*block.add(index), 0);
            }
        }
        let grown = heap_realloc(heap, HEAP_ZERO_MEMORY, block, 32);
        assert!(!grown.is_null());
        assert_eq!(msize(grown), 32);
        // SAFETY: the grown tail is zeroed by the wrapper.
        unsafe {
            for index in 16..32 {
                assert_eq!(*grown.add(index), 0);
            }
        }
        assert_eq!(heap_free(heap, 0, grown), 1);
        assert!(heap_alloc(0xdead_beef, 0, 8).is_null());

        let global = global_alloc(MEM_ZEROINIT, 8);
        assert_eq!(global_lock(global), global);
        assert_eq!(global_unlock(global), 1);
        assert!(local_free(global).is_null());
    }
}
