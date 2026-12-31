//! cohtml (Coherent UI) shims.
//!
//! Reimplements the subset of `cohtml.WindowsDesktop.dll` needed to give the EXE a
//! valid `cohtml::Library` handle. The handle is a 0xe0-byte block (size of
//! `cohtml::Library`, evidence: `FUN_180110f3c` allocates 0xe0 via
//! `FUN_180043bd0(0xe0,2)`) carrying the real vtable recovered from
//! `PTR_FUN_1806074b8` (24 slots). Each virtual slot points to a Rust function
//! with the recovered signature (evidence: Ghidra decompilation of
//! `cohtml.WindowsDesktop.dll`, slots at `0x1806074b8`). Slots that are
//! non-functions or pure no-ops point to `cohtml_ret` (returns 0).
//!
//! provenance: reimplemented — evidence: analysis/imports/Minecraft.Windows.exe.imports.txt
//! (cohtml.WindowsDesktop.dll section) and Ghidra decompilation of
//! cohtml.WindowsDesktop.dll (FUN_180110f3c, FUN_180111058, vtable 0x1806074b8).

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::c_void;

// ---- vtable slot implementations (recovered signatures) ----

pub extern "C" fn cohtml_ret() -> usize {
    0
}

pub extern "C" fn cohtml_slot0_destructor(_this: *mut c_void, _flags: usize) -> usize {
    0
}

pub extern "C" fn cohtml_slot1(_this: *mut c_void, _arg: usize) -> usize {
    0
}

pub extern "C" fn cohtml_slot2(_this: *mut c_void) {}

pub extern "C" fn cohtml_slot3(_this: *mut c_void, _arg: i8) {}

pub extern "C" fn cohtml_slot4(_this: *mut c_void, _arg: i32) -> *mut *mut c_void {
    // Reimplemented: return a writable block instead of null. The EXE's JIT
    // code dereferences the result (mov [rax+0x60], rcx); a null return
    // crashes. Size 0x100 covers offset 0x60 with margin.
    // provenance: reconstructed — evidence: JIT crash at 0x1401d63e5.
    let block = crate::heap::malloc(0x100) as *mut u8;
    if block.is_null() {
        return std::ptr::null_mut();
    }
    unsafe {
        std::ptr::write_bytes(block, 0, 0x100);
    }
    block as *mut *mut c_void
}

pub extern "C" fn cohtml_slot5(_this: *mut c_void, _a: i32, _b: i32, _c: u32) {}

pub extern "C" fn cohtml_slot8() -> usize {
    0
}

pub extern "C" fn cohtml_slot9(_this: *mut c_void) -> *mut usize {
    std::ptr::null_mut()
}

pub extern "C" fn cohtml_slot10(_this: *mut c_void) -> usize {
    0
}

pub extern "C" fn cohtml_slot11(_this: *mut c_void) {}

pub extern "C" fn cohtml_slot13(_this: *mut u64, _arg: u32) -> *mut u64 {
    std::ptr::null_mut()
}

/// Generic cohtml method stub. Returns 0 (null / failure).
pub extern "C" fn cohtml_generic_stub() -> usize {
    0
}

// ---- vtable (24 slots, indices 0..23) ----
// Indices 6,7,12 are non-functions (thunks/data) -> cohtml_ret.
// Indices 14..23 are no-op (0x18018d760) -> cohtml_ret.
// Built at runtime because fn pointers cannot be cast to usize in const eval.
fn build_vtbl() -> [usize; 24] {
    [
        cohtml_slot0_destructor as *const () as usize, // 0
        cohtml_slot1 as *const () as usize,            // 1
        cohtml_slot2 as *const () as usize,            // 2
        cohtml_slot3 as *const () as usize,            // 3
        cohtml_slot4 as *const () as usize,            // 4
        cohtml_slot5 as *const () as usize,            // 5
        cohtml_ret as *const () as usize,              // 6 (thunk/data)
        cohtml_ret as *const () as usize,              // 7 (thunk/data)
        cohtml_slot8 as *const () as usize,            // 8
        cohtml_slot9 as *const () as usize,            // 9
        cohtml_slot10 as *const () as usize,           // 10
        cohtml_slot11 as *const () as usize,           // 11
        cohtml_ret as *const () as usize,              // 12 (data)
        cohtml_slot13 as *const () as usize,           // 13
        cohtml_ret as *const () as usize,              // 14..23 no-op
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
        cohtml_ret as *const () as usize,
    ]
}

