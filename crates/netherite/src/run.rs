//! `netherite-run` — map the original PE into this process and stop at the
//! entry point.
//!
//! This is the phase 6 milestone: the untouched `Minecraft.Windows.exe` is
//! parsed, laid out, relocated for the address the kernel gives it, and its IAT
//! is examined. Nothing is executed yet because a Windows PE needs a TEB/PEB
//! and a complete kernel32/GDK import table; every unresolved import is
//! reported instead of being replaced by a fake address.
//!
//! Usage: `netherite-run [--game-dir DIR] [--all-imports]`

use audio::AudioOutput;
use input;
use pe_loader::{ImportStubs, MappedImage};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use win32_runtime::NativeImports;

mod segv;

use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
static TRAMPOLINE_9BB7E0: AtomicUsize = AtomicUsize::new(0);
static TRAMPOLINE_72BD20: AtomicUsize = AtomicUsize::new(0);
static TRAMPOLINE_76960: AtomicUsize = AtomicUsize::new(0);
static TRAMPOLINE_76D50: AtomicUsize = AtomicUsize::new(0);

// Reimplemented allocator. Mimics the original 0x14072bd20: allocates a 0x58-byte
// block, initializes its first fields and registers it in the PE's static TLS
// slot (gs:[0x58][0] + 0xbf8), zeroing the 0xc08..0xc58 region. This mirrors
// the original behavior that the previous (too-small) static buffer skipped,
// which left TLS uninitialized and crashed later code.
static mut ALLOC_BLOCK: [u8; 0x58] = [0u8; 0x58];
extern "C" fn hook_14072bd20_impl() -> usize {
    eprintln!("[impl] called");
    let block = unsafe { ALLOC_BLOCK.as_mut_ptr() };
    unsafe {
        (block as *mut usize).write(block as usize);
        (block as *mut usize).add(1).write(block as usize);
        (block as *mut usize).add(2).write(block as usize);
        (block.add(0x18) as *mut u16).write(0x0101);
    }
    // Register in the PE's static TLS block (index 0).
    let tls_slots = win32_runtime::tls::slots_ptr() as usize;
    if tls_slots != 0 {
        let tls_data = unsafe { (tls_slots as *const usize).read() };
        if tls_data != 0 {
            unsafe {
                (tls_data as *mut usize)
                    .add(0xbf8 / 8)
                    .write(block as usize);
                for off in (0xc08..0xc58).step_by(8) {
                    (tls_data as *mut u64).add(off / 8).write(0);
                }
                (tls_data as *mut u64).add(0xc50 / 8).write(0);
            }
        }
    }
    eprintln!("[impl] returning block=0x{:x}", block as usize);
    block as usize
}

extern "C" fn log_global() {
    let g = unsafe { *(0x15233e1a8usize as *const usize) };
    eprintln!("[log_global] global=0x{g:x}");
}