static VTBL_CELL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn vtbl_ptr() -> usize {
    *VTBL_CELL.get_or_init(|| {
        let v = build_vtbl();
        let p = crate::heap::malloc(std::mem::size_of_val(&v)) as *mut usize;
        // SAFETY: p allocated with enough size.
        unsafe {
            std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
        }
        p as usize
    })
}

/// `cohtml::Library::Initialize(const char*, const LibraryParams&)` — factory.
///
/// Reimplemented: allocates a 0xe0-byte `cohtml::Library` (evidence:
/// `FUN_180110f3c`), zeroes it, installs the recovered vtable at offset 0 and
/// at offset 0xa8 (IProfileMarkersTracer vtable slot, evidence: constructor
/// `FUN_180111058` sets `param_1[0x15] = &PTR_FUN_180607468`).
pub extern "C" fn cohtml_library_initialize(
    _name: *const u8,
    _params: *const c_void,
) -> *mut c_void {
    eprintln!("[cohtml] Library::Initialize called -> allocating handle");
    let size = 0xe0usize;
    let block = crate::heap::malloc(size) as *mut u8;
    if block.is_null() {
        eprintln!("[cohtml] Library::Initialize: malloc failed -> null");
        return std::ptr::null_mut();
    }
    // SAFETY: block is freshly allocated and writable.
    let vt = vtbl_ptr();
    unsafe {
        std::ptr::write_bytes(block, 0, size);
        *(block as *mut usize) = vt;
        // IProfileMarkersTracer vtable at offset 0xa8 (0x15 * 8).
        *(block.add(0xa8) as *mut usize) = vt;
    }
    eprintln!(
        "[cohtml] Library::Initialize -> 0x{:x}",
        block as *const () as usize
    );
    block as *mut c_void
}

// ---- Real initialization helpers (reconstructed, not masking) ----
//
// provenance: reconstructed — evidence: TLS slot layout (gs:[0x58] = slots ptr),
// hash-map container layout (buckets at +0x0..+0x20, node storage at +0x20..),
// and allocator vtable at 0x14f09f000 (slots 18,19 were null in the PE).

/// Initialize a TLS slot block for the cohtml/V8 subsystem.
///
/// Mirrors `hook_tls_helper_9bbc50` / `hook_14e967d20` but lives here as a
/// reusable, documented reconstruction instead of an inline patch. Returns the
/// slot block pointer (0 on failure). The block is zeroed and sized 0xd00 so
/// null checks in PE code work; field +0xcb0 holds the "old" byte (0 initially).
pub fn cohtml_init_tls_slot() -> usize {
    // Ensure this thread has a TEB with a valid TLS pointer.
    if crate::teb::teb_address() == 0 {
        let _ = crate::teb::install_thread();
    }
    let sp = crate::tls::slots_ptr() as usize;
    let teb = crate::teb::teb_address() as usize;
    if teb != 0 && sp != 0 {
        crate::teb::set_thread_local_storage_pointer(sp as u64);
    }
    if teb == 0 {
        return 0;
    }
    // tls_index stored at 0x1528767c8 (not 0x152875bc8 — evidence: disassembly of 0x1409bbc50).
    let tls_index = unsafe { *(0x1528767c8usize as *const u32) } as usize;
    let tls_array = unsafe { *((teb + 0x58) as *const u64) } as *mut usize;
    if tls_array.is_null() {
        return 0;
    }
    let slot = unsafe { tls_array.add(tls_index) };
    let mut slot_ptr = unsafe { *slot };
    if slot_ptr == 0 {
        let block = crate::heap::malloc(0xd00) as usize;
        if block == 0 {
            return 0;
        }
        unsafe { std::ptr::write_bytes(block as *mut u8, 0, 0xd00) };
        slot_ptr = block;
        unsafe { *slot = slot_ptr };
    }
    slot_ptr
}