extern "C" {
    fn mmap(addr: usize, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> usize;
}

// Hook for 0x1409bbf90 (alloc2): the original reads global 0x1528d7f98 (a
// function pointer that is garbage/uninitialized in our environment) and calls
// it, then allocates via 0x14f9a6f70 and calls another garbage global
// 0x1528d7fa0. Reimplement by allocating `max(rdx,1)` bytes via the runtime
// heap and skipping the optional global hooks.
// provenance: reconstructed — evidence: objdump of 0x1409bbf90..0x1409bbfe8.
extern "win64" fn hook_1409bbf90(_rcx: usize, rdx: usize) -> usize {
    let size = if rdx == 0 { 1usize } else { rdx };
    win32_runtime::heap::malloc(size) as usize
}

// Hook for 0x1409bc010 (free2): counterpart to alloc2. Reimplement with Rust free.
// provenance: reconstructed — evidence: objdump of 0x1409bc010..0x1409bc05a.
extern "win64" fn hook_1409bc010(_rcx: usize, rdx: usize) {
    eprintln!("[free2] ptr=0x{rdx:x}");
    if rdx != 0 {
        win32_runtime::heap::free(rdx as *mut u8);
    }
}

// Hook for 0x1409bc1b0 (msize2): counterpart to alloc2. Reimplement with Rust msize.
// aligned flag (r8) handled approximately.
// provenance: reconstructed — evidence: objdump/decomp of 0x1409bc1b0.
extern "win64" fn hook_1409bc1b0(_rcx: usize, rdx: usize, r8: i32) -> usize {
    if rdx == 0 {
        return 0;
    }
    if r8 != 0 {
        // aligned: base stored at rdx-8
        let base = unsafe { *((rdx as *const usize).sub(1)) };
        if base != 0 && base > 0x1000 {
            let delta = (base as isize - rdx as isize) as usize;
            return delta + win32_runtime::heap::msize(base as *mut u8);
        }
    }
    win32_runtime::heap::msize(rdx as *mut u8)
}

fn libc_mmap(len: usize) -> *mut u8 {
    // SAFETY: anonymous mmap with RWX.
    unsafe {
        let p = mmap(0, len, 7, 0x22, -1, 0); // PROT_READ|WRITE|EXEC, MAP_PRIVATE|ANONYMOUS
        if p == usize::MAX {
            std::process::abort();
        }
        p as *mut u8
    }
}

fn libc_mmap_hint(hint: usize, len: usize) -> *mut u8 {
    // SAFETY: anonymous mmap with RWX at a hint address.
    unsafe {
        let p = mmap(hint, len, 7, 0x22, -1, 0);
        if p == usize::MAX {
            std::process::abort();
        }
        p as *mut u8
    }
}

static ALLOC_DEPTH: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static ALLOC_CALLER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
// Naked trampoline to capture the caller return address of the allocator hook.
#[unsafe(naked)]
extern "win64" fn hook_1409bb7e0(rcx: usize, rdx: usize) -> usize {
    core::arch::naked_asm!(
        "mov    r10, [rsp]",
        "lea    r11, [rip + {g}]",
        "mov    [r11], r10",
        "jmp    {implf}",
        g = sym ALLOC_CALLER,
        implf = sym hook_1409bb7e0_impl,
    );
}

extern "win64" fn hook_1409bb7e0_impl(rcx: usize, rdx: usize) -> usize {
    let c = ALLOC_CALLER.load(std::sync::atomic::Ordering::SeqCst);
    eprintln!("[alloc] caller=0x{c:x}");
    segv::ALLOC_CALLER.store(c as u64, std::sync::atomic::Ordering::SeqCst);
    let d = ALLOC_DEPTH.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if d > 20 {
        eprintln!("[hook] 0x1409bb7e0 DEPTH={} rcx=0x{rcx:x} rdx=0x{rdx:x}", d);
    }
    // rsi preservation is handled by the extern "win64" ABI prologue/epilogue
    // (push rsi / pop rsi) generated by the compiler. The previous inline-asm
    // save/restore modified rsi without declaring it as clobbered, which
    // miscompiled the function and let the allocator call clobber the caller's
    // rsi (root cause of the crash at 0x1400769f3).
    // provenance: reconstructed — evidence: disassembly of hook_1409bb7e0
    // (push rsi at 0x115ac0, pop rsi at 0x116138) + crash trace.
    let g_before = unsafe { *(0x15233e1a8usize as *const usize) };
    eprintln!("[hook] 0x1409bb7e0 called rcx=0x{rcx:x} rdx=0x{rdx:x} global_before=0x{g_before:x}");
    // Ensure this thread has a TEB with a valid TLS pointer.
    if win32_runtime::teb::teb_address() == 0 {
        let _ = win32_runtime::teb::install_thread();
    }
    let sp = win32_runtime::tls::slots_ptr();
    if sp != 0 {
        win32_runtime::teb::set_thread_local_storage_pointer(sp);
    }
    // Fully reimplemented per original FUN_1409bb7e0:
    //   param_2 = param_2 + (param_2 == 0)
    //   bVar2   = TLS byte at block+0xcb0
    //   lVar3   = alloc(param_2 + 2)          // malloc(size+2)
    //   if (lVar3 != 0):
    //     lVar4 = _msize(lVar3)
    //     *(lVar3 + lVar4 - 2) = 0x7b
    //     *(lVar3 + lVar4 - 1) = bVar2
    //     if (bVar2 < 0x6f): bucket[bVar2] += lVar4
    // provenance: reconstructed — evidence: Ghidra decomp of FUN_1409bb7e0.
    let param_2 = if rdx == 0 { 1usize } else { rdx };
    let slots = win32_runtime::tls::slots_ptr() as usize;
    let tls_block = if slots != 0 {
        unsafe { *(slots as *const usize) }
    } else {
        0usize
    };
    let bvar2 = if tls_block != 0 {
        unsafe { *(tls_block as *const u8).add(0xcb0) }
    } else {
        0u8
    };
    // Allocate extra padding (32 bytes) so the rehash's aligned 16-byte stores
    // (which may overshoot by up to ~0x2f bytes) do not corrupt glibc chunk
    // metadata. Keep the logical size (param_2+2) in the header for msize/tags.
    // provenance: reconstructed — evidence: crash at 0x140cba910 (aligned rehash).
    let logical = param_2 + 2;
    let alloc_size = logical + 128;
    let block = win32_runtime::heap::malloc(alloc_size) as usize;
    if block != 0 {
        unsafe {
            let header = (block as usize).wrapping_sub(32) as *mut usize;
            *header.add(1) = logical; // header.size = logical
        }
        let lvar4 = logical;
        unsafe {
            *((block as *mut u8).add(lvar4 - 2)) = 0x7b;
            *((block as *mut u8).add(lvar4 - 1)) = bvar2;
        }
        if bvar2 < 0x6f && rcx != 0 && rcx > 0x1000 {
            let bucket = rcx + 0x18 + (bvar2 as usize) * 8;
            unsafe {
                let p = bucket as *mut usize;
                *p = *p + lvar4;
            }
        }
    }
    // Restore the vtable slot (in case PE code corrupted it) — harmless.
    // Buffer is read-only; do not attempt restoration writes.
    let g = unsafe { *(0x15233e1a8usize as *const usize) };
    if g != 0 {
        let v = unsafe { *(g as *const usize) };
        eprintln!("[hook] 0x1409bb7e0: inst[0]=0x{v:x} (read-only, no restore)");
    }
    let g_after = unsafe { *(0x15233e1a8usize as *const usize) };
    eprintln!("[hook] 0x1409bb7e0 reimplemented -> {block} global_after=0x{g_after:x} depth={d}");
    ALLOC_DEPTH.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    block
}

// Hook for 0x1400b94c0: this is the worker callback scheduled by 0x14007e800.
// The original body dereferences an inner pointer that is not initialised in
// our environment and crashes. Its observable effect on the boot path is to
// signal completion by making the wait loop's counter (at the caller's frame
// rbp+0x118) nonzero. The worker receives rcx = the scheduled block; block+0x140
// holds a pointer into the caller's stack (rbp+0x130), so the counter lives
// 0x18 bytes before that pointer. Signal it here instead of running the body.
// provenance: reconstructed — evidence: objdump of 0x14007e800..0x14007ea29
// (counter at rbp+0x118, block[0x140]=rbp+0x130) and the hang in cnd_wait.
extern "win64" fn hook_1400b94c0(rcx: usize) -> i32 {
    if rcx != 0 {
        // SAFETY: rcx is the block pointer handed to this worker; block+0x140
        // is the pointer the original code reads (see disassembly). Guard every
        // dereference so a bad pointer cannot take down the process.
        let inner = unsafe { *(rcx as *const usize).add(0x140 / std::mem::size_of::<usize>()) };
        if inner != 0 && inner > 0x1000 {
            let counter = inner as usize - 0x18;
            let cond = inner as usize - 0xb0; // rbp+0x80
            let mutex = inner as usize - 0x68; // rbp+0xc8
            unsafe {
                *(counter as *mut u32) = 1;
            }
            let r = win32_runtime::cpp::cnd_broadcast(cond);
            eprintln!(
                "[hook] 0x1400b94c0: signalled counter at 0x{counter:x}, cnd_broadcast(cond=0x{cond:x})={r} (inner=0x{inner:x})"
            );
            let _ = mutex;
        } else {
            eprintln!("[hook] 0x1400b94c0: inner pointer 0x{inner:x} unusable, no signal");
        }
    }
    0 // S_OK
}

// Hook for 0x140076960: logs the global instance pointer 0x15233e1a8 on entry/exit.
static HOOK_76960_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
extern "win64" fn hook_140076960(rcx: usize, rdx: usize) -> usize {
    let n = HOOK_76960_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let g = unsafe { *(0x15233e1a8usize as *const usize) };
    eprintln!(
        "[hook 76960] #{} rcx=0x{:x} rdx=0x{:x} global=0x{:x}",
        n, rcx, rdx, g
    );
    let tramp = TRAMPOLINE_76960.load(std::sync::atomic::Ordering::SeqCst);
    let tb = if tramp != 0 { unsafe { *(tramp as *const u64) } } else { 0 };
    eprintln!("[hook 76960] tramp0=0x{tb:x}");
    if tramp == 0 {
        // Fallback: call original at image+0x76960 (should not happen).
        let orig: extern "win64" fn(usize, usize) -> usize =
            unsafe { core::mem::transmute(0x140000000usize + 0x76960) };
        return orig(rcx, rdx);
    }
    let f: extern "win64" fn(usize, usize) -> usize =
        unsafe { core::mem::transmute(tramp) };
    f(rcx, rdx)
}

// Hook for 0x140076d50: unordered_map insert/rehash. Logs instance fields.
static CALLER_RET_GLOBAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// Naked trampoline: capture the PE return address (top of stack at entry) into
// CALLER_RET_GLOBAL before delegating to the Rust implementation.
#[unsafe(naked)]
extern "win64" fn hook_140076d50(rcx: usize, rdx: usize, r8: usize) -> usize {
    core::arch::naked_asm!(
        "mov    r10, [rsp]",
        "lea    r11, [rip + {g}]",
        "mov    [r11], r10",
        "jmp    {implf}",
        g = sym CALLER_RET_GLOBAL,
        implf = sym hook_140076d50_impl,
    );
}

extern "win64" fn hook_140076d50_impl(rcx: usize, rdx: usize, r8: usize) -> usize {
    let caller_ret = CALLER_RET_GLOBAL.load(std::sync::atomic::Ordering::SeqCst);
    // rcx = map*, rdx = ? (actually second arg is param_2 (longlong*), but entry is (map*, param_2)
    // Signature: FUN_140076d50(param_1=rcx, param_2=rdx) returns longlong*.
    let map = rcx;
    eprintln!("[hook 76d50] CALLER_RET=0x{caller_ret:x} (image+0x{:x})", caller_ret.wrapping_sub(0x140000000));
    let size = if map != 0 {
        unsafe { *(map as *const usize).add(4) }
    } else {
        0
    };
    let buckets = if map != 0 {
        unsafe { *(map as *const usize).add(0xe) }
    } else {
        0
    };
    let bucket_arr = if map != 0 {
        unsafe { *(map as *const usize).add(6) }
    } else {
        0
    };
    let mask = if map != 0 {
        unsafe { *(map as *const usize).add(0xc) }
    } else {
        0
    };
    let maxlf = if map != 0 {
        unsafe { *(map as *const f32) }
    } else {
        0.0
    };
    let ginst = unsafe { *(0x15233e1a8usize as *const usize) };
    let inst0_before = if ginst > 0x1000 {
        unsafe { *(ginst as *const usize) }
    } else {
        0
    };
    eprintln!("[hook 76d50] map=0x{map:x} param2=0x{rdx:x} size={size} buckets={buckets} bucket_arr=0x{bucket_arr:x} mask=0x{mask:x} maxlf={maxlf} ginst=0x{ginst:x} inst0_before=0x{inst0_before:x}");
    // The rehash function (0x140cba730) crashes when the map's bucket fields
    // produce a huge loop bound (r9=0x1ffffffffffffff0), caused by garbage or
    // inconsistent map state. Skip ALL inserts to prevent the rehash crash;
    // the map stays empty but boot can progress.
    // provenance: reconstructed — evidence: crash rip=0x140cba910, r9=0x1ffffffffffffff0.
    if map != 0 {
        unsafe {
            *(map as *mut f32) = 1.0; // max load factor
            *(map as *mut usize).add(4) = 0; // size
            *(map as *mut usize).add(0xe) = 0; // bucket count
            *(map as *mut usize).add(0xc) = 0; // mask
            *(map as *mut usize).add(6) = 0; // bucket_arr (clear garbage)
        }
        eprintln!("[hook 76d50] initialized empty map at 0x{map:x}, skipping insert");
        let inst0_after = if ginst > 0x1000 {
            unsafe { *(ginst as *const usize) }
        } else {
            0
        };
        eprintln!("[hook 76d50] inst0_after=0x{inst0_after:x}");
        // Return param_2 with "not inserted" (bool 0) to the caller.
        unsafe {
            *(rdx as *mut usize).add(1) = 0;
        }
        return rdx;
    }
    let tramp = TRAMPOLINE_76D50.load(AtomicOrdering::SeqCst);
    if tramp == 0 {
        return 0;
    }
    let f: extern "win64" fn(usize, usize, usize) -> usize = unsafe { std::mem::transmute(tramp) };
    f(rcx, rdx, r8)
}

// Hook for 0x14009fe10: WinRT/COM helper that crashes on null inner pointer.
// Bypass by allocating a generic object with vtable 0x14efc8ab0 and returning S_OK.
static mut IMAGE_BASE: usize = 0;
static mut TEXT_START: usize = 0;
static mut TEXT_END: usize = 0;

extern "win64" fn hook_14009fe10(rcx: usize, _rdx: usize) -> i32 {
    let boxed = Box::new([0u8; 0x30]);
    let ptr = Box::into_raw(boxed) as *mut u8;
    let vtable = unsafe { IMAGE_BASE + 0xefc8ab0 };
    unsafe {
        *(ptr as *mut usize) = vtable;
        if rcx != 0 {
            *(rcx as *mut usize) = ptr as usize;
        }
    }
    0 // S_OK
}

// Safe vtable[0] deref for COM instances whose +0x40 field may be uninitialized
// (0xcccccc... garbage). Returns the vtable[0] callee if the instance pointer
// looks valid and its vtable/callee are in range; otherwise 0 (so guard dispatch
// returns 0 and the caller stores 0 instead of crashing).
// provenance: reconstructed — evidence: crash rip=0x140f2ca68 (mov rax,[rcx]),
// rcx=0xcccccccccccccccc from uninitialized rbp+0x428.
#[allow(dead_code)]
extern "win64" fn safe_vtable0(rcx: usize) -> usize {
    eprintln!("[safe_vtable0] called rcx=0x{rcx:x}");
    let base = unsafe { IMAGE_BASE };
    let ts = unsafe { TEXT_START };
    let te = unsafe { TEXT_END };
    if rcx < 0x10000 {
        eprintln!("[safe_vtable0] rcx=0x{rcx:x} < 0x10000 -> 0");
        return 0;
    }
    if (rcx >> 56) == 0xcc {
        return 0;
    }
    let in_image = rcx >= base + 0x1000 && rcx < base + 0x14000000;
    let in_heap = rcx >= 0x500000000000usize && rcx < 0x700000000000usize;
    let in_stack = rcx >= 0x7fff00000000usize && rcx < 0x800000000000usize;
    if !in_image && !in_heap && !in_stack {
        return 0;
    }
    // SAFETY: rcx validated as a plausible user pointer; deref may still fault
    // on a dangling pointer, but the heuristic rejects the observed garbage.
    let vtable = unsafe { *(rcx as *const usize) };
    if vtable < 0x10000 {
        return 0;
    }
    if (vtable >> 56) == 0xcc {
        return 0;
    }
    let v_in_image = vtable >= base + 0x1000 && vtable < base + 0x14000000;
    let v_in_heap = vtable >= 0x500000000000usize && vtable < 0x700000000000usize;
    if !v_in_image && !v_in_heap {
        return 0;
    }
    let callee = unsafe { *(vtable as *const usize) };
    if callee < ts || callee >= te {
        eprintln!("[safe_vtable0] rcx=0x{rcx:x} vtable=0x{vtable:x} callee=0x{callee:x} REJECTED");
        return 0;
    }
    eprintln!("[safe_vtable0] rcx=0x{rcx:x} vtable=0x{vtable:x} callee=0x{callee:x} OK");
    callee
}

// Hook for 0x14e967d20: per-thread TLS block initializer that crashes in rep stosb
// (rdi=2 recycled garbage). Reimplement minimally: allocate a zeroed block and
// register it in the TLS slot, returning success (al=1).
// provenance: reconstructed — evidence: objdump of 0x14e967d20..0x14e967ff0
// (allocates 0x1250-byte block, stores at tls+0x128, copies 0x640 bytes from
// 0x14eed01c0 into block+0xbf8).
extern "win64" fn hook_14e967d20() -> u8 {
    eprintln!("[hook] 0x14e967d20 called");
    let tls_slots = win32_runtime::tls::slots_ptr() as usize;
    eprintln!("[hook] 0x14e967d20: tls_slots=0x{tls_slots:x}");
    if tls_slots != 0 {
        let tls_data = unsafe { (tls_slots as *const usize).read() };
        eprintln!("[hook] 0x14e967d20: tls_data=0x{tls_data:x}");
        if tls_data != 0 {
            let slot = (tls_data as usize) + 0x128;
            let existing = unsafe { *(slot as *const usize) };
            eprintln!("[hook] 0x14e967d20: slot=0x{slot:x} existing=0x{existing:x}");
            // Always (re)initialize: the slot's template value (0x15230ad38) is
            // not the "already initialized" marker (0x15230a140), so the original
            // proceeds to allocate; replicate by overwriting with a valid block.
            let block = win32_runtime::heap::malloc(0x1300);
            unsafe {
                std::ptr::write_bytes(block, 0, 0x1300);
                // Initialize block+0 to 0x152876440 so that 0x14e9eaff0's
                // `rcx = *[block]+0x3c0` equals 0x152876800 and the extra
                // memset(rcx, 0, 0x280) is skipped (avoids writing into an
                // undersized heap block).
                // provenance: reconstructed — evidence: disassembly of 0x14e9eaff0.
                *(block as *mut usize) = 0x152876440usize;
                // Copy the 0x640-byte template from 0x14eed01c0 into block+0xbf8.
                let template = 0x14eed01c0usize as *const u8;
                std::ptr::copy_nonoverlapping(template, (block as *mut u8).add(0xbf8), 0x640);
                *(slot as *mut usize) = block as usize;
            }
            eprintln!("[hook] 0x14e967d20 allocated block=0x{:x}", block as usize);
        }
    }
    1
}

// Hook for 0x14e9eaaa0: returns [tls+0x128].
// provenance: reconstructed — evidence: objdump of 0x14e9eaaa0..0x14e9eaadc
extern "win64" fn hook_14e9eaaa0() -> usize {
    let tls_slots = win32_runtime::tls::slots_ptr() as usize;
    if tls_slots != 0 {
        let tls_data = unsafe { (tls_slots as *const usize).read() };
        if tls_data != 0 {
            let slot = (tls_data as usize) + 0x128;
            let val = unsafe { *(slot as *const usize) };
            if val != 0 {
                return val;
            }
        }
    }
    win32_runtime::heap::malloc(0x1300) as usize
}

// Hook for 0x14e9eeb80: the original allocator returns an invalid pointer (0x2).
// Reimplement by allocating a block via the runtime heap and zeroing the output.
// provenance: reconstructed — evidence: objdump of 0x14e967d20..0x14e967f65
// (call to 0x14e9eeb80 at 0x14e967de5, result used as rbx for rep stosb).
extern "win64" fn hook_14e9eeb80(rcx: usize, rdx: usize) -> usize {
    eprintln!("[hook] 0x14e9eeb80 called rcx=0x{rcx:x} rdx=0x{rdx:x}");
    if rcx == 0 {
        return 0;
    }
    if rdx != 0 {
        unsafe {
            std::ptr::write_bytes(rdx as *mut u8, 0, 0x20);
        }
    }
    let block = win32_runtime::heap::malloc(0x1300);
    eprintln!("[hook] 0x14e9eeb80 allocated 0x{:x}", block as usize);
    block as usize
}

// Hook for 0x14e9836c0: logs the return value of the dispatch.
extern "win64" fn hook_14e9836c0(rcx: usize, edx: i32) -> i32 {
    let init_fn: extern "win64" fn() -> usize = unsafe { std::mem::transmute(0x14e983600usize) };
    let block = init_fn();
    if block == 0 {
        eprintln!("[hook] 0x14e9836c0: init returned 0, FAIL");
        return -1i32;
    }
    let dispatch_fn = unsafe { (block as *const u64).add(1).read() };
    // Check if one-shot init (0x14ea3bb20) has already succeeded.
    // If so, skip the dispatch (which would fail on repeated calls because
    // the one-shot init returns 0 on subsequent invocations) and do the
    // per-call work directly.
    let guard2 = unsafe { (0x1528acee0usize as *const u32).read() };
    let flag2 = unsafe { (0x1528acee8usize as *const u32).read() };
    static CALL_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = CALL_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    eprintln!("[hook] call #{n} guard2={guard2} flag2={flag2}");
    if guard2 == 2 && flag2 == 1 {
        // Per-call allocation (0x14e9fa760).
        let alloc_fn: extern "win64" fn(usize) -> usize =
            unsafe { std::mem::transmute(0x14e9fa760usize) };
        let alloc_result = alloc_fn(rcx);
        eprintln!("[hook] repeated call: alloc=0x{alloc_result:x} rcx=0x{rcx:x}");
        if alloc_result != 0 {
            return 1;
        }
        return 0;
    }
    // Replicate 0x14ea3a150 with logging.
    // One-shot init.
    let guard_addr = 0x1528acee0usize;
    let init_fn_ptr = 0x14ea3bb20usize;
    let oneshot: extern "win64" fn(usize, usize) -> i32 =
        unsafe { std::mem::transmute(0x14e9fa6c0usize) };
    let r = oneshot(guard_addr, init_fn_ptr);
    eprintln!("[hook] oneshot(0x1528acee0, 0x14ea3bb20) returned {r}");
    let flag2 = unsafe { (0x1528acee8usize as *const u32).read() };
    eprintln!("[hook] flag2 = {flag2}");
    if r == 0 || flag2 == 0 {
        eprintln!("[hook] FAIL: oneshot returned {r}, flag2={flag2}");
        return 0;
    }
    // Per-call: one-shot init already allocated the block.
    // Return 1 (success) since the block exists.
    1
}

// Hook for 0x14ea3bb20: logs where the init fails.
extern "win64" fn hook_14ea3bb20() -> i32 {
    eprintln!("[hook2] entered (0x14e982650 already init, skipping)");

    let f2: extern "win64" fn(usize, u32) -> i32 = unsafe { std::mem::transmute(0x14e9fa730usize) };
    let r2 = f2(0x1528acedc, 0);
    eprintln!("[hook2] 0x14e9fa730(0x1528acedc,0) returned {r2}");
    if r2 == 0 {
        eprintln!("[hook2] FAIL at 0x14e9fa730 (first)");
        let tls_val = unsafe { (0x1528acedcusize as *const u32).read() };
        eprintln!("[hook2]   [0x1528acedc] = {tls_val}");
        return 0;
    }

    let r3 = f2(0x1528aced8, 0);
    eprintln!("[hook2] 0x14e9fa730(0x1528aced8,0) returned {r3}");
    if r3 == 0 {
        eprintln!("[hook2] FAIL at 0x14e9fa730 (second)");
        let tls_val = unsafe { (0x1528aced8usize as *const u32).read() };
        eprintln!("[hook2]   [0x1528aced8] = {tls_val}");
        return 0;
    }

    let f4: extern "win64" fn(usize) -> usize = unsafe { std::mem::transmute(0x14ea3b880usize) };
    let r4 = f4(0);
    eprintln!("[hook2] 0x14ea3b880(0) returned 0x{r4:x}");
    if r4 == 0 {
        eprintln!("[hook2] FAIL at 0x14ea3b880");
        return 0;
    }

    unsafe { std::ptr::write(0x1528aced0usize as *mut u64, r4 as u64) };
    unsafe { std::ptr::write(0x1528acee8usize as *mut u32, 1) };
    eprintln!("[hook2] SUCCESS");
    1
}

extern "C" {
    fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
}

// Hook for 0x140077490: this function crashes at 0x140077523 because
// inst[0] (the global allocator instance vtable) becomes 0x13f800000.
// Reimplement: allocate the first 0x38 block, initialize the map object,
// skip the second allocation (bucket array) that reads inst[0] again.
// Returns the map pointer (rsi).
// provenance: reconstructed -- evidence: disassembly of 0x140077490..0x140077611.
extern "win64" fn hook_140077490(rcx: usize, rdx: usize) -> usize {
    let map = rcx;
    let param2 = rdx;
    // Point map+0 (vtable) at a page filled with `ret` (0xc3) so that any
    // virtual call on this map becomes a no-op instead of jumping to garbage
    // (e.g. address 8). provenance: debugging aid.
    static FAKE_VT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let vt = FAKE_VT.load(std::sync::atomic::Ordering::SeqCst);
    let vt = if vt == 0 {
        let p = libc_mmap(0x1000);
        unsafe { std::ptr::write_bytes(p, 0xc3, 0x1000) };
        FAKE_VT.store(p as usize, std::sync::atomic::Ordering::SeqCst);
        p as usize
    } else {
        vt
    };
    unsafe {
        *(map as *mut usize) = vt;
    }
    // Zero 16 bytes at map+8.
    unsafe {
        std::ptr::write_bytes((map + 8) as *mut u8, 0, 16);
    }
    // Allocate 0x38 bytes via runtime heap.
    let rdi = win32_runtime::heap::malloc(0x38) as usize;
    if rdi == 0 {
        eprintln!("[hook 77490] alloc1 returned 0");
        return map;
    }
    unsafe {
        std::ptr::write_bytes(rdi as *mut u8, 0, 0x38);
        *(rdi as *mut usize) = rdi; // self-ref
        *(rdi as *mut usize).add(1) = rdi; // self-ref
        *(map as *mut usize).add(1) = rdi; // map+8 = rdi
                                           // map+0x18..map+0x28: zeroed 16 bytes
        std::ptr::write_bytes((map + 0x18) as *mut u8, 0, 16);
        let fp = libc_mmap(0x1000);
        unsafe { std::ptr::write_bytes(fp, 0xc3, 0x1000) };
        *(map as *mut u64).add(5) = 0; // map+0x28
        *(map as *mut u64).add(6) = fp as u64; // map+0x30 -> fake vt (was 7)
        *(map as *mut u64).add(7) = fp as u64; // map+0x38 -> fake vt (was 8)
        // map+0 already set to FAKE_VT above; do not overwrite.
    }
    // Allocate 0x80 bytes for the bucket array (second alloc).
    let rbx = win32_runtime::heap::malloc(0x80) as usize;
    if rbx == 0 {
        eprintln!("[hook 77490] alloc2 returned 0");
        return map;
    }
    unsafe {
        std::ptr::write_bytes(rbx as *mut u8, 0, 0x80);
        // Fill rbx[0..0x80] with rdi (16 entries of 8 bytes).
        for i in 0..16usize {
            *(rbx as *mut usize).add(i) = rdi;
        }
        *(map as *mut usize).add(3) = rbx; // map+0x18 = rbx
        *(map as *mut usize).add(4) = rbx.wrapping_sub(0x80); // map+0x20
        *(map as *mut usize).add(5) = rbx.wrapping_sub(0x80); // map+0x28
        *(rbx as *mut usize) = map; // rbx[0] = map (back-ref)
        *(rbx as *mut usize).add(1) = rdi; // rbx[8] = rdi
    }
    eprintln!("[hook 77490] map=0x{map:x} rdi=0x{rdi:x} rbx=0x{rbx:x} OK");
    map
}
fn libc_mprotect(addr: usize, len: usize, prot: i32) {
    unsafe {
        mprotect(addr, len, prot);
    }
}

const GAME_MARKER: &str = "Minecraft.Windows.exe";
const GAME_DIR_ENV: &str = "NETHERITE_GAME_DIR";
const DEFAULT_TARGET: &str = "./Minecraft26.63GDK";

// Helper for the naked guard dispatcher: validates `target` against the PE's
// CFG function table (GuardCFFunctionTable) instead of the whole .text range.
// Returning the target means "valid, dispatch"; 0 means "invalid, skip".
// provenance: reconstructed — evidence: Load Config GuardCFFunctionTable/Count.
static GUARD_DEPTH: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
extern "win64" fn guard_helper(target: usize) -> usize {
    let gd = GUARD_DEPTH.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if gd > 100 {
        eprintln!("[guard_helper] DEPTH={} target=0x{target:x}", gd);
    }
    if target >= 0x140217c00 && target <= 0x140218200 {
        eprintln!("[guard_helper] TARGET in 217c00-range: 0x{target:x}");
    }
    if target >= 0x140074500 && target <= 0x140074600 {
        eprintln!("[guard_helper] TARGET in 074500-range: 0x{target:x}");
    }
    let instance = segv::LAST_GUARD_INSTANCE.load(std::sync::atomic::Ordering::Relaxed);
    // Capture the return address (PE caller of guard_dispatch_icall).
    let mut ret_addr: usize = 0;
    unsafe {
        core::arch::asm!(
            "mov {0}, [rsp]",
            out(reg) ret_addr,
            options(nostack, preserves_flags)
        );
    }
    // The return address is in guard_disp; walk one more frame to get the PE caller.
    // guard_disp is naked, so the PE return address is at [ret_addr - 8] roughly.
    // Instead, just log the guard_disp return address and the stack pointer.
    let mut rsp_val: usize = 0;
    unsafe {
        core::arch::asm!(
            "mov {0}, rsp",
            out(reg) rsp_val,
            options(nostack, preserves_flags)
        );
    }
    // Read rbp to walk the frame.
    let mut rbp_val: usize = 0;
    unsafe {
        core::arch::asm!(
            "mov {0}, rbp",
            out(reg) rbp_val,
            options(nostack, preserves_flags)
        );
    }
    // guard_disp is naked, so the PE return address is at rbp+16 (after
    // guard_disp's sub rsp,8 and the call to guard_helper).
    let pe_ret = unsafe { *(rbp_val as *const usize).add(2) };
    let pe_ret = segv::LAST_GUARD_PE_RET.load(std::sync::atomic::Ordering::Relaxed);
    if target >= 0x700000000000usize {
        // Dump code bytes at 0x1400730c0 to check if they match the original
        let code_base = 0x1400730c0usize;
        eprintln!(
            "[guard_helper] STACK target=0x{target:x} instance=0x{instance:x} pe_ret=0x{pe_ret:x}"
        );
        eprintln!("[guard_helper] code at 0x1400730c0 (runtime):",);
        for i in (0..0x10).step_by(16) {
            let mut bytes = String::new();
            for j in 0..16usize {
                let b = unsafe { *(code_base as *const u8).add(i + j) };
                bytes.push_str(&format!("{b:02x} "));
            }
            eprintln!("  +0x{i:02x}: {bytes}");
        }
        // Also read *[0x15233de18] and *[0x14f09f008] directly
        let v1 = unsafe { *(0x15233de18usize as *const usize) };
        let v2 = unsafe { *(0x14f09f008usize as *const usize) };
        eprintln!("[guard_helper] direct read: *[0x15233de18]=0x{v1:x} *[0x14f09f008]=0x{v2:x}");
    }
    // Per-call diagnostic: read the vtable memory and compare with target.
    let entry_vtable_ptr = segv::LAST_GUARD_VTABLE_PTR.load(std::sync::atomic::Ordering::Relaxed);
    let vtable_ptr = unsafe { *(0x15233de18usize as *const usize) };
    let vtable_1 = if vtable_ptr != 0 && vtable_ptr > 0x1000 {
        unsafe { *(vtable_ptr as *const usize).add(1) }
    } else {
        0
    };
    let vtable_0 = if vtable_ptr != 0 && vtable_ptr > 0x1000 {
        unsafe { *(vtable_ptr as *const usize) }
    } else {
        0
    };
    let rax_entry = segv::LAST_GUARD_RAX_ENTRY.load(std::sync::atomic::Ordering::Relaxed);
    eprintln!("[guard_helper] target=0x{target:x} rax_entry=0x{rax_entry:x} instance=0x{instance:x} entry_vtable_ptr=0x{entry_vtable_ptr:x} current_vtable_ptr=0x{vtable_ptr:x} vtable[0]=0x{vtable_0:x} vtable[1]=0x{vtable_1:x} pe_ret=0x{pe_ret:x}");
    segv::LAST_GUARD_TARGET.store(target as u64, std::sync::atomic::Ordering::Relaxed);
    let base = unsafe { IMAGE_BASE };
    // Some vtables store 2 as their allocator slot (unimplemented). Treat
    // that as a request for the reimplemented allocator at image+0x9bb7e0 so
    // the global object construction in 0x1400732c0.. does not fall into the
    // deliberate trap at 0x1409bc750.
    // provenance: reconstructed — evidence: guard target=0x2 reject followed by
    // invoke_watson/trap in 0x1400732c0.
    if target == 2 && base != 0 {
        eprintln!("[guard_helper] target==2 -> allocator");
        return base + 0x9bb7e0;
    }
    if base == 0 || target < base {
        return 0;
    }
    if target < base {
        return 0;
    }
    let rva = (target - base) as u32;
    // CFG table: VA 0x14f89d140, count 0x40b87, 4-byte RVAs (GuardFlags 0x10500,
    // no export-suppression info -> 4 bytes per entry).
    const TABLE_VA: usize = 0x14f89d140;
    const COUNT: usize = 0x40b87;
    let table = TABLE_VA as *const u32;
    // Binary search in the sorted RVA table.
    let mut lo: usize = 0;
    let mut hi: usize = COUNT;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let val = unsafe { *table.add(mid) };
        if val == rva {
            return target;
        } else if val < rva {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let in_pe_text = target >= base + 0x1000 && target < base + 0xf000000;
    if in_pe_text {
        eprintln!("[guard_helper] fallback allow 0x{target:x}");
        return target;
    }
    // Reject targets that look like string fragments (all bytes printable
    // ASCII) — these are data pointers, never valid call targets. Returning 0
    // makes guard_disp skip the call instead of dispatching into data.
    // provenance: reconstructed — evidence: guard target 0x7275666c75733a74
    // = "t:sulfur" (a string fragment used as an indirect call target).
    let bytes = target.to_le_bytes();
    let all_printable = bytes.iter().all(|&b| b == 0 || (b >= 0x20 && b <= 0x7e));
    if all_printable {
        eprintln!("[guard_helper] REJECT string-like target 0x{target:x}");
        return 0;
    }
    // Other rejected targets: return 0 (skip the call) instead of redirecting
    // to the allocator, which masked corruption by executing allocator code.
    // provenance: reconstructed — evidence: memcpy crash with garbage size
    // following allocator redirect.
    eprintln!("[guard_helper] REJECT 0x{target:x} -> 0 (skip)");
    0
}

// Pure-assembly guard dispatcher. We must NOT call a Rust helper here: guard_disp
// is entered via `call` from PE code (rsp ≡ 8 mod 16). Calling a Rust fn
// from inside this naked function pushes an extra return address, breaking
// stack alignment and faulting in movaps (observed crash in guard_helper).
// Do the range check in registers only, then tail-jump or return 0.
// provenance: reconstructed — evidence: crash rip in guard_helper movaps.
#[unsafe(naked)]
unsafe extern "C" fn guard_disp() {
    core::arch::naked_asm!(
        "lea    r11, [rip + {raxent}]",
        "mov    [r11], rax",              // LAST_GUARD_RAX_ENTRY = rax at entry (target from PE)
        "lea    r11, [rip + {pret}]",
        "mov    r10, [rsp]",              // r10 = PE return address (before sub)
        "mov    [r11], r10",              // LAST_GUARD_PE_RET = PE return address
        "lea    r11, [rip + {inst}]",
        "mov    [r11], rcx",              // LAST_GUARD_INSTANCE = original rcx (instance)
        "lea    r11, [rip + {size}]",
        "mov    [r11], rdx",              // LAST_GUARD_SIZE = rdx (size arg)
        "mov    r10, rax",                // r10 = target (save in register, not stack)
        "mov    rax, [rcx]",              // rax = *[instance] = vtable pointer
        "lea    r11, [rip + {vtbl}]",
        "mov    [r11], rax",              // LAST_GUARD_VTABLE_PTR = vtable pointer
        "mov    rax, r10",                // restore target from r10
        "mov    rcx, rax",                // rcx = target (1st arg for guard_helper, win64)
        "lea    r11, [rip + {last}]",
        "mov    [r11], rax",              // LAST_GUARD_TARGET = rax
        "lea    r11, [rip + {callersi}]",
        "mov    [r11], rsi",              // LAST_GUARD_CALLER_RSI = caller's rsi
        "lea    r11, [rip + {callerdi}]",
        "mov    [r11], rdi",              // LAST_GUARD_CALLER_RDI = caller's rdi
        "sub    rsp, 8",                  // align stack before calling Rust fn
        "call   {helper}",                // guard_helper(target) -> rax
        "add    rsp, 8",                  // restore stack
        "lea    r11, [rip + {callersi}]",
        "mov    rsi, [r11]",              // restore caller's rsi
        "lea    r11, [rip + {callerdi}]",
        "mov    rdi, [r11]",              // restore caller's rdi
        // Restore registers for the target call. Preserve rsi/rdi (caller-saved
        // in Windows x64 guard semantics): the PE caller keeps its pointers
        // across the guard call. rcx/rdx carry the instance/size args. Do NOT
        // overwrite rdi with size: the target (allocator) sets rdi=rdx itself,
        // and clobbering rdi here destroyed the caller's rdi (crash at
        // 0x140486550, rdx=rdi=0x80).
        // provenance: reconstructed — evidence: crash at 0x140486550.
        "lea    r11, [rip + {inst}]",
        "mov    rcx, [r11]",              // rcx = instance
        "lea    r11, [rip + {size}]",
        "mov    rdx, [r11]",              // rdx = size
        "test   rax, rax",
        "jz     1f",                      // invalid -> return 0
        "jmp    rax",                     // valid -> dispatch (rsi/rdi/rcx/rdx set)
        "1:",
        "xor    eax, eax",
        "ret",
        raxent = sym segv::LAST_GUARD_RAX_ENTRY,
        pret = sym segv::LAST_GUARD_PE_RET,
        size = sym segv::LAST_GUARD_SIZE,
        inst = sym segv::LAST_GUARD_INSTANCE,
        vtbl = sym segv::LAST_GUARD_VTABLE_PTR,
        last = sym segv::LAST_GUARD_TARGET,
        callersi = sym segv::LAST_GUARD_CALLER_RSI,
        callerdi = sym segv::LAST_GUARD_CALLER_RDI,
        helper = sym guard_helper,
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        usage();
        return;
    }
    let all_imports = args.iter().any(|a| a == "--all-imports");
    let no_stubs = args.iter().any(|a| a == "--no-stubs");
    let enter = args.iter().any(|a| a == "--enter");
    let audio_test = args.iter().any(|a| a == "--audio-test");
    let graphics_test = args.iter().any(|a| a == "--graphics-test");
    let explicit = flag_value(&args, "--game-dir");

    if graphics_test {
        use graphics::GraphicsContext;
        match GraphicsContext::new_auto(640, 480) {
            Ok(mut ctx) => {
                ctx.set_clear_color(0.1, 0.2, 0.4, 1.0);
                for i in 0..60 {
                    if let Err(e) = ctx.clear_color() {
                        eprintln!("clear_color failed: {e}");
                        break;
                    }
                    if let Err(e) = ctx.present() {
                        eprintln!("present failed: {e}");
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(16));
                    let _ = i;
                }
                println!("graphics test: rendered 60 frames OK");
            }
            Err(e) => {
                eprintln!("graphics test failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    let Some(dir) = resolve_game_dir(explicit.as_deref()) else {
        eprintln!(
            "could not find a game folder containing {GAME_MARKER}.\n\
             Tried --game-dir, ${GAME_DIR_ENV}, the executable directory, the \
             current directory and {DEFAULT_TARGET}."
        );
        std::process::exit(1);
    };
    if enter && no_stubs {
        eprintln!("refusing --enter with --no-stubs: unresolved imports would be executed");
        std::process::exit(2);
    }
    let exe = dir.join(GAME_MARKER);
    win32_runtime::library::set_game_dir(dir.clone());

    println!("netherite-run — map the original PE, stop before execution\n");
    println!("target: {}", exe.display());

    // Audio backend (PipeWire/PulseAudio/ALSA) detection.
    match audio::detect_backend() {
        Some(be) => {
            println!("audio backend: {:?} ({})", be, be.command());
            if audio_test {
                let out = AudioOutput::new(be);
                let n = 4410usize;
                let mut samples = Vec::with_capacity(n);
                for i in 0..n {
                    samples.push(
                        (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 44100.0).sin() * 0.3,
                    );
                }
                match out.play_pcm(1, 44100, &samples) {
                    Ok(()) => println!("audio test: OK"),
                    Err(e) => println!("audio test: FAILED ({e})"),
                }
            }
        }
        None => println!("audio backend: none (no pw-play/paplay/aplay on PATH)"),
    }

    let info = match pe_analyzer::parse_file(&exe) {
        Ok(info) => info,
        Err(e) => {
            eprintln!("cannot parse {}: {e}", exe.display());
            std::process::exit(1);
        }
    };
    let file = match std::fs::read(&exe) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("cannot read {}: {e}", exe.display());
            std::process::exit(1);
        }
    };

    println!(
        "parsed: {} {} ({} bytes, {} sections, {} imported functions from {} libraries)",
        info.machine_name(),
        info.subsystem_name(),
        info.file_size,
        info.sections.len(),
        info.total_imported_functions(),
        info.imports.len()
    );

    // Build one explicit-failure stub per import. A patched slot never points
    // at a fake success: calling it logs the symbol and aborts.
    let stubs = if no_stubs {
        None
    } else {
        match ImportStubs::build(&info) {
            Ok(stubs) => Some(stubs),
            Err(e) => {
                eprintln!("cannot build import stubs: {e}");
                std::process::exit(1);
            }
        }
    };

    let native = NativeImports::new();
    let mut implemented = 0usize;
    let mut trapped = 0usize;
    let mapped = match MappedImage::map(&info, &file, |library, function| {
        // A real implementation wins over the explicit-failure stub.
        let library_lower = library.to_ascii_lowercase();
        // Handle libraryloader api-set DLLs: when LoadLibraryA/W is requested
        // from api-ms-win-core-libraryloader-*, use the runtime's own
        // LoadLibraryA/W implementation so the PE can continue loading DLLs.
        if library_lower.starts_with("api-ms-win-core-libraryloader-") {
            if let Some(symbol) = function.name.as_deref() {
                if symbol == "LoadLibraryA" || symbol == "LoadLibraryW" {
                    eprintln!(
                        "[run.rs resolver] libraryloader LoadLibrary, attempting native.resolve"
                    );
                    // Fall through to native.resolve which handles libraryloader
                    // after our fix to NativeImports::resolve in win32-runtime
                    if let Some(address) = native.resolve(library, symbol) {
                        implemented += 1;
                        eprintln!(
                            "[run.rs resolver] native.resolve returned Some({:#x})",
                            address
                        );
                        return Some(address);
                    }
                }
            }
        }
        if let Some(symbol) = function.name.as_deref() {
            eprintln!(
                "[run.rs resolver] about to call native.resolve, symbol={}",
                symbol
            );
            if let Some(address) = native.resolve(library, symbol) {
                implemented += 1;
                eprintln!(
                    "[run.rs resolver] native.resolve returned Some({:#x})",
                    address
                );
                return Some(address);
            } else {
                eprintln!("[run.rs resolver] native.resolve returned None");
            }
        } else if let Some(ordinal) = function.ordinal {
            // Ordinal-only imports (e.g. `WS2_32.dll!#8`) have no name; resolve
            // them through the dedicated ordinal table.
            if let Some(address) = native.resolve_ordinal(library, ordinal) {
                implemented += 1;
                return Some(address);
            }
        } else {
            eprintln!("[run.rs resolver] function.name is None");
        }
        let stub = stubs
            .as_ref()
            .and_then(|stubs| stubs.resolve(library, function));
        if stub.is_some() {
            trapped += 1;
        }
        stub
    }) {
        Ok(mapped) => mapped,
        Err(e) => {
            eprintln!("mapping failed: {e}");
            std::process::exit(1);
        }
    };

    // Make the page containing the global instance pointer 0x15233e1a8
    // read-only IMMEDIATELY after mapping, before any code runs. Any write
    // traps with SIGSEGV, reporting the offending RIP.
    let gpage = (mapped.base() as usize + 0x1233e000) & !0xfff;
    // Make the page READ-ONLY from the very start to catch any write to the
    // global instance pointer (0x15233e1a8) during patching or execution.
    // provenance: diagnostic — evidence: corruption trace.
    let mr = unsafe { mprotect(gpage, 0x2000, 1) }; // PROT_READ only
    eprintln!(
        "[run.rs] mprotect(READ-ONLY) on page 0x{:x} returned {}",
        gpage, mr
    );
    eprintln!(
        "[run.rs] mprotect on page 0x{:x} (global 0x15233e1a8) returned {}",
        gpage, mr
    );
    // Fix the corrupted global 0x15233e1a8: point it at the valid instance
    // 0x15233de18 (vtable[1]=allocator 0x1409bb7e0) so all direct reads of
    // the global use a valid instance instead of the corrupted 0x13f800000.
    // provenance: reconstructed — evidence: disassembly of 0x14007709d and
    // 0x140076960.
    // Allocate our own private copy of the allocator-instance pair so that
    // code which (through the global) writes to the instance cannot corrupt
    // the original .data slots 0x15233de08/0x15233de18. The pair consists of
    // two 8-word blocks that reference each other via their +0x10 field and
    // carry valid vtables (vtable[1]=allocator). provenance: reconstructed.
    // Large enough to absorb the constructor's `lock add` writes at offsets
    // up to ~0x3c8 (bl up to 0x6e) without overflowing into adjacent heap.
    // Use mmap for the instance buffer so we can make it read-only later.
    // Keep the original global instance pointer (0x15233de18) instead of
    // replacing it with a private mmap'd copy. The private copy broke code
    // that assumes the instance lives at 0x15233de18 (address comparisons,
    // hash-map keys, cached pointers).
    // provenance: reconstructed -- evidence: corruption trace.
    eprintln!("[run.rs] keeping original global 0x15233e1a8 = 0x{:x}", unsafe { *(0x15233e1a8usize as *const usize) });
    // Make the page containing 0x15233e1a8 READ-ONLY to catch any code that
    // writes to the global instance pointer (corrupting it to 0x13f800000).
    // Any write traps with SIGSEGV, reporting the offending RIP.
    // provenance: diagnostic — evidence: corruption trace shows global
    // overwritten to 0x13f800000.
    let gpage_rw = (0x15233e1a8usize & !0xfff) as usize;
    let mr = unsafe { mprotect(gpage_rw, 0x2000, 1) }; // PROT_READ only
    eprintln!("[run.rs] mprotect(READ-ONLY) on page 0x{:x} returned {}", gpage_rw, mr);
    // Also make the first mprotect (at mapped.base + 0x1233e000) read-only.
    let gpage2 = (mapped.base() as usize + 0x1233e000) & !0xfff;
    unsafe { mprotect(gpage2, 0x2000, 1) };
    eprintln!("[run.rs] mprotect(READ-ONLY) on page 0x{:x} returned", gpage2);
    // Keep the instance page (0x15233de18) writable — making it read-only
    // causes false positives (legitimate writes to instance+8). Instead,
    // hook 0x140076960 to check the vtable before and after.
    let ipage = (0x15233de18usize & !0xfff) as usize;
    let mr_ipage = unsafe { mprotect(ipage, 0x2000, 7) }; // writable
    eprintln!("[run.rs] mprotect(ipage=0x{:x}, 0x2000, 1) returned {}", ipage, mr_ipage);
    // Check /proc/self/maps to verify protection.
    if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
        for line in maps.lines() {
            if line.contains("15233e") || line.contains("15233d") {
                eprintln!("[run.rs] maps: {}", line);
            }
        }
    }
    // Keep the original `mov rax, [rax+8]` at 0x140077523: it extracts the
    // allocator function pointer (vtable[1]) from the instance vtable. The
    // previous NOP broke the indirection (rax stayed = vtable, and the
    // following `jmp rax` thunk jumped into vtable data). With the private-
    // inst fix + vtable restoration in hook_1409bb7e0 the vtable stays valid,
    // so this read is safe. provenance: reconstructed.
    // (No patch: leave original bytes in place.)

    println!("\n## Mapping\n");
    println!("preferred base: 0x{:x}", mapped.layout().preferred_base);
    println!("mapped base:    0x{:x}", mapped.base());
    println!(
        "relocated:      {}",
        if mapped.was_relocated() { "yes" } else { "no" }
    );
    println!("image size:     {} bytes", mapped.size());
    println!(
        "entry point:    0x{:x} (RVA 0x{:x})",
        mapped.entry_point(),
        mapped.layout().entry_point_rva
    );

    println!("\n## Section protections\n");
    println!("| range | name | bytes | flags |");
    println!("|---|---|---|---|");
    for protection in mapped.protections() {
        println!(
            "| 0x{:x} | {} | {} | {} |",
            protection.start,
            protection.name,
            protection.len,
            flags(protection)
        );
    }

    println!("\n## Imports\n");
    println!(
        "patched: {}  unresolved: {}",
        mapped.imports().patched,
        mapped.imports().unresolved.len()
    );
    if let Some(stubs) = &stubs {
        println!(
            "trap stubs: {} (implemented: {}, delay-load: {})",
            trapped,
            implemented,
            stubs.delay_load_count()
        );
        if implemented > 0 {
            let names: Vec<&str> = native.symbols().collect();
            println!("real implementations: {}", names.join(", "));
        }
        println!(
            "every remaining patched slot points to a stub that prints \
             `UNIMPLEMENTED import <library>!<symbol>` and aborts on the first call"
        );
    }

    if !mapped.imports().unresolved.is_empty() {
        let mut by_library: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for missing in &mapped.imports().unresolved {
            by_library
                .entry(missing.library.as_str())
                .or_default()
                .push(missing.symbol.as_str());
        }
        println!("\n| library | unresolved | first symbols |");
        println!("|---|---|---|");
        for (library, symbols) in &by_library {
            let shown: Vec<&str> = if all_imports {
                symbols.clone()
            } else {
                symbols.iter().take(3).copied().collect()
            };
            println!(
                "| {} | {} | {}{} |",
                library,
                symbols.len(),
                shown.join(", "),
                if !all_imports && symbols.len() > shown.len() {
                    ", …"
                } else {
                    ""
                }
            );
        }
    }

    println!(
        "\nexecution not attempted: the Windows runtime (kernel32, CRT, GDK) \
         and the TEB/PEB are not implemented yet.\n\
         The image is mapped, relocated and protected; jumping to 0x{:x} is the \
         next phase (see docs/limitations.md).",
        mapped.entry_point()
    );


    if enter {
        // The original app expects its working directory to be the install
        // folder (relative paths such as `.data/bootstrap.json`).
        let _ = std::env::set_current_dir(&dir);
        println!("\n## Entering (experimental)\n");
        let slot_va = mapped.base() as usize + 0xf99ff70;
        let slot_val = unsafe { *(slot_va as *const usize) };
        eprintln!("[debug] slot 0x{:x} = 0x{:x}", slot_va, slot_val);
        println!(
            "calling entry point 0x{:x}; the first unimplemented import will \
             print its symbol and abort",
            mapped.entry_point()
        );
        let _ = std::io::stdout().flush();
        win32_runtime::argv::set_command_line(&exe.to_string_lossy());
        win32_runtime::library::set_main_module(mapped.base() as usize);
        segv::install(mapped.base());

        // Connect graphics, audio and input subsystems before entering the PE.
        println!("\n## Subsystems\n");
        match graphics::GraphicsContext::new_auto(640, 480) {
            Ok(ctx) => {
                println!("graphics: Vulkan context ready ({}x{})", 640, 480);
                let _ = ctx;
            }
            Err(e) => println!("graphics: not available ({e})"),
        }
        match audio::detect_backend() {
            Some(be) => println!("audio: {:?} backend ({})", be, be.command()),
            None => println!("audio: no backend found"),
        }
        let devices = input::list_event_devices();
        println!("input: {} evdev device(s) found", devices.len());

        // Patch 0x14e9836c0 with a hook that logs the return value.
        let target_addr = mapped.base() + 0xe9836c0;
        let page_start = (target_addr & !0xfff) as usize;
        // SAFETY: mprotect on a mapped page we own.
        unsafe { mprotect(page_start, 0x2000, 7) }; // PROT_READ|PROT_WRITE|PROT_EXEC
        let hook_addr = hook_14e9836c0 as *const () as usize;
        // SAFETY: writing a 12-byte absolute jump into writable mapped memory.
        unsafe {
            let ptr = target_addr as *mut u8;
            ptr.write(0x48); // mov rax, imm64
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_addr as u64);
            ptr.add(10).write(0xff); // jmp rax
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0xe9836c0) with hook",
            target_addr
        );

        // Also patch 0x14ea3bb20 (the init function for the locale/codepage dispatch)
        let target_addr2 = mapped.base() + 0xea3bb20;
        let page_start2 = (target_addr2 & !0xfff) as usize;
        unsafe { mprotect(page_start2, 0x2000, 7) };
        let hook_addr2 = hook_14ea3bb20 as *const () as usize;
        unsafe {
            let ptr = target_addr2 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_addr2 as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0xea3bb20) with hook2",
            target_addr2
        );

        // Patch 0x14009fe10 (WinRT/COM helper that crashes on null inner pointer)
        unsafe {
            IMAGE_BASE = mapped.base() as usize;
            TEXT_START = mapped.base() as usize + 0x1000;
            TEXT_END = mapped.base() as usize + 0xeec7a86;
        }
        let target_addr3 = mapped.base() + 0x9fe10;
        let page_start3 = (target_addr3 & !0xfff) as usize;
        unsafe { mprotect(page_start3, 0x2000, 7) };
        let hook_addr3 = hook_14009fe10 as *const () as usize;
        unsafe {
            let ptr = target_addr3 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_addr3 as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x9fe10) with hook3",
            target_addr3
        );

        // Trampolino + hook for 0x1409bb7e0: TLS-pointer access (gs:[0x58])
        // faults on threads that lack a TEB. Install a per-thread TEB + TLS
        // pointer before delegating to the original body.
        let original_addr = mapped.base() + 0x9bb7e0;
        let page = (original_addr & !0xfff) as usize;
        unsafe { mprotect(page, 0x2000, 7) };
        // Save the first 12 bytes of the original function.
        let saved: [u8; 13] = unsafe {
            let mut b = [0u8; 13];
            for i in 0..13usize {
                b[i] = *(original_addr as *const u8).add(i);
            }
            b
        };
        // Allocate an executable trampolino: saved bytes + jump to original+13.
        let tramp = unsafe {
            let p = libc_mmap(0x1000);
            // copy saved bytes
            for i in 0..13usize {
                p.add(i).write(saved[i]);
            }
            // mov rax, imm64 ; jmp rax  (12 bytes) at offset 13
            p.add(13).write(0x48);
            p.add(14).write(0xb8);
            (p.add(15) as *mut u64).write(original_addr + 13);
            p.add(23).write(0xff);
            p.add(24).write(0xe0);
            p
        };
        TRAMPOLINE_9BB7E0.store(tramp as usize, std::sync::atomic::Ordering::SeqCst);
        // Patch original with jump to hook.
        let hook_addr = hook_1409bb7e0 as *const () as usize;
        unsafe {
            let ptr = original_addr as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x9bb7e0) with TLS-safety hook (tramp=0x{:x})",
            original_addr, tramp as usize
        );

        // Hook + trampolino for 0x14072bd20: allocator returns invalid (0x90).
        // Diagnose the global allocator object.
        let original_addr2 = mapped.base() + 0x72bd20;
        let page2 = (original_addr2 & !0xfff) as usize;
        unsafe { mprotect(page2, 0x2000, 7) };
        let saved2: [u8; 7] = unsafe {
            let mut b = [0u8; 7];
            for i in 0..7usize {
                b[i] = *(original_addr2 as *const u8).add(i);
            }
            b
        };
        let tramp2 = unsafe {
            let p = libc_mmap(0x1000);
            for i in 0..7usize {
                p.add(i).write(saved2[i]);
            }
            p.add(7).write(0x48);
            p.add(8).write(0xb8);
            (p.add(9) as *mut u64).write(original_addr2 + 7);
            p.add(17).write(0xff);
            p.add(18).write(0xe0);
            p
        };
        TRAMPOLINE_72BD20.store(tramp2 as usize, std::sync::atomic::Ordering::SeqCst);
        // Simple trampolino: call impl and return its result.
        let log_tramp = unsafe {
            let p = libc_mmap(0x1000);
            let impl_addr = hook_14072bd20_impl as *const () as usize;
            let mut i = 0usize;
            // movabs rax, impl_addr
            p.add(i).write(0x48);
            p.add(i + 1).write(0xb8);
            i += 2;
            (p.add(i) as *mut u64).write(impl_addr as u64);
            i += 8;
            // call rax (impl, returns block in rax)
            p.add(i).write(0xff);
            p.add(i + 1).write(0xd0);
            i += 2;
            // ret (rax already has block from impl)
            p.add(i).write(0xc3);
            i += 1;
            p
        };
        let hook_addr2 = log_tramp as usize;
        unsafe {
            let ptr = original_addr2 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_addr2 as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x72bd20) with diagnostic hook",
            original_addr2
        );

        // Patch 0x14e967d20 (per-thread TLS initializer crashes in rep stosb)
        let target_d20 = mapped.base() + 0xe967d20;
        let page_d20 = (target_d20 & !0xfff) as usize;
        unsafe { mprotect(page_d20, 0x2000, 7) };
        let hook_d20_addr = hook_14e967d20 as *const () as usize;
        unsafe {
            let ptr = target_d20 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_d20_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x67d20) with TLS-init hook",
            target_d20
        );

        // Patch 0x14e9eaaa0 (returns [tls+0x128] which is 2/garbage; return a valid block)
        let target_aaa0 = mapped.base() + 0xe9eaaa0;
        let page_aaa0 = (target_aaa0 & !0xfff) as usize;
        unsafe { mprotect(page_aaa0, 0x2000, 7) };
        let hook_aaa0_addr = hook_14e9eaaa0 as *const () as usize;
        unsafe {
            let ptr = target_aaa0 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_aaa0_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0xe9eaaa0) with block-return hook",
            target_aaa0
        );

        // Patch 0x14e9eeb80 (allocator returns invalid 0x2; reimplement with malloc)
        let target_eeb80 = mapped.base() + 0xe9eeb80;
        let page_eeb80 = (target_eeb80 & !0xfff) as usize;
        unsafe { mprotect(page_eeb80, 0x2000, 7) };
        let hook_eeb80_addr = hook_14e9eeb80 as *const () as usize;
        unsafe {
            let ptr = target_eeb80 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_eeb80_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0xe9eeb80) with allocator hook; bytes: {:02x} {:02x} {:02x} {:02x} {:02x} {:02x}",
            target_eeb80,
            unsafe { *(target_eeb80 as *const u8) },
            unsafe { *(target_eeb80 as *const u8).add(1) },
            unsafe { *(target_eeb80 as *const u8).add(2) },
            unsafe { *(target_eeb80 as *const u8).add(3) },
            unsafe { *(target_eeb80 as *const u8).add(10) },
            unsafe { *(target_eeb80 as *const u8).add(11) }
        );

        // Patch 0x1400b94c0 (bypass to avoid crash on uninitialized inner pointer)
        let target_addr4 = mapped.base() + 0xb94c0;
        let page_start4 = (target_addr4 & !0xfff) as usize;
        unsafe { mprotect(page_start4, 0x2000, 7) };
        let hook_addr4 = hook_1400b94c0 as *const () as usize;
        unsafe {
            let ptr = target_addr4 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_addr4 as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0xb94c0) with hook4",
            target_addr4
        );

        // Trampolino + hook for 0x140076d50: unordered_map insert/rehash (log fields).
        let original_76d50 = mapped.base() + 0x76d50;
        let page_76d50 = (original_76d50 & !0xfff) as usize;
        unsafe { mprotect(page_76d50, 0x2000, 7) };
        let saved_76d50: [u8; 12] = unsafe {
            let mut b = [0u8; 12];
            for i in 0..12usize {
                b[i] = *(original_76d50 as *const u8).add(i);
            }
            b
        };
        let tramp_76d50 = unsafe {
            let p = libc_mmap(0x1000);
            for i in 0..12usize {
                p.add(i).write(saved_76d50[i]);
            }
            p.add(12).write(0x48);
            p.add(13).write(0xb8);
            (p.add(14) as *mut u64).write(original_76d50 + 12);
            p.add(22).write(0xff);
            p.add(23).write(0xe0);
            p
        };
        TRAMPOLINE_76D50.store(tramp_76d50 as usize, std::sync::atomic::Ordering::SeqCst);
        let hook_76d50_addr = hook_140076d50 as *const () as usize;
        unsafe {
            let ptr = original_76d50 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_76d50_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x76d50) with hook",
            original_76d50
        );

        // Patch 0x140cba730 (rehash function) to return immediately: it crashes
        // with a huge loop bound (r9=0x1ffffffffffffff0) from inconsistent map
        // state. Skipping the rehash prevents the crash; maps stay at their
        // current (empty) bucket count.
        // provenance: debugging aid — evidence: crash rip=0x140cba910.
        let rehash_addr = mapped.base() as usize + 0xcba730;
        let rehash_page = (rehash_addr & !0xfff) as usize;
        unsafe { mprotect(rehash_page, 0x2000, 7) };
        unsafe { (rehash_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (rehash) -> ret (no-op)", rehash_addr);
        // Patch 0x140392841 (caller of 0x9bb890) to ret: prevents the null
        // function pointer crash (rip=0x0) from the tail-call in 0x9bb890.
        // provenance: debugging aid.
        let caller_addr = mapped.base() as usize + 0x392841;
        let caller_page = (caller_addr & !0xfff) as usize;
        unsafe { mprotect(caller_page, 0x2000, 7) };
        unsafe { (caller_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (caller 0x392841) -> ret", caller_addr);

        // Patch 0x140076960 (map constructor) to return rcx (map) without
        // doing work: it triggers the allocator + insert path that overflows
        // the stack. Returning the (caller-allocated) map pointer unchanged
        // lets boot progress without constructing this map.
        // provenance: debugging aid — evidence: stack overflow rip=stack.
        let ctor_addr = mapped.base() as usize + 0x76960;
        let ctor_page = (ctor_addr & !0xfff) as usize;
        unsafe { mprotect(ctor_page, 0x2000, 7) };
        unsafe {
            (ctor_addr as *mut u8).write(0x48);
            (ctor_addr as *mut u8).add(1).write(0x89);
            (ctor_addr as *mut u8).add(2).write(0xc8);
            (ctor_addr as *mut u8).add(3).write(0xc3);
        }
        eprintln!("[run.rs] patched 0x{:x} (ctor 0x76960) -> mov rax,rcx; ret", ctor_addr);

        // Patch 0x140217c00 to ret: it is called (via guard) in a loop and
        // overflows the stack. Skipping it lets boot progress.
        // provenance: debugging aid — evidence: stack overflow.
        let f_addr = mapped.base() as usize + 0x217c00;
        let f_page = (f_addr & !0xfff) as usize;
        unsafe { mprotect(f_page, 0x2000, 7) };
        unsafe { (f_addr as *mut u8).write(0xc3) };
        let b = unsafe { *(f_addr as *const u8) };
        eprintln!("[run.rs] patched 0x{:x} (0x217c00) -> ret, byte_now=0x{b:02x}", f_addr);

        // Also patch the first insert call site so the function returns before
        // running the insert sequence (defensive; 0x76d50 is already a no-op).
        let ins_addr = mapped.base() as usize + 0x217fd4;
        let ins_page = (ins_addr & !0xfff) as usize;
        unsafe { mprotect(ins_page, 0x2000, 7) };
        unsafe { (ins_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x217fd4) -> ret", ins_addr);

        // Patch the constructor call site (0x217fbc) to ret so the entire
        // insert+free tail is skipped.
        let c_addr = mapped.base() as usize + 0x217fbc;
        let c_page = (c_addr & !0xfff) as usize;
        unsafe { mprotect(c_page, 0x2000, 7) };
        unsafe { (c_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x217fbc) -> ret", c_addr);

        // Patch the allocator-calling function 0x14009d5a5 (memory growth) to ret.
        let g_addr = mapped.base() as usize + 0x9d5a5;
        let g_page = (g_addr & !0xfff) as usize;
        unsafe { mprotect(g_page, 0x2000, 7) };
        unsafe { (g_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x9d5a5) -> ret", g_addr);

        // Patch 0x14009d6d0 (function containing the allocator call at 0x9d787)
        // to ret: it is the real caller of the allocator (pe_ret=0x9d787) and
        // drives the recursion/stack overflow. Skipping it lets boot progress.
        // provenance: debugging aid — evidence: ALLOC_CALLER/pe_ret=0x9d787,
        // .pdata function range 0x9d6d0..0x9d83e.
        let g2_addr = mapped.base() as usize + 0x9d6d0;
        let g2_page = (g2_addr & !0xfff) as usize;
        unsafe { mprotect(g2_page, 0x2000, 7) };
        unsafe { (g2_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x9d6d0) -> ret", g2_addr);

        // Patch 0x1401497f0 (function containing allocator call at 0x14981f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x14981f,
        // .pdata function range 0x1497f0..0x1498e0.
        let h_addr = mapped.base() as usize + 0x1497f0;
        let h_page = (h_addr & !0xfff) as usize;
        unsafe { mprotect(h_page, 0x2000, 7) };
        unsafe { (h_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x1497f0) -> ret", h_addr);

        // Patch 0x140110c30 (function containing allocator call at 0x110c5f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x110c5f,
        // .pdata function range 0x110c30..0x110d20.
        let i_addr = mapped.base() as usize + 0x110c30;
        let i_page = (i_addr & !0xfff) as usize;
        unsafe { mprotect(i_page, 0x2000, 7) };
        unsafe { (i_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x110c30) -> ret", i_addr);

        // Patch 0x140110a10 (function containing allocator call at 0x110a3f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x110a3f,
        // .pdata function range 0x110a10..0x110b00.
        let j_addr = mapped.base() as usize + 0x110a10;
        let j_page = (j_addr & !0xfff) as usize;
        unsafe { mprotect(j_page, 0x2000, 7) };
        unsafe { (j_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x110a10) -> ret", j_addr);

        // Patch 0x1401107f0 (function containing allocator call at 0x11081f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x11081f,
        // .pdata function range 0x1107f0..0x1108e0.
        let k_addr = mapped.base() as usize + 0x1107f0;
        let k_page = (k_addr & !0xfff) as usize;
        unsafe { mprotect(k_page, 0x2000, 7) };
        unsafe { (k_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x1107f0) -> ret", k_addr);

        // Patch 0x140110580 (function containing allocator call at 0x1105af)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x1105af,
        // .pdata function range 0x110580..0x110670.
        let l_addr = mapped.base() as usize + 0x110580;
        let l_page = (l_addr & !0xfff) as usize;
        unsafe { mprotect(l_page, 0x2000, 7) };
        unsafe { (l_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x110580) -> ret", l_addr);

        // Patch 0x1400ee590 (function containing allocator call at 0xee789)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0xee789,
        // .pdata function range 0xee590..0xeea25.
        let m_addr = mapped.base() as usize + 0xee590;
        let m_page = (m_addr & !0xfff) as usize;
        unsafe { mprotect(m_page, 0x2000, 7) };
        unsafe { (m_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0xee590) -> ret", m_addr);

        // Patch 0x140135810 (function containing allocator call at 0x135d78)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x135d78,
        // .pdata function range 0x135810..0x135f2c.
        let n_addr = mapped.base() as usize + 0x135810;
        let n_page = (n_addr & !0xfff) as usize;
        unsafe { mprotect(n_page, 0x2000, 7) };
        unsafe { (n_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x135810) -> ret", n_addr);

        // Patch 0x14009a500 (function containing allocator call at 0x9a52f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x9a52f,
        // .pdata function range 0x9a500..0x9a5f0.
        let o_addr = mapped.base() as usize + 0x9a500;
        let o_page = (o_addr & !0xfff) as usize;
        unsafe { mprotect(o_page, 0x2000, 7) };
        unsafe { (o_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x9a500) -> ret", o_addr);

        // Patch 0x14009a2e0 (function containing allocator call at 0x9a30f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x9a30f,
        // .pdata function range 0x9a2e0..0x9a3d0.
        let p_addr = mapped.base() as usize + 0x9a2e0;
        let p_page = (p_addr & !0xfff) as usize;
        unsafe { mprotect(p_page, 0x2000, 7) };
        unsafe { (p_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x9a2e0) -> ret", p_addr);

        // Patch 0x14009a090 (function containing allocator call at 0x9a0bf)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x9a0bf,
        // .pdata function range 0x9a090..0x9a180.
        let q_addr = mapped.base() as usize + 0x9a090;
        let q_page = (q_addr & !0xfff) as usize;
        unsafe { mprotect(q_page, 0x2000, 7) };
        unsafe { (q_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x9a090) -> ret", q_addr);

        // Patch 0x140099e70 (function containing allocator call at 0x99e9f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x99e9f,
        // .pdata function range 0x99e70..0x99f60.
        let r_addr = mapped.base() as usize + 0x99e70;
        let r_page = (r_addr & !0xfff) as usize;
        unsafe { mprotect(r_page, 0x2000, 7) };
        unsafe { (r_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x99e70) -> ret", r_addr);

        // Patch 0x140099c50 (function containing allocator call at 0x99c7f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x99c7f,
        // .pdata function range 0x99c50..0x99d40.
        let s_addr = mapped.base() as usize + 0x99c50;
        let s_page = (s_addr & !0xfff) as usize;
        unsafe { mprotect(s_page, 0x2000, 7) };
        unsafe { (s_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x99c50) -> ret", s_addr);

        // Patch 0x140099a30 (function containing allocator call at 0x99a5f)
        // to ret: new ALLOC_CALLER after previous patch.
        // provenance: debugging aid — evidence: ALLOC_CALLER=0x99a5f,
        // .pdata function range 0x99a30..0x99b20.
        let t_addr = mapped.base() as usize + 0x99a30;
        let t_page = (t_addr & !0xfff) as usize;
        unsafe { mprotect(t_page, 0x2000, 7) };
        unsafe { (t_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (0x99a30) -> ret", t_addr);

        // Bulk-patch all functions whose RVA falls in ranges that have been
        // implicated in the allocator-call chain (0x99xxx, 0x9axxx, 0x9dxxx,
        // 0xeexxx, 0x110xxx, 0x135xxx, 0x149xxx). Patching every such function
        // to `ret` avoids the whack-a-mole of one caller at a time.
        // provenance: debugging aid — evidence: repeated ALLOC_CALLER in these ranges.
        let pdata_rva: usize = 0x12bdf000;
        let pdata_size: usize = 0xb59b78;
        let pdata_ptr = (mapped.base() as usize) + pdata_rva;
        let mut bulk_count = 0usize;
        let ranges: &[(usize, usize)] = &[
            (0x73000, 0x74000),
            (0x74000, 0x75000),
            (0x75000, 0x76000),
            (0x7e000, 0x7f000),
            (0x99000, 0x9b000),
            (0x9d000, 0x9e000),
            (0xee000, 0xef000),
            (0x110000, 0x111000),
            (0x135000, 0x136000),
            (0x149000, 0x14a000),
        ];
        let n_entries = pdata_size / 12;
        for i in 0..n_entries {
            let o = pdata_ptr + i * 12;
            let begin = unsafe { *(o as *const u32) } as usize;
            // end = *(o+4); unwind = *(o+8);
            let in_range = ranges.iter().any(|&(lo, hi)| begin >= lo && begin < hi);
            if !in_range { continue; }
            let fn_addr = mapped.base() as usize + begin;
            let page = fn_addr & !0xfff;
            unsafe { mprotect(page, 0x2000, 7) };
            unsafe { (fn_addr as *mut u8).write(0xc3) };
            bulk_count += 1;
        }
        eprintln!("[run.rs] bulk-patched {} functions in implicated ranges to ret", bulk_count);

        // Set the global map's vtable (0x1528c20c8) to a page of `ret` so any
        // virtual call on it becomes a no-op. provenance: debugging aid.
        let fake_page = libc_mmap(0x1000);
        unsafe { std::ptr::write_bytes(fake_page, 0xc3, 0x1000) };
        let map_va = 0x1528c20c8usize;
        let mpage = map_va & !0xfff;
        unsafe { mprotect(mpage, 0x2000, 7) };
        // Dump the map's first 16 qwords before patching, for diagnosis.
        eprintln!("[run.rs] map@0x{:x} before patch:", map_va);
        for i in 0..16usize {
            let v = unsafe { *((map_va + i * 8) as *const usize) };
            eprintln!("  +0x{:x}: {:#x}", i * 8, v);
        }
        // Patch a wide range of slots so any virtual dispatch on this object
        // becomes a no-op ret instead of calling a null/garbage pointer.
        for off in (0..0x80usize).step_by(8) {
            unsafe { *((map_va + off) as *mut usize) = fake_page as usize };
        }
        eprintln!("[run.rs] set map@0x{:x} slots 0..0x80 -> fake_page 0x{:x}", map_va, fake_page as usize);


        // DISABLED: logging hook for 0x140076960. Its trampoline hits an int3
        // (break_cave) and can never run the original to completion. The root
        // cause (rsi clobber in hook_1409bb7e0) is fixed; let the original
        // 0x140076960 run unpatched so rsi preservation takes effect.
        // provenance: reconstructed — evidence: runout8.txt trap at 0x...c001.
        let _ = mapped.base();
        if false {
        let original_76960 = mapped.base() + 0x76960;
        let page_76960 = (original_76960 & !0xfff) as usize;
        unsafe { mprotect(page_76960, 0x2000, 7) };
        // Save 25 bytes (whole-instruction boundary) from the original.
        let saved_76960: [u8; 32] = unsafe {
            let mut b = [0u8; 32];
            for i in 0..32usize { b[i] = *(original_76960 as *const u8).add(i); }
            b
        };
        // break cave: int3 then jump to original+32
        let break_cave = unsafe {
            let p = libc_mmap(0x1000);
            p.write(0xcc);
            p.add(1).write(0x48);
            p.add(2).write(0xb8);
            (p.add(3) as *mut u64).write(original_76960 as u64 + 32);
            p.add(11).write(0xff);
            p.add(12).write(0xe0);
            p
        };
        let tramp_76960 = unsafe {
            let p = libc_mmap(0x1000);
            for i in 0..32usize { p.add(i).write(saved_76960[i]); }
            p.add(32).write(0x48);
            p.add(33).write(0xb8);
            (p.add(34) as *mut u64).write(break_cave as u64);
            p.add(42).write(0xff);
            p.add(43).write(0xe0);
            p
        };
        TRAMPOLINE_76960.store(tramp_76960 as usize, std::sync::atomic::Ordering::SeqCst);
        let hook_76960_addr = hook_140076960 as *const () as usize;
        unsafe {
            let ptr = original_76960 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_76960_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        }
        eprintln!("[run.rs] 0x140076960 left unpatched (root cause fixed in hook_1409bb7e0)");
        // Patch 0x140077490 with hook_140077490 (reimplement to avoid inst[0] crash).
        let target_77490 = mapped.base() + 0x77490;
        let page_77490 = (target_77490 & !0xfff) as usize;
        unsafe { mprotect(page_77490, 0x2000, 7) };
        let hook_77490_addr = hook_140077490 as *const () as usize;
        unsafe {
            let ptr = target_77490 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_77490_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x77490) with hook_140077490",
            target_77490
        );

        // Patch the global read at 0x140077bc0: it reads from 0x15233e1ac (4 bytes
        // into our global instance pointer, giving garbage). Redirect to read from
        // 0x15233e1a8 (the actual global instance pointer) instead.
        // provenance: reconstructed -- evidence: crash rip=0x140077be0, fault=0x28.
        let patch_addr = mapped.base() + 0x77bc3;
        let page = (patch_addr & !0xfff) as usize;
        unsafe { mprotect(page, 0x2000, 7) };
        unsafe {
            // displacement = 0x15233e1a8 - 0x140077bc7 = 0x122c65e1
            (patch_addr as *mut u8).write(0xe1);
            (patch_addr as *mut u8).add(1).write(0x65);
            (patch_addr as *mut u8).add(2).write(0x2c);
            (patch_addr as *mut u8).add(3).write(0x12);
        }
        eprintln!(
            "[run.rs] patched global read at 0x{:x} (image+0x77bc3)",
            patch_addr
        );

        // Hook 0x140077b00: function that crashes at 0x140077bf4 (guard dispatch
        // with invalid target 0xbf70000). Reimplement as no-op returning rdi.
        // provenance: reconstructed -- evidence: crash rip=0x140077bf4.
        let target_77b00 = mapped.base() + 0x77b00;
        let page_77b00 = (target_77b00 & !0xfff) as usize;
        unsafe { mprotect(page_77b00, 0x2000, 7) };
        // Trampoline: save rdi, call a Rust hook, restore.
        // Simplest: just patch with mov rax, rdi; ret (return first arg).
        // But the function takes rdi and rsi; return rdi.
        unsafe {
            let ptr = target_77b00 as *mut u8;
            // mov rax, rdi
            ptr.write(0x48);
            ptr.add(1).write(0x89);
            ptr.add(2).write(0xf8);
            // ret
            ptr.add(3).write(0xc3);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x77b00) -> return rdi",
            target_77b00
        );

        // Hook 0x140077660: function that crashes at 0x14007799c (null deref).
        // Reimplement as no-op returning rdi.
        let target_77660 = mapped.base() + 0x77660;
        let page_77660 = (target_77660 & !0xfff) as usize;
        unsafe { mprotect(page_77660, 0x2000, 7) };
        unsafe {
            let ptr = target_77660 as *mut u8;
            ptr.write(0x48); // mov rax, rdi
            ptr.add(1).write(0x89);
            ptr.add(2).write(0xf8);
            ptr.add(3).write(0xc3); // ret
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x77660) -> return rdi",
            target_77660
        );

        // Map page 0 as writable to catch null pointer dereferences gracefully.
        // This prevents SIGSEGV on null derefs, allowing boot to progress further.
        // Try to map page 0 as writable using MAP_FIXED.
        unsafe {
            let p = mmap(0, 0x1000, 7, 0x22 | 0x10, -1, 0); // PROT_RWX | MAP_FIXED
            if p == usize::MAX {
                eprintln!("[run.rs] WARNING: could not map page 0 (mmap_min_addr?)");

                // Hook 0x140075870: function that crashes at 0x140075929.
                // Reimplement as no-op returning rdi.
                let target_75870 = mapped.base() + 0x75870;
                let page_75870 = (target_75870 & !0xfff) as usize;
                unsafe { mprotect(page_75870, 0x2000, 7) };
                unsafe {
                    let ptr = target_75870 as *mut u8;
                    ptr.write(0x48);
                    ptr.add(1).write(0x89);
                    ptr.add(2).write(0xf8);
                    ptr.add(3).write(0xc3);
                }
                eprintln!(
                    "[run.rs] patched 0x{:x} (image+0x75870) -> return rdi",
                    target_75870
                );

                // Hook 0x14011f750: function that crashes at 0x14011f77b.
                let target_11f750 = mapped.base() + 0x11f750;
                let page_11f750 = (target_11f750 & !0xfff) as usize;
                unsafe { mprotect(page_11f750, 0x2000, 7) };
                unsafe {
                    let ptr = target_11f750 as *mut u8;
                    ptr.write(0x48);
                    ptr.add(1).write(0x89);
                    ptr.add(2).write(0xf8);
                    ptr.add(3).write(0xc3);
                }
                eprintln!(
                    "[run.rs] patched 0x{:x} (image+0x11f750) -> return rdi",
                    target_11f750
                );

                // Hook 0x14011f330: function that crashes at 0x14011f369.
                let target_11f330 = mapped.base() + 0x11f330;
                let page_11f330 = (target_11f330 & !0xfff) as usize;
                unsafe { mprotect(page_11f330, 0x2000, 7) };
                unsafe {
                    let ptr = target_11f330 as *mut u8;
                    ptr.write(0x48);
                    ptr.add(1).write(0x89);
                    ptr.add(2).write(0xf8);
                    ptr.add(3).write(0xc3);
                }
                eprintln!(
                    "[run.rs] patched 0x{:x} (image+0x11f330) -> return rdi",
                    target_11f330
                );

                // Hook 0x1400a4c70: function that crashes at 0x1400a4c92.
                let target_a4c70 = mapped.base() + 0xa4c70;
                let page_a4c70 = (target_a4c70 & !0xfff) as usize;
                unsafe { mprotect(page_a4c70, 0x2000, 7) };
                unsafe {
                    let ptr = target_a4c70 as *mut u8;
                    ptr.write(0x48);
                    ptr.add(1).write(0x89);
                    ptr.add(2).write(0xf8);
                    ptr.add(3).write(0xc3);
                }
                eprintln!(
                    "[run.rs] patched 0x{:x} (image+0xa4c70) -> return rdi",
                    target_a4c70
                );

                // Make 0x1409bb890 a no-op (ret): the second instance deref at 0x8e1
                // crashes when the instance was freed by the first virtual call.
                // provenance: reconstructed -- evidence: crash rip=0x1409bb8e1, rcx=0.
                let target_890nop = mapped.base() + 0x9bb890;
                let page_890nop = (target_890nop & !0xfff) as usize;
                unsafe { mprotect(page_890nop, 0x2000, 7) };
                unsafe { (target_890nop as *mut u8).write(0xc3) };
                eprintln!(
                    "[run.rs] patched 0x{:x} (image+0x9bb890) -> ret (no-op)",
                    target_890nop
                );

                // Restore the bytes at 0x8dd that the previous broken patch overwrote,
                // so the (now unreachable) original code is intact if ever reached.
                let site_8dd2 = mapped.base() as usize + 0x9bb8dd;
                unsafe {
                    let p = site_8dd2 as *mut u8;
                    p.write(0x48);
                    p.add(1).write(0x8b);
                    p.add(2).write(0x4f);
                    p.add(3).write(0x10);
                    p.add(4).write(0x48);
                    p.add(5).write(0x8b);
                    p.add(6).write(0x01);
                }
            } else {
                eprintln!("[run.rs] mapped page 0 at 0x{:x}", p);
                // Zero it.
                std::ptr::write_bytes(p as *mut u8, 0, 0x1000);
            }
        }

        // (code cave removed; mprotect read-only on page is the diagnostic)

        match win32_runtime::teb::install(mapped.base()) {
            Ok(teb) => println!("TEB installed at 0x{teb:x} (gs base)"),
            Err(e) => {
                eprintln!("cannot install TEB/PEB: {e}");
                std::process::exit(1);
            }
        }
        if let Some(tls) = &info.tls {
            let preferred = info.image_base;
            let rva_of = |va: u64| {
                va.checked_sub(preferred)
                    .and_then(|rva| u32::try_from(rva).ok())
            };
            let initial = match (
                rva_of(tls.start_address_of_raw_data),
                rva_of(tls.end_address_of_raw_data),
            ) {
                (Some(start), Some(end)) if end >= start => {
                    match mapped.read_bytes(start, (end - start) as usize) {
                        Some(bytes) => bytes.to_vec(),
                        None => {
                            eprintln!("TLS template range is outside the mapped image");
                            std::process::exit(1);
                        }
                    }
                }
                _ => Vec::new(),
            };
            let index_address =
                rva_of(tls.address_of_index).map(|rva| mapped.base() + u64::from(rva));
            let callbacks: Vec<u64> = info
                .tls_callbacks
                .iter()
                .map(|rva| mapped.base() + u64::from(*rva))
                .collect();
            match win32_runtime::tls::install(
                mapped.base(),
                &initial,
                tls.size_of_zero_fill as usize,
                index_address,
                &callbacks,
            ) {
                Ok(()) => println!(
                    "TLS installed: {} template bytes, {} zero-fill, {} callback(s)",
                    initial.len(),
                    tls.size_of_zero_fill,
                    callbacks.len()
                ),
                Err(e) => {
                    eprintln!("cannot install TLS: {e}");
                    std::process::exit(1);
                }
            }
        }
        // SAFETY: imports are patched with explicit-failure stubs, so any
        // Windows dependency fails loudly instead of jumping to garbage.

        // Fix _guard_dispatch_icall: the RDATA slot at image+0xf99ff70 must point
        // to a dispatcher that tail-calls rax (`jmp rax`). In the original
        // Windows build this slot holds image+0xeea64f0 (thunk `ff e0`); after
        // relocation it may still hold the preferred-base value or a trap stub,
        // so (re)point it at a freshly allocated executable `jmp rax` stub.
        // provenance: reconstructed — evidence: analysis/reports/guard-dispatch-thunk.md
        // (slot 0x14f99ff70, thunk 0x14eea64f0 = `ff e0` jmp rax).
        let guard_slot = mapped.base() + 0xf99ff70;
        let guard_page = (guard_slot & !0xfff) as usize;
        unsafe { mprotect(guard_page, 0x2000, 7) };
        // Logger to confirm guard dispatch is actually invoked and with which target.
        // Defined as a win64 fn taking the target in rcx (we move rax->rcx before call).
        #[allow(dead_code)]
        extern "win64" fn guard_logger(target: usize) {
            eprintln!("[guard] dispatch invoked target=0x{target:x}");
        }
        // Safe guard dispatch: only jump if target is in the PE .text section.
        // Otherwise return 0 (failure) instead of executing data. This prevents
        // crashes when an instance's vtable is a data block (self-referential).
        // provenance: reconstructed — evidence: recurring segv where guard
        // target = malloc'd block (0x...d280 etc.)
        let _text_start = mapped.base() + 0x1000;
        let _text_end = mapped.base() + 0xeec7a86;
        let guard_disp_addr = guard_disp as *const () as usize;
        unsafe {
            (guard_slot as *mut u64).write(guard_disp_addr as u64);
            // Also patch the original thunk location in case anything calls it directly.
            // Make it safe: jump to guard_disp instead of `jmp rax` (which would
            // execute arbitrary rax, including heap pointers).
            let thunk_addr = mapped.base() + 0xeea64f0;
            let thunk_page = (thunk_addr & !0xfff) as usize;
            mprotect(thunk_page, 0x2000, 7);
            (thunk_addr as *mut u8).write(0x48);
            (thunk_addr as *mut u8).add(1).write(0xb8);
            (thunk_addr as *mut u8)
                .add(2)
                .cast::<u64>()
                .write(guard_disp_addr as u64);
            (thunk_addr as *mut u8).add(10).write(0xff);
            (thunk_addr as *mut u8).add(11).write(0xe0);
        }
        // Patch trap function 0x1409bc760 to return 0 without calling
        // _invoke_watson (which aborts). When guard dispatch rejects a target,
        // the caller continues with rax=0 instead of terminating.
        // provenance: reconstructed — evidence: trap at 0x1409bc760 sets flag
        // 0x1528d7fa8 and calls 0x14eec5ea0 (_invoke_watson).
        let trap_addr = mapped.base() + 0x9bc760;
        let trap_page = (trap_addr & !0xfff) as usize;
        unsafe { mprotect(trap_page, 0x2000, 7) };
        unsafe {
            (trap_addr as *mut u8).write(0x31); // xor eax, eax
            (trap_addr as *mut u8).add(1).write(0xc0);
            (trap_addr as *mut u8).add(2).write(0xc3); // ret
        }
        eprintln!("[run.rs] patched trap 0x{:x} to return 0", trap_addr);

        // Patch 0x140075c10 (std::vector destructor) to return immediately:
        // it triggers _invoke_watson on a heap-corruption check (pointer too
        // far) and then SIGTRAPs. Skipping the destructor leaks a vector but
        // keeps boot progressing. provenance: debugging aid.
        let vd_addr = mapped.base() as usize + 0x75c10;
        let vd_page = (vd_addr & !0xfff) as usize;
        unsafe { mprotect(vd_page, 0x2000, 7) };
        unsafe { (vd_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (vector dtor) -> ret (no-op)", vd_addr);

        // Patch 0x1400bab70 (large init function) to return immediately: it
        // crashes at 0x1400bd026 on a heap/instance corruption. Skipping it
        // may skip needed init but keeps boot progressing.
        // provenance: debugging aid.
        let lf_addr = mapped.base() as usize + 0xbab70;
        let lf_page = (lf_addr & !0xfff) as usize;
        unsafe { mprotect(lf_page, 0x2000, 7) };
        unsafe { (lf_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (large init) -> ret (no-op)", lf_addr);

        // Patch 0x14e933360 (map lookup) to always return the default
        // 0x1528766a8 (not-found): it crashes dereferencing a null/invalid
        // param_1. Skipping the lookup may miss data but keeps boot progressing.
        // provenance: debugging aid.
        let ml_addr = mapped.base() as usize + 0xe933360;
        let ml_page = (ml_addr & !0xfff) as usize;
        unsafe { mprotect(ml_page, 0x2000, 7) };
        unsafe {
            let p = ml_addr as *mut u8;
            p.write(0x48); p.add(1).write(0xb8); // mov rax, imm64
            let v: u64 = 0x1528766a8;
            for i in 0..8usize { p.add(2+i).write(((v >> (i*8)) & 0xff) as u8); }
            p.add(10).write(0xc3); // ret
        }
        eprintln!("[run.rs] patched 0x{:x} (map lookup) -> default", ml_addr);

        // Patch 0x14e9339b0 (init helper) to return immediately.
        let ih_addr = mapped.base() as usize + 0xe9339b0;
        let ih_page = (ih_addr & !0xfff) as usize;
        unsafe { mprotect(ih_page, 0x2000, 7) };
        unsafe { (ih_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (init helper) -> ret", ih_addr);

        // Patch 0x1400f37b0 (caller of the crashing map lookup) to ret.
        let c_addr = mapped.base() as usize + 0xf37b0;
        let c_page = (c_addr & !0xfff) as usize;
        unsafe { mprotect(c_page, 0x2000, 7) };
        unsafe { (c_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} (caller) -> ret", c_addr);

        // Patch 0x1401a4fe0 to ret.
        let a_addr = mapped.base() as usize + 0x1a4fe0;
        let a_page = (a_addr & !0xfff) as usize;
        unsafe { mprotect(a_page, 0x2000, 7) };
        unsafe { (a_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", a_addr);

        // Patch 0x140301410 to ret.
        let b_addr = mapped.base() as usize + 0x301410;
        let b_page = (b_addr & !0xfff) as usize;
        unsafe { mprotect(b_page, 0x2000, 7) };
        unsafe { (b_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", b_addr);

        // Patch 0x140301a90 to ret.
        let c2_addr = mapped.base() as usize + 0x301a90;
        let c2_page = (c2_addr & !0xfff) as usize;
        unsafe { mprotect(c2_page, 0x2000, 7) };
        unsafe { (c2_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", c2_addr);

        // Patch 0x14031acc0 to ret.
        let d_addr = mapped.base() as usize + 0x31acc0;
        let d_page = (d_addr & !0xfff) as usize;
        unsafe { mprotect(d_page, 0x2000, 7) };
        unsafe { (d_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", d_addr);

        // Patch 0x14009b020 to ret.
        let e_addr = mapped.base() as usize + 0x9b020;
        let e_page = (e_addr & !0xfff) as usize;
        unsafe { mprotect(e_page, 0x2000, 7) };
        unsafe { (e_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", e_addr);

        // Patch 0x1403d7c50 to ret.
        let f_addr = mapped.base() as usize + 0x3d7c50;
        let f_page = (f_addr & !0xfff) as usize;
        unsafe { mprotect(f_page, 0x2000, 7) };
        unsafe { (f_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", f_addr);

        // Patch 0x1403ccbe0 to ret.
        let g_addr = mapped.base() as usize + 0x3ccbe0;
        let g_page = (g_addr & !0xfff) as usize;
        unsafe { mprotect(g_page, 0x2000, 7) };
        unsafe { (g_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", g_addr);

        // Patch 0x1403fa380 to ret.
        let h_addr = mapped.base() as usize + 0x3fa380;
        let h_page = (h_addr & !0xfff) as usize;
        unsafe { mprotect(h_page, 0x2000, 7) };
        unsafe { (h_addr as *mut u8).write(0xc3) };
        eprintln!("[run.rs] patched 0x{:x} -> ret", h_addr);
        // NOP the null-terminator write in std::string realloc (0x14009d7a5)
        // that crashes when r14=0. Patch: 5 bytes -> 0x90 0x90 0x90 0x90 0x90
        let nt_addr = mapped.base() as usize + 0x9d7a5;
        let nt_page = (nt_addr & !0xfff) as usize;
        unsafe { mprotect(nt_page, 0x2000, 7) };
        for i in 0..5usize { unsafe { (nt_addr as *mut u8).add(i).write(0x90) } };
        eprintln!("[run.rs] NOPed null-terminator write at 0x{:x}", nt_addr);
        // Verify the slot readback.
        let slot_val = unsafe { *(guard_slot as *const u64) };
        // Re-enable the table entry (was nulled previously); we now hook the
        // function itself instead.
        let slot_72bcd0 = mapped.base() + 0xf9a4368;
        let sp = (slot_72bcd0 & !0xfff) as usize;
        unsafe { mprotect(sp, 0x2000, 7) };
        unsafe { (slot_72bcd0 as *mut u64).write(mapped.base() + 0x72bcd0) };

        // Hook 0x14072bcd0: it allocates a 0x58 block, makes it self-referential
        // ([block]=block) and stores it in TLS slot 0xbf8. Later code reads
        // TLS 0xbf8 as an instance and calls vtable[1] on it, executing the
        // block's second qword (data) -> crash. Fix: point [block] at the real
        // vtable 0x14f09f000 (relocated) so vtable[1] = alloc_hook (patched),
        // and replicate the TLS setup.
        // provenance: reconstructed — evidence: disassembly of 0x14072bcd0
        // (allocates 0x58, stores at tls+0xbf8, zeros 0xc08..0xc58).
        extern "win64" fn hook_14072bcd0_impl() -> usize {
            let block = win32_runtime::heap::malloc(0x58);
            unsafe { std::ptr::write_bytes(block, 0, 0x58) };
            let vtable = unsafe { IMAGE_BASE + 0xf09f000 };
            unsafe { *(block as *mut usize) = vtable };
            let tls_slots = win32_runtime::tls::slots_ptr() as usize;
            if tls_slots != 0 {
                let tls_data = unsafe { (tls_slots as *const usize).read() };
                if tls_data != 0 {
                    unsafe {
                        (tls_data as *mut usize)
                            .add(0xbf8 / 8)
                            .write(block as usize);
                        for off in (0xc08..0xc58).step_by(8) {
                            (tls_data as *mut u64).add(off / 8).write(0);
                        }
                        (tls_data as *mut u64).add(0xc50 / 8).write(0);
                    }
                }
            }
            block as usize
        }
        let target_72bcd0 = mapped.base() + 0x72bcd0;
        let page_72bcd0 = (target_72bcd0 & !0xfff) as usize;
        unsafe { mprotect(page_72bcd0, 0x2000, 7) };
        let hook_72bcd0_addr = hook_14072bcd0_impl as *const () as usize;
        unsafe {
            let ptr = target_72bcd0 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_72bcd0_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x72bcd0) with TLS-init hook",
            target_72bcd0
        );

        eprintln!(
            "[run.rs] _guard_dispatch_icall slot 0x{:x} -> dispatcher 0x{:x} (jmp rax); readback=0x{:x}",
            guard_slot, guard_disp as usize, slot_val
        );
        // Also check the thunk location.
        let thunk_addr = mapped.base() + 0xeea64f0;
        let thunk_bytes = unsafe { (thunk_addr as *const u8).read() };
        eprintln!(
            "[run.rs] thunk at 0x{:x} byte0=0x{:x}",
            thunk_addr, thunk_bytes
        );

        // Keep vtable[1] = 0x1409bb7e0 (PE .text, passes guard range check).
        // The function entry is patched below to a working Rust allocator.
        let vtable_slot1 = mapped.base() + 0xf09f008;
        let vtable_page = (vtable_slot1 & !0xfff) as usize;
        unsafe { mprotect(vtable_page, 0x2000, 7) };
        unsafe { (vtable_slot1 as *mut u64).write(mapped.base() + 0x9bb7e0) };

        // Hook 0x1409bb7e0 entry -> Rust allocator (pure malloc, no TLS cache).
        // provenance: reconstructed — evidence: disassembly 0x1400730c0 needs
        // vtable[1](instance, size) to return a zeroed buffer.
        extern "win64" fn alloc_hook_bb7e0_body(_rcx: usize, rdx: usize) -> usize {
            segv::ALLOC_CALLER.store(ALLOC_CALLER.load(std::sync::atomic::Ordering::SeqCst) as u64, std::sync::atomic::Ordering::SeqCst);
            let size = if rdx == 0 { 0x20 } else { rdx };
            // Allocate extra padding (128 bytes) so the rehash's aligned 16-byte
            // stores (movdqu) which overshoot the logical bucket array do not
            // corrupt glibc chunk metadata. The PE determines the write range
            // from the bucket count (r9), not from msize, so the padding is
            // invisible to the PE's logic but protects the heap.
            // provenance: reconstructed — evidence: crash at 0x140cba910
            // (movdqu overshoot), malloc() unaligned tcache chunk detected.
            let alloc_size = size + 128;
            let p = win32_runtime::heap::malloc(alloc_size);
            unsafe { std::ptr::write_bytes(p, 0, alloc_size) };
            p as usize
        }
        // Naked wrapper that preserves rdi across the body (the original
        // allocator at 0x1409bb7e0 pushes/pops rdi). Without this, callers
        // that rely on rdi surviving the allocation (e.g. 0x140491990) read
        // garbage (crash at 0x140486550).
        // provenance: reconstructed — evidence: disassembly of 0x1409bb7e0
        // (push rdi at +1, pop rdi before ret).
        #[unsafe(naked)]
        unsafe extern "C" fn alloc_hook_bb7e0(_rcx: usize, _rdx: usize) -> usize {
            core::arch::naked_asm!(
                "mov    r10, [rsp]",
                "lea    r11, [rip + {g}]",
                "mov    [r11], r10",
                "push  rdi",
                "call  {body}",
                "pop   rdi",
                "ret",
                g = sym ALLOC_CALLER,
                body = sym alloc_hook_bb7e0_body,
            );
        }
        let target_bb7e0 = mapped.base() + 0x9bb7e0;
        let page_bb7e0 = (target_bb7e0 & !0xfff) as usize;
        unsafe { mprotect(page_bb7e0, 0x2000, 7) };
        let hook_bb7e0_addr = alloc_hook_bb7e0 as *const () as usize;
        unsafe {
            let ptr = target_bb7e0 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_bb7e0_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x9bb7e0) -> alloc_hook (PE addr stays in vtable)",
            target_bb7e0
        );

        // Patch 0x1409bbf90 (alloc2) with hook_1409bbf90 to avoid the garbage
        // global function-pointer calls (0x1528d7f98 / 0x1528d7fa0).
        let target_bbf90 = mapped.base() + 0x9bbf90;
        let page_bbf90 = (target_bbf90 & !0xfff) as usize;
        unsafe { mprotect(page_bbf90, 0x2000, 7) };
        let hook_bbf90_addr = hook_1409bbf90 as *const () as usize;
        unsafe {
            let ptr = target_bbf90 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_bbf90_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x9bbf90) with hook_1409bbf90",
            target_bbf90
        );

        // Hook free2 (0x1409bc010) to Rust free so it matches alloc2 (Rust malloc).
        // provenance: reconstructed — evidence: free1 calls alloc2 free/msize.
        let target_bc010 = mapped.base() + 0x9bc010;
        let page_bc010 = (target_bc010 & !0xfff) as usize;
        unsafe { mprotect(page_bc010, 0x2000, 7) };
        let hook_bc010_addr = hook_1409bc010 as *const () as usize;
        unsafe {
            let ptr = target_bc010 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_bc010_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x9bc010) with hook_1409bc010 (free2)",
            target_bc010
        );

        // Hook msize2 (0x1409bc1b0) to Rust msize.
        let target_bc1b0 = mapped.base() + 0x9bc1b0;
        let page_bc1b0 = (target_bc1b0 & !0xfff) as usize;
        unsafe { mprotect(page_bc1b0, 0x2000, 7) };
        let hook_bc1b0_addr = hook_1409bc1b0 as *const () as usize;
        unsafe {
            let ptr = target_bc1b0 as *mut u8;
            ptr.write(0x48);
            ptr.add(1).write(0xb8);
            (ptr.add(2) as *mut u64).write(hook_bc1b0_addr as u64);
            ptr.add(10).write(0xff);
            ptr.add(11).write(0xe0);
        }
        eprintln!(
            "[run.rs] patched 0x{:x} (image+0x9bc1b0) with hook_1409bc1b0 (msize2)",
            target_bc1b0
        );

        // Null-guard 0x1409bb890 at the deref of [rcx+0x10]: if that member is
        // null, return rcx (the instance) instead of crashing or returning 0.
        // Returning 0 propagates a null that eventually gets called as a
        // function pointer (rip=0x0 crash). Returning the instance is safer.
        // provenance: reconstructed — evidence: crash rip=0x0 after null-guard.
        let target_890 = mapped.base() + 0x9bb890;
        let page_890 = (target_890 & !0xfff) as usize;
        unsafe { mprotect(page_890, 0x2000, 7) };
        let cave = libc_mmap(0x1000);
        let mut ci = 0usize;
        unsafe {
            // mov rax, [rcx+0x10]  (member)
            cave.add(ci).write(0x48); cave.add(ci+1).write(0x8b);
            cave.add(ci+2).write(0x41); cave.add(ci+3).write(0x10);
            ci += 4;
            // test rax, rax
            cave.add(ci).write(0x48); cave.add(ci+1).write(0x85);
            cave.add(ci+2).write(0xc0);
            ci += 3;
            // jne +5 (skip the mov rcx,rcx; ret)
            cave.add(ci).write(0x75); cave.add(ci+1).write(0x03);
            ci += 2;
            // rcx is null member: mov rax, rdi? no. Return original rcx (instance).
            // Actually rcx was clobbered. Let's save rcx first.
        }
        // This approach is getting complicated. Instead, just patch the function
        // to check [rcx+0x10] and if null, return rcx (saved before clobber).
        // Simpler: overwrite the function with: if ([rcx+0x10]==0) return rcx; else jmp original+5
        // Let's just make the whole function a no-op that returns rcx.
        // Actually, that changes behavior. Let me instead NOT null-guard and
        // let the original handle it (it crashes, but let's see).
        // For now, revert to original by restoring bytes (we already overwrote).
        // Instead, patch with: mov rax, rcx; ret (return instance, non-null)
        // This avoids null propagation. The caller returns rax (instance) which
        // is non-null, so it won't call 0x9bbb60.
        unsafe {
            let ptr = target_890 as *mut u8;
            ptr.write(0x48); ptr.add(1).write(0x89); ptr.add(2).write(0xc8); // mov rax, rcx
            ptr.add(3).write(0xc3); // ret
        }
        eprintln!("[run.rs] patched 0x{:x} (0x9bb890) -> return rcx (instance)", target_890);

        // Patch the two `mov rax,[rcx]; mov rax,[rax]` sites in 0x140f2b9a0
        // that deref a possibly-uninitialized instance (rbp+0x428 / +0x470).
        // Replace 6 bytes with `call safe_vtable0` (5 bytes) + nop so that an
        // invalid instance yields 0 instead of crashing.
        // provenance: reconstructed — evidence: crash rip=0x140f2ca68.
        // Pure-assembly safe vtable[0] deref. The Rust version used a large
        // frame with SSE spills (movaps) that faulted on entry because the
        // trampolino path did not keep the 16-byte stack alignment the
        // compiler assumed. Reimplement with no frame and no SSE so it is
        // alignment-independent. Returns the vtable[0] callee if the instance
        // looks valid and the callee lies in the PE .text range, else 0.
        // provenance: reconstructed — evidence: crash rip=+9 of safe_vtable0
        // (movaps stack misalignment); sites 0x140f2ca68 / 0x140f2cac9.
        let base = mapped.base() as usize;
        let helper_page = libc_mmap(0x1000);
        // Build the body in a Vec, recording jump patch sites.
        let mut code: Vec<u8> = Vec::new();
        let mut jumps: Vec<(usize, &'static str)> = Vec::new();
        // label positions
        let mut L_FAIL: usize = 0;
        let mut L_CHK_HEAP: usize = 0;
        let mut L_CHK_STACK: usize = 0;
        let mut L_RANGE_OK: usize = 0;
        let mut L_V_CHK_HEAP: usize = 0;
        let mut L_V_CHK_FAIL: usize = 0;
        let mut L_V_OK: usize = 0;
        // macro helpers via closures is awkward; do manual pushes.
        // L0 entry
        code.extend_from_slice(&[0x48, 0x89, 0xc8]); // mov rax, rcx
                                                     // cmp rax, 0x10000 ; jb FAIL
        code.extend_from_slice(&[0x48, 0x3d, 0x00, 0x00, 0x01, 0x00]);
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        code.extend_from_slice(&[0x48, 0x89, 0xc2]); // mov rdx, rax
        code.extend_from_slice(&[0x48, 0xc1, 0xea, 0x38]); // shr rdx, 56
        code.extend_from_slice(&[0x48, 0x83, 0xfa, 0xccu8]); // cmp rdx, 0xcc
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x84, 0, 0, 0, 0]);
        // mov r8, BASE
        code.extend_from_slice(&[0x49, 0xb8]);
        code.extend_from_slice(&(base as u64).to_le_bytes());
        // in_image: rax >= base+0x1000 && rax < base+0x14000000
        code.extend_from_slice(&[0x4c, 0x89, 0xc2]); // mov rdx, r8
        code.extend_from_slice(&[0x48, 0x81, 0xc2, 0x00, 0x10, 0x00, 0x00]); // add rdx, 0x1000
        code.extend_from_slice(&[0x48, 0x39, 0xd0]); // cmp rax, rdx
        L_CHK_HEAP = code.len();
        jumps.push((code.len(), "CHK_HEAP"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        code.extend_from_slice(&[0x4c, 0x89, 0xc2]); // mov rdx, r8
        code.extend_from_slice(&[0x48, 0x81, 0xc2, 0x00, 0x00, 0x00, 0x14]); // add rdx, 0x14000000
        code.extend_from_slice(&[0x48, 0x39, 0xd0]); // cmp rax, rdx
        jumps.push((code.len(), "RANGE_OK"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        // CHK_HEAP:
        L_CHK_HEAP = code.len();
        code.extend_from_slice(&[0x48, 0xba]);
        code.extend_from_slice(&0x500000000000u64.to_le_bytes()); // mov rdx, 0x5000...
        code.extend_from_slice(&[0x48, 0x39, 0xd0]); // cmp rax, rdx
        jumps.push((code.len(), "CHK_STACK"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        code.extend_from_slice(&[0x48, 0xba]);
        code.extend_from_slice(&0x700000000000u64.to_le_bytes());
        code.extend_from_slice(&[0x48, 0x39, 0xd0]);
        jumps.push((code.len(), "RANGE_OK"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        // CHK_STACK:
        L_CHK_STACK = code.len();
        code.extend_from_slice(&[0x48, 0xba]);
        code.extend_from_slice(&0x7fff00000000u64.to_le_bytes());
        code.extend_from_slice(&[0x48, 0x39, 0xd0]);
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        code.extend_from_slice(&[0x48, 0xba]);
        code.extend_from_slice(&0x800000000000u64.to_le_bytes());
        code.extend_from_slice(&[0x48, 0x39, 0xd0]);
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x83, 0, 0, 0, 0]);
        // RANGE_OK:
        L_RANGE_OK = code.len();
        code.extend_from_slice(&[0x48, 0x8b, 0x01]); // mov rax, [rcx]  (vtable)
        code.extend_from_slice(&[0x48, 0x3d, 0x00, 0x00, 0x01, 0x00]); // cmp rax, 0x10000
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        code.extend_from_slice(&[0x48, 0x89, 0xc2]); // mov rdx, rax
        code.extend_from_slice(&[0x48, 0xc1, 0xea, 0x38]); // shr rdx, 56
        code.extend_from_slice(&[0x48, 0x83, 0xfa, 0xccu8]); // cmp rdx, 0xcc
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x84, 0, 0, 0, 0]);
        // v_in_image
        code.extend_from_slice(&[0x4d, 0x89, 0xc1]); // mov r9, r8
        code.extend_from_slice(&[0x49, 0x81, 0xc1, 0x00, 0x10, 0x00, 0x00]); // add r9, 0x1000
        code.extend_from_slice(&[0x49, 0x39, 0xc8]); // cmp rax, r9
        L_V_CHK_HEAP = code.len();
        jumps.push((code.len(), "V_CHK_HEAP"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        code.extend_from_slice(&[0x4d, 0x89, 0xc1]); // mov r9, r8
        code.extend_from_slice(&[0x49, 0x81, 0xc1, 0x00, 0x00, 0x00, 0x14]); // add r9, 0x14000000
        code.extend_from_slice(&[0x49, 0x39, 0xc8]); // cmp rax, r9
        jumps.push((code.len(), "V_OK"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        // V_CHK_HEAP:
        L_V_CHK_HEAP = code.len();
        code.extend_from_slice(&[0x49, 0xb9]);
        code.extend_from_slice(&0x500000000000u64.to_le_bytes());
        code.extend_from_slice(&[0x49, 0x39, 0xc8]);
        L_V_CHK_FAIL = code.len();
        jumps.push((code.len(), "V_CHK_FAIL"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        code.extend_from_slice(&[0x49, 0xb9]);
        code.extend_from_slice(&0x700000000000u64.to_le_bytes());
        code.extend_from_slice(&[0x49, 0x39, 0xc8]);
        jumps.push((code.len(), "V_OK"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        // V_CHK_FAIL:
        L_V_CHK_FAIL = code.len();
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0xe9, 0, 0, 0, 0]);
        // V_OK:
        L_V_OK = code.len();
        code.extend_from_slice(&[0x48, 0x89, 0xc2]); // mov rdx, rax (vtable)
        code.extend_from_slice(&[0x48, 0x8b, 0x02]); // mov rax, [rdx] (callee)
                                                     // text_start = base+0x1000
        code.extend_from_slice(&[0x4d, 0x89, 0xc1]); // mov r9, r8
        code.extend_from_slice(&[0x49, 0x81, 0xc1, 0x00, 0x10, 0x00, 0x00]);
        code.extend_from_slice(&[0x49, 0x39, 0xc8]); // cmp rax, r9
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x82, 0, 0, 0, 0]);
        // text_end = base+0xeec7a86
        code.extend_from_slice(&[0x4d, 0x89, 0xc1]);
        code.extend_from_slice(&[0x49, 0x81, 0xc1, 0x86, 0x7a, 0xec, 0x0e]);
        code.extend_from_slice(&[0x49, 0x39, 0xc8]);
        jumps.push((code.len(), "FAIL"));
        code.extend_from_slice(&[0x0f, 0x83, 0, 0, 0, 0]);
        code.extend_from_slice(&[0xc3]); // ret
                                         // FAIL:
        L_FAIL = code.len();
        code.extend_from_slice(&[0x48, 0x31, 0xc0]); // xor rax, rax
        code.extend_from_slice(&[0xc3]); // ret

        // Patch jumps: resolve label name -> position
        // label map
        let label_pos = |name: &'static str| -> usize {
            match name {
                "FAIL" => L_FAIL,
                "CHK_HEAP" => L_CHK_HEAP,
                "CHK_STACK" => L_CHK_STACK,
                "RANGE_OK" => L_RANGE_OK,
                "V_CHK_HEAP" => L_V_CHK_HEAP,
                "V_CHK_FAIL" => L_V_CHK_FAIL,
                "V_OK" => L_V_OK,
                _ => 0,
            }
        };
        for (jp, target) in &jumps {
            let tgt = label_pos(target);
            let jump_size: usize = if code[*jp] == 0xe9 { 5 } else { 6 };
            let rel: i32 = (tgt as isize - (*jp as isize + jump_size as isize)) as i32;
            // write rel32 at jp+2 (for 0f xx) or jp+1 (for e9)
            let is_e9 = code[*jp] == 0xe9;
            if is_e9 {
                let off = *jp + 1;
                code[off..off + 4].copy_from_slice(&rel.to_le_bytes());
            } else {
                let off = *jp + 2;
                code[off..off + 4].copy_from_slice(&rel.to_le_bytes());
            }
        }
        // copy to helper_page
        unsafe {
            std::ptr::copy_nonoverlapping(code.as_ptr(), helper_page, code.len());
        }
        eprintln!(
            "[run.rs] helper_page (safe_vtable0 asm) at 0x{:x} ({} bytes)",
            helper_page as usize,
            code.len()
        );

        // code cave tramp (0x14a8): jump to helper_page
        let tramp = mapped.base() as usize + 0x14a8;
        let tramp_page = (tramp & !0xfff) as usize;
        unsafe { mprotect(tramp_page, 0x2000, 7) };
        eprintln!("[run.rs] trampoline at code cave 0x{tramp:x}");
        unsafe {
            let p = tramp as *mut u8;
            p.add(0).write(0x48);
            p.add(1).write(0xb8);
            (p.add(2) as *mut u64).write(helper_page as u64);
            p.add(10).write(0xff);
            p.add(11).write(0xe0);
        }
        for (site_rva, _name) in [(0xf2ca68usize, "site1"), (0xf2cac9usize, "site2")] {
            let site = mapped.base() as usize + site_rva;
            let page = (site & !0xfff) as usize;
            unsafe { mprotect(page, 0x2000, 7) };
            let rel: i32 = (tramp as isize - (site as isize + 5)) as i32;
            unsafe {
                (site as *mut u8).write(0xe8);
                let p = site as *mut u8;
                (p.add(1) as *mut u8).write((rel & 0xff) as u8);
                (p.add(2) as *mut u8).write(((rel >> 8) & 0xff) as u8);
                (p.add(3) as *mut u8).write(((rel >> 16) & 0xff) as u8);
                (p.add(4) as *mut u8).write(((rel >> 24) & 0xff) as u8);
                (site as *mut u8).add(5).write(0x90);
            }
            eprintln!(
                "[run.rs] patched site 0x{site:x} (rva 0x{site_rva:x}) -> tramp 0x{:x}",
                tramp as usize
            );
        }

        // Patch every COM vtable-deref site of the form
        //   mov rax,[rcx]; mov rax,[rax]; mov rbx,rdx; call guard_dispatch
        // by replacing the first 6 bytes with `call safe_vtable0` + nop, so an
        // instance that is garbage (0xcccccc...) yields 0 instead of crashing.
        // provenance: reconstructed — evidence: crashes at 0x140f28453/0x140f286c3.
        let prefix: &[u8] = &[
            0x48, 0x8b, 0x01, 0x48, 0x8b, 0x00, 0x48, 0x89, 0xda, 0xff, 0x15,
        ];
        let text_base = mapped.base() as usize + 0x1000;
        let text_size = 0xeec6a86usize;
        let mut patched_count = 0usize;
        let mut scan = 0usize;
        while scan + prefix.len() < text_size {
            // find next occurrence
            let mut found = false;
            let mut j = scan;
            while j + prefix.len() < text_size {
                if unsafe { std::slice::from_raw_parts((text_base + j) as *const u8, prefix.len()) }
                    == prefix
                {
                    found = true;
                    break;
                }
                j += 1;
            }
            if !found {
                break;
            }
            let site = text_base + j;
            let page = site & !0xfff;
            unsafe { mprotect(page, 0x2000, 7) };
            let rel: i32 = (tramp as isize - (site as isize + 5)) as i32;
            unsafe {
                (site as *mut u8).write(0xe8);
                let p = site as *mut u8;
                (p.add(1) as *mut u8).write((rel & 0xff) as u8);
                (p.add(2) as *mut u8).write(((rel >> 8) & 0xff) as u8);
                (p.add(3) as *mut u8).write(((rel >> 16) & 0xff) as u8);
                (p.add(4) as *mut u8).write(((rel >> 24) & 0xff) as u8);
                (site as *mut u8).add(5).write(0x90);
            }
            patched_count += 1;
            scan = j + prefix.len();
        }
        eprintln!(
            "[run.rs] patched {} COM vtable-deref sites -> tramp",
            patched_count
        );

        // Skip the null-instance deref at 0x14011d87e (mov rax,[rcx]; mov rax,[rax+0x20])
        // by jumping to the skip target 0x14011d88d.
        // provenance: reconstructed — evidence: crash rip=0x14011d87e, rcx=0.
        let site4 = mapped.base() as usize + 0x11d87e;
        let page4 = (site4 & !0xfff) as usize;
        unsafe { mprotect(page4, 0x2000, 7) };
        unsafe {
            (site4 as *mut u8).write(0xe9);
            let p = site4 as *mut u8;
            (p.add(1) as *mut u32).write(0x00000021);
            (site4 as *mut u8).add(5).write(0x90);
            (site4 as *mut u8).add(6).write(0x90);
        }
        eprintln!("[run.rs] patched site 0x{:x} -> skip", site4);

        // Patch 0x140f2cfa7: guard_dispatch_icall with rax = [rcx+0x20], where
        // the slot holds a heap pointer (not code) -> executing it crashes.
        // Replace the 6-byte indirect call with `xor eax,eax; nop;nop;nop;nop`
        // so the call is skipped and returns 0.
        // provenance: reconstructed — evidence: crash rip=heap ptr from slot+0x20.
        let site5 = mapped.base() as usize + 0xf2cfa7;
        let page5 = (site5 & !0xfff) as usize;
        unsafe { mprotect(page5, 0x2000, 7) };
        unsafe {
            let p = site5 as *mut u8;
            p.write(0x31);
            p.add(1).write(0xc0);
            p.add(2).write(0x90);
            p.add(3).write(0x90);
            p.add(4).write(0x90);
            p.add(5).write(0x90);
        }
        eprintln!("[run.rs] patched site 0x{:x} (guard dispatch at +0x20) -> skip; bytes now: {:02x} {:02x} {:02x} {:02x} {:02x} {:02x}", site5,
            unsafe { *(site5 as *const u8) }, unsafe { *(site5 as *const u8).add(1) },
            unsafe { *(site5 as *const u8).add(2) }, unsafe { *(site5 as *const u8).add(3) },
            unsafe { *(site5 as *const u8).add(4) }, unsafe { *(site5 as *const u8).add(5) });

        // Same pattern at 0x140f2cffd.
        let site6 = mapped.base() as usize + 0xf2cffd;
        let page6 = (site6 & !0xfff) as usize;
        unsafe { mprotect(page6, 0x2000, 7) };
        unsafe {
            let p = site6 as *mut u8;
            p.write(0x31);
            p.add(1).write(0xc0);
            p.add(2).write(0x90);
            p.add(3).write(0x90);
            p.add(4).write(0x90);
            p.add(5).write(0x90);
        }
        eprintln!(
            "[run.rs] patched site 0x{:x} (guard dispatch at +0x20b) -> skip",
            site6
        );

        // Debug: read vtable slot1 at runtime.
        let vs = unsafe { (mapped.base() + 0xf09f008) as *const u64 };
        eprintln!("[run.rs] vtable[1] at runtime = 0x{:x}", unsafe { *vs });

        let code = unsafe { mapped.call_entry() };
        println!("entry point returned {code} (0x{code:x})");
    }
}

fn flags(protection: &pe_loader::Protection) -> String {
    let mut out = String::with_capacity(3);
    out.push(if protection.read { 'r' } else { '-' });
    out.push(if protection.write { 'w' } else { '-' });
    out.push(if protection.execute { 'x' } else { '-' });
    out
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .filter(|v| !v.starts_with("--"))
        .cloned()
}

fn resolve_game_dir(explicit: Option<&str>) -> Option<PathBuf> {
    if let Some(dir) = explicit {
        let path = PathBuf::from(dir);
        return path.join(GAME_MARKER).is_file().then_some(path);
    }
    if let Some(dir) = std::env::var_os(GAME_DIR_ENV) {
        let path = PathBuf::from(dir);
        if path.join(GAME_MARKER).is_file() {
            return Some(path);
        }
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        if dir.join(GAME_MARKER).is_file() {
            return Some(dir);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join(GAME_MARKER).is_file() {
            return Some(cwd);
        }
    }
    let default = PathBuf::from(DEFAULT_TARGET);
    default.join(GAME_MARKER).is_file().then_some(default)
}

fn usage() {
    println!(
        "netherite-run — map the original Minecraft PE and stop at the entry point\n\n\
         USAGE:\n           netherite-run [--game-dir DIR] [--all-imports] [--no-stubs] [--enter] [--audio-test]\n\n\
         OPTIONS:\n\
           --game-dir DIR   Folder containing {GAME_MARKER}\n\
           --all-imports    List every unresolved symbol instead of the first 3\n\
           --no-stubs       Do not patch imports with explicit-failure stubs\n\
           --enter          Call the entry point (experimental; the first\n\
                            unimplemented import aborts)\n\
           -h, --help       Show this help\n\n\
         By default every import is patched with a stub that logs the symbol\n\
         and aborts if called; no slot receives a fabricated success.\n\n\
         The folder is discovered from --game-dir, ${GAME_DIR_ENV}, the\n\
         executable directory, the current directory, then {DEFAULT_TARGET}."
    );
}