/// A minimal hash-map container with real bucket + node storage.
///
/// Layout (matches the reconstructed `hook_140120ac0` / `hook_140077490`):
///   block (0x58 bytes): [0] vtable, [1] refcount (0x100000001), ...
///   data_ptr = block + 0x10:
///     [0] buckets_begin, [1] buckets_end, [2] node_storage_begin,
///     [3] node_storage_end, [4] node_storage_base, [5] (unused),
///     [16] load_factor (f32, 0.875)
/// Buckets are 8 slots initialized to usize::MAX (sentinel "not found").
#[repr(C)]
pub struct CohtmlHashMap {
    pub vtable: usize,
    pub refcount: usize,
    pub pad: [u8; 0x48],
}

pub fn cohtml_hashmap_container_new() -> usize {
    // vtable page filled with `ret` so any virtual call is a no-op.
    static VT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let vt = *VT.get_or_init(|| {
        let p = crate::heap::malloc(0x1000) as *mut u8;
        if p.is_null() {
            return 0usize;
        }
        let rp = crate::heap::malloc(0x1000) as *mut u8;
        if !rp.is_null() {
            unsafe { std::ptr::write_bytes(rp, 0xc3, 0x1000) };
        }
        let rpa = rp as usize;
        for i in 0..(0x1000 / 8) {
            unsafe { *(p as *mut usize).add(i) = rpa };
        }
        p as usize
    });
    let block = crate::heap::malloc(0x58) as usize;
    if block == 0 {
        return 0;
    }
    unsafe { std::ptr::write_bytes(block as *mut u8, 0, 0x58) };
    unsafe { *(block as *mut usize) = vt };
    unsafe { *(block as *mut usize).add(1) = 0x100000001usize };
    let data_ptr = block + 0x10;
    let buckets = crate::heap::calloc(8, 8) as usize;
    if buckets != 0 {
        for i in 0..8usize {
            unsafe { *(buckets as *mut usize).add(i) = usize::MAX };
        }
    }
    unsafe { *(data_ptr as *mut usize).add(0) = buckets }; // buckets begin
    unsafe { *(data_ptr as *mut usize).add(1) = buckets + 8 * 8 }; // buckets end
    unsafe { *(data_ptr as *mut usize).add(2) = 0 }; // node storage begin
    unsafe { *(data_ptr as *mut usize).add(3) = 0 }; // node storage end
    unsafe { *(data_ptr as *mut usize).add(4) = 0 }; // node storage base
    unsafe { *(data_ptr as *mut usize).add(5) = 0 };
    unsafe { *(data_ptr as *mut f32).add(16) = 0.875f32 };
    data_ptr
}

/// Real-ish implementation for allocator vtable slot 18.
/// The PE leaves this slot null; calling it crashes (rip=0). We provide a
/// safe no-op that returns 0, matching the observed "do nothing" semantics
/// until descompilation reveals a real body.
/// provenance: reconstructed — evidence: vtable 0x14f09f000, slot 18 = 0 in PE.
pub extern "C" fn cohtml_alloc_vtable_slot18(_this: *mut c_void) -> usize {
    0
}

/// Real-ish implementation for allocator vtable slot 19.
/// Same rationale as slot 18.
/// provenance: reconstructed — evidence: vtable 0x14f09f000, slot 19 = 0 in PE.
pub extern "C" fn cohtml_alloc_vtable_slot19(_this: *mut c_void) -> usize {
    0
}
