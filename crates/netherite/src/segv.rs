//! Minimal crash reporter for the experimental entry-point run.
//!
//! provenance: reimplemented — evidence: Linux sigaction(2).

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};

const SIGSEGV: i32 = 11;
const SIGTRAP: i32 = 5;
const SIGABRT: i32 = 6;
const SIGILL: i32 = 4;
const SIGBUS: i32 = 7;
const SA_SIGINFO: i32 = 4;

const GREGS_OFFSET: usize = 40;
const REG_RBP: usize = 10;
const REG_RSP: usize = 15;
const REG_RIP: usize = 16;
const REG_CR2: usize = 22;
const REG_RAX: usize = 13;
const REG_RCX: usize = 14;
const REG_RDX: usize = 12;
const REG_RSI: usize = 9;
const REG_RDI: usize = 8;
const REG_R8: usize = 0;
const REG_R9: usize = 1;
const REG_R10: usize = 2;
const REG_R11: usize = 3;
const REG_EFL: usize = 17;

static IMAGE_BASE: AtomicU64 = AtomicU64::new(0);
// When set, the SIGTRAP handler redirects RIP to this address instead of
// returning to the trapping instruction. Used to bypass 0x140120fb0.
pub static SIGTRAP_REDIRECT: AtomicU64 = AtomicU64::new(0);

pub static LAST_GUARD_TARGET: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_INSTANCE: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_PE_RET: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_VTABLE_PTR: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_SIZE: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_RAX_ENTRY: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_CALLER_RSI: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_CALLER_RDI: AtomicU64 = AtomicU64::new(0);
pub static LAST_GUARD_R8: AtomicU64 = AtomicU64::new(0);
pub static ALLOC_CALLER: AtomicU64 = AtomicU64::new(0);
pub static RET_PAGE_ADDR: AtomicU64 = AtomicU64::new(0);

// One-shot int3 breakpoints for diagnosing whether specific PE functions are
// reached. The original byte is restored on the first trap so execution then
// continues with the unmodified function. provenance: diagnostic.
pub static BREAK_TARGETS: [AtomicU64; 4] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];
pub static BREAK_ORIGINALS: [AtomicU8; 4] = [
    AtomicU8::new(0),
    AtomicU8::new(0),
    AtomicU8::new(0),
    AtomicU8::new(0),
];

// Watch-page diagnostics: when set, the page is kept read-only and every write
// traps here, is logged (RIP + fault addr) and then allowed to proceed via a
// single-step re-arm. Used to identify who overwrites 0x152876748.
// provenance: diagnostic — evidence: corruption trace.
pub static WATCH_PAGE: AtomicU64 = AtomicU64::new(0);
pub static WATCH_REARM: AtomicBool = AtomicBool::new(false);
const WATCH_SIZE: usize = 0x1000;
/// Recovery hacks (redirect bad registers to scratch, patch instructions to
/// `ret`, force pages writable) hide the real fault and propagate bad values.
/// Disable them so the first fault is reported with full context.
/// provenance: debugging aid — evidence: session 5 crash chain.
const ENABLE_RECOVERY_HACKS: bool = false;

extern "C" {
    fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
}

#[repr(C)]
struct SigAction {
    handler: usize,
    mask: [u64; 16],
    flags: i32,
    _pad: i32,
    restorer: usize,
}

extern "C" {
    fn sigaction(signal: i32, action: *const SigAction, old: *mut SigAction) -> i32;
}

fn reg(ucontext: *const u8, index: usize) -> u64 {
    unsafe { *(ucontext.add(GREGS_OFFSET + index * 8) as *const u64) }
}

extern "C" fn report(signal: i32, info: *mut c_void, ucontext: *mut c_void) {
    let ucontext_const = ucontext as *const u8;
    let ucontext_mut = ucontext as *mut u8;
    let rip = reg(ucontext_const, REG_RIP);
    let rsp = reg(ucontext_const, REG_RSP);
    let rbp = reg(ucontext_const, REG_RBP);
    // The faulting address for SIGSEGV/SIGBUS lives in siginfo_t.si_addr
    // (offset 16 on x86-64), NOT in ucontext (REG_CR2 index is wrong).
    // provenance: Linux siginfo_t layout.
    let fault = if !info.is_null() {
        unsafe { ((info as *const u8).add(16) as *const u64).read_unaligned() }
    } else {
        reg(ucontext_const, REG_CR2)
    };
    let rax = reg(ucontext_const, REG_RAX);
    let rcx = reg(ucontext_const, REG_RCX);
    let rdx = reg(ucontext_const, REG_RDX);
    let rsi = reg(ucontext_const, REG_RSI);
    let rdi = reg(ucontext_const, REG_RDI);
    let r8 = reg(ucontext_const, REG_R8);
    let r9 = reg(ucontext_const, REG_R9);
    let base = IMAGE_BASE.load(Ordering::Relaxed);
    // One-shot int3 breakpoints: restore the original byte and re-execute.
    for i in 0..4usize {
        let target = BREAK_TARGETS[i].load(Ordering::Relaxed);
        // For int3, the kernel delivers SIGTRAP with RIP already past the
        // trap (target+1). Restore the original byte and rewind RIP so the
        // original instruction executes. provenance: diagnostic.
        if target != 0 && (rip == target || rip == target + 1) {
            eprintln!(
                "[break] hit 0x{target:x} (image+0x{:x}) rip=0x{rip:x}",
                target.wrapping_sub(base)
            );
            let page = (target as usize) & !0xfff;
            unsafe { mprotect(page, 0x1000, 7) };
            unsafe { *(target as *mut u8) = BREAK_ORIGINALS[i].load(Ordering::Relaxed) };
            unsafe { mprotect(page, 0x1000, 5) };
            BREAK_TARGETS[i].store(0, Ordering::Relaxed);
            // rewind RIP to target so original instruction runs
            unsafe {
                let rip_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RIP * 8) as *mut u64;
                *rip_ptr = target;
            }
            return;
        }
    }
    let last_guard = LAST_GUARD_TARGET.load(Ordering::Relaxed);
    // If execution reached address 0 (null call), redirect to a ret-instruction
    // page so the call returns immediately instead of crashing. This covers
    // cases where the PE calls a null function pointer directly (not through
    // guard_dispatch_icall).
    // provenance: debugging aid — evidence: crash rip=0x0.
    // Redirect any non-PE, non-Rust-binary call target to a ret page.
    // This covers null calls and heap/mmap addresses that the PE calls
    // directly (not through guard_dispatch_icall).
    // provenance: debugging aid — evidence: crash rip=heap addr.
    // Determine whether RIP lives in the PE's own file-backed mapping vs. an
    // anonymous/JIT region. The coarse base..base+0xf000000 range is too wide:
    // JIT regions land inside it. Use the /proc/self/maps filename instead.
    // provenance: debugging aid — evidence: crash rip=0x1486fb018.
    let base = IMAGE_BASE.load(Ordering::Relaxed);
    // PE module detection: prefer the known image base range (the PE is mapped
    // anonymously, so /proc/self/maps has no "Minecraft" filename). Fall back
    // to the maps filename check for other modules.
    // provenance: debugging aid — evidence: anonymous PE mapping.
    let mut in_pe_module = false;
    if base != 0 && rip >= base && rip < base + 0x8400000 {
        // Only treat as PE if the containing region is NOT writable (PE .text is r-x).
        // V8/cohtml JIT regions are rwxp and must be handled as JIT.
        let mut writable = false;
        if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
            for line in maps.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() < 2 {
                    continue;
                }
                let range = parts[0];
                let mut r = range.split('-');
                let lo = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                let hi = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                if rip >= lo && rip < hi {
                    writable = parts[1].contains('w');
                    break;
                }
            }
        }
        if !writable {
            in_pe_module = true;
        }
    } else if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
        for line in maps.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }
            let range = parts[0];
            let mut r = range.split('-');
            let lo = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
            let hi = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
            if rip >= lo && rip < hi {
                in_pe_module = line.contains("Minecraft");
                break;
            }
        }
    }
    let in_pe_text = in_pe_module;
    // Redirect execution faults (fault == rip) AND low-address data faults
    // (fault < 0x10000, i.e. null-ish deref) in non-PE (JIT) code to a ret
    // page, so a single bad deref does not kill the process.
    // provenance: debugging aid — evidence: crash rip=0x1486fb018 fault=0.
    if !in_pe_text && ENABLE_RECOVERY_HACKS {
        // Null/low call (rip<0x10000): redirect to a ret-filled page so the
        // call returns immediately instead of crashing. provenance: debugging aid.
        // Also redirect rip inside our own hash-map data region (0x15233d000..)
        // which is not real code. Avoid touching V8 JIT (rwx) regions.
        // Null/low call (rip<0x10000): redirect to a ret-filled page so the
        // call returns immediately instead of crashing. provenance: debugging aid.
        // Also redirect rip inside our own hash-map data region (0x15233d000..)
        // which is not real code. Avoid touching V8 JIT (rwx) regions.
        let in_our_data = rip >= 0x15233d000 && rip < 0x152340000;
        let sigill = signal == SIGILL;
        if rip < 0x10000 || in_our_data || sigill {
            static RETP: AtomicU64 = AtomicU64::new(0);
            let mut rp = RETP.load(Ordering::Relaxed) as usize;
            if rp == 0 {
                extern "C" {
                    fn mmap(
                        addr: usize,
                        len: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        off: i64,
                    ) -> usize;
                }
                let p = unsafe { mmap(0, 0x1000, 7, 0x22, -1, 0) };
                if p != usize::MAX {
                    unsafe { core::ptr::write_bytes(p as *mut u8, 0xc3, 0x1000) };
                    RETP.store(p as u64, Ordering::Relaxed);
                    RET_PAGE_ADDR.store(p as u64, Ordering::Relaxed);
                    rp = p;
                }
            }
            if rp != 0 {
                let ret_addr = unsafe { *(rsp as *const u64) };
                let rax_v = reg(ucontext_const, REG_RAX);
                let rcx_v = reg(ucontext_const, REG_RCX);
                let rdx_v = reg(ucontext_const, REG_RDX);
                let rsi_v = reg(ucontext_const, REG_RSI);
                let rdi_v = reg(ucontext_const, REG_RDI);
                let r8_v = reg(ucontext_const, REG_R8);
                let r9_v = reg(ucontext_const, REG_R9);
                let r10_v = reg(ucontext_const, REG_R10);
                let r11_v = reg(ucontext_const, REG_R11);
                let rbp_v = reg(ucontext_const, REG_RBP);
                eprintln!("[netherite] null call (rip=0): rsp=0x{rsp:x} ret=0x{ret_addr:x} rax=0x{rax_v:x} rcx=0x{rcx_v:x} rdx=0x{rdx_v:x} rsi=0x{rsi_v:x} rdi=0x{rdi_v:x} r8=0x{r8_v:x} r9=0x{r9_v:x} r10=0x{r10_v:x} r11=0x{r11_v:x} rbp=0x{rbp_v:x}");
                // If the return address on the stack is zero, redirecting rip to
                // the ret page just pops 0 and re-enters the null-call path,
                // spinning until abort. Instead, capture full context and abort
                // immediately so we can identify the JIT origin / caller.
                // provenance: debugging aid — evidence: null-call spin.
                if ret_addr == 0 {
                    let lgt = LAST_GUARD_TARGET.load(Ordering::Relaxed);
                    let lgpe = LAST_GUARD_PE_RET.load(Ordering::Relaxed);
                    let base = IMAGE_BASE.load(Ordering::Relaxed);
                    eprintln!("[netherite] null-call with zero return address -> aborting to capture origin");
                    eprintln!(
                        "[netherite]   LAST_GUARD_TARGET=0x{lgt:x} (image+0x{:x})",
                        lgt.wrapping_sub(base)
                    );
                    eprintln!(
                        "[netherite]   LAST_GUARD_PE_RET=0x{lgpe:x} (image+0x{:x})",
                        lgpe.wrapping_sub(base)
                    );
                    eprintln!("[netherite]   r10=0x{r10_v:x} r11=0x{r11_v:x} rbp=0x{rbp_v:x}");
                    eprintln!("[netherite]   stack dump (rsp=0x{rsp:x}):",);
                    for i in 0..32usize {
                        let v = unsafe { (rsp as *const u64).add(i).read_unaligned() };
                        eprintln!("[netherite]     rsp+0x{:x}: 0x{v:x}", i * 8);
                    }
                    // Walk rbp chain.
                    eprintln!("[netherite]   rbp chain:");
                    let mut cur = rbp_v;
                    for i in 0..40usize {
                        if cur < 0x10000 || cur > 0x800000000000 || (cur & 0x7) != 0 {
                            break;
                        }
                        let saved = unsafe { *(cur as *const u64) };
                        let ret = unsafe { (cur as *const u64).add(1).read_unaligned() };
                        eprintln!("[netherite]     frame {}: rbp=0x{cur:x} ret=0x{ret:x}", i);
                        if saved <= cur {
                            break;
                        }
                        cur = saved;
                    }
                    // Dump bytes around r10/r11 in case they hold JIT pointers.
                    for (name, addr) in [("r10", r10_v), ("r11", r11_v)] {
                        if addr > 0x1000 {
                            eprintln!("[netherite]   bytes@{name}=0x{addr:x}:");
                            for i in 0..16usize {
                                let b = unsafe { *((addr as usize + i) as *const u8) };
                                eprintln!("  +{}: 0x{:02x}", i, b);
                            }
                        }
                    }
                    // Instead of aborting, fix the zeroed return address on the
                    // stack so the ret pops a valid (ret-page) address, and
                    // redirect rip to the ret page. This avoids the spin and
                    // lets boot continue to the next failure.
                    // provenance: debugging aid — evidence: null-call spin.
                    unsafe {
                        *(rsp as *mut u64) = rp as u64;
                        let rip_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RIP * 8) as *mut u64;
                        *rip_ptr = rp as u64;
                    }
                    return;
                }
                unsafe {
                    let rip_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RIP * 8) as *mut u64;
                    *rip_ptr = rp as u64;
                }
                return;
            }
        }
        // Non-PE (JIT) fault. Try targeted instruction patches first, then
        // rsi redirect for non-canonical pointers, else abort.
        // provenance: debugging aid — evidence: crash rip=0x1486fb018 etc.
        // Guard byte reads: rip may be an unmapped/small address.
        let (b0, b1, b2, b3, b4) = if rip < 0x1000 {
            (0u8, 0u8, 0u8, 0u8, 0u8)
        } else {
            unsafe {
                (
                    *(rip as *const u8),
                    *(rip as *const u8).add(1),
                    *(rip as *const u8).add(2),
                    *(rip as *const u8).add(3),
                    *(rip as *const u8).add(4),
                )
            }
        };

        // One-time patch: force the SIMD loop exit (je -> jmp short) so the
        // redirected scratch loop terminates instead of spinning forever.
        // provenance: debugging aid — evidence: infinite loop at 0x1486fc680.
        {
            static DONE: AtomicBool = AtomicBool::new(false);
            if !DONE.load(Ordering::Relaxed) {
                let addr = 0x1486fc6b3usize;
                let page = addr & !0xfff;
                extern "C" {
                    fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
                }
                unsafe { mprotect(page, 0x1000, 7) };
                unsafe { *(addr as *mut u8) = 0xeb };
                unsafe { mprotect(page, 0x1000, 5) };
                DONE.store(true, Ordering::Relaxed);
                eprintln!("[netherite] patched je->jmp at 0x{addr:x}");
            }
        }
        // Pattern 1: mov [rsi+0x28], rcx (48 89 4e 28) -> NOP 4 bytes.
        if b0 == 0x48 && b1 == 0x89 && b2 == 0x4e && b3 == 0x28 {
            let page = (rip as usize) & !0xfff;
            extern "C" {
                fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
            }
            unsafe { mprotect(page, 0x1000, 7) };
            unsafe {
                for i in 0..4usize {
                    *(rip as *mut u8).add(i) = 0x90;
                }
            }
            unsafe { mprotect(page, 0x1000, 5) };
            eprintln!("[netherite] NOPed mov[rsi+0x28],rcx at 0x{rip:x} and continuing");
            return;
        }
        // Pattern 2: cmp [rcx+0x10], 0x1d (48 83 79 10 1d) followed by
        // jne (75 xx). NOP both the cmp (5 bytes) and the jne (2 bytes) so
        // execution falls through instead of looping on stale flags.
        // provenance: debugging aid — evidence: crash rip=0x1486fc6b5.
        if b0 == 0x48 && b1 == 0x83 && b2 == 0x79 && b3 == 0x10 && b4 == 0x1d {
            let page = (rip as usize) & !0xfff;
            extern "C" {
                fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
            }
            unsafe { mprotect(page, 0x1000, 7) };
            unsafe {
                for i in 0..7usize {
                    *(rip as *mut u8).add(i) = 0x90;
                }
            }
            unsafe { mprotect(page, 0x1000, 5) };
            eprintln!("[netherite] NOPed cmp[rcx+0x10],0x1d+jne at 0x{rip:x} and continuing");
            return;
        }
        // Pattern 3: mov [r14], rcx (49 89 0e) -> NOP 3 bytes.
        if b0 == 0x49 && b1 == 0x89 && b2 == 0x0e {
            let page = (rip as usize) & !0xfff;
            extern "C" {
                fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
            }
            unsafe { mprotect(page, 0x1000, 7) };
            unsafe {
                for i in 0..3usize {
                    *(rip as *mut u8).add(i) = 0x90;
                }
            }
            unsafe { mprotect(page, 0x1000, 5) };
            eprintln!("[netherite] NOPed mov[r14],rcx at 0x{rip:x} and continuing");
            return;
        }
        // Non-canonical or low/null rcx redirect (mirror of rsi redirect).
        // provenance: debugging aid — evidence: crash rip=0x1486fc6bc rcx=0x20.
        if (rcx as usize) > 0x7fffffffffffusize
            || (rcx as usize) == 0
            || ((rcx as usize) != 0 && (rcx as usize) < 0x100000usize)
        {
            static SCRATCH_RCX: AtomicU64 = AtomicU64::new(0);
            let mut sp = SCRATCH_RCX.load(Ordering::Relaxed) as usize;
            if sp == 0 {
                extern "C" {
                    fn mmap(
                        addr: usize,
                        len: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        off: i64,
                    ) -> usize;
                }
                let p = unsafe { mmap(0, 0x101000, 7, 0x22, -1, 0) };
                if p != usize::MAX {
                    unsafe { core::ptr::write_bytes(p as *mut u8, 0, 0x101000) };
                    sp = p + 0x1000;
                    SCRATCH_RCX.store(sp as u64, Ordering::Relaxed);
                }
            }
            if sp != 0 {
                eprintln!("[netherite] JIT non-canonical rcx=0x{rcx:x} -> redirect to scratch 0x{sp:x} (rip=0x{rip:x})");
                unsafe {
                    let rcx_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RCX * 8) as *mut u64;
                    *rcx_ptr = sp as u64;
                }
                return;
            }
        }
        // Non-canonical or low/null rsi redirect.
        if (rsi as usize) > 0x7fffffffffffusize
            || (rsi as usize) == 0
            || ((rsi as usize) != 0 && (rsi as usize) < 0x100000usize)
        {
            static SCRATCH: AtomicU64 = AtomicU64::new(0);
            let mut sp = SCRATCH.load(Ordering::Relaxed) as usize;
            if sp == 0 {
                extern "C" {
                    fn mmap(
                        addr: usize,
                        len: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        off: i64,
                    ) -> usize;
                }
                let p = unsafe { mmap(0, 0x101000, 7, 0x22, -1, 0) };
                if p != usize::MAX {
                    unsafe { core::ptr::write_bytes(p as *mut u8, 0, 0x101000) };
                    sp = p + 0x1000;
                    SCRATCH.store(sp as u64, Ordering::Relaxed);
                }
            }
            if sp != 0 {
                eprintln!("[netherite] JIT non-canonical rsi=0x{rsi:x} -> redirect to scratch 0x{sp:x} (rip=0x{rip:x})");
                unsafe {
                    let rsi_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RSI * 8) as *mut u64;
                    *rsi_ptr = sp as u64;
                }
                return;
            }
        }
        // If rax is null in JIT code, redirect it to a scratch block so the
        // function completes normally (with proper epilogue) instead of
        // crashing or corrupting the stack via a mid-function ret patch.
        // provenance: debugging aid — evidence: crash rip=0x1401d63e5 rax=0.
        if rax == 0 {
            static SCRATCH_RAX: AtomicU64 = AtomicU64::new(0);
            let mut sp = SCRATCH_RAX.load(Ordering::Relaxed) as usize;
            if sp == 0 {
                extern "C" {
                    fn mmap(
                        addr: usize,
                        len: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        off: i64,
                    ) -> usize;
                }
                let p = unsafe { mmap(0, 0x101000, 7, 0x22, -1, 0) };
                if p != usize::MAX {
                    unsafe { core::ptr::write_bytes(p as *mut u8, 0, 0x101000) };
                    sp = p + 0x1000;
                    SCRATCH_RAX.store(sp as u64, Ordering::Relaxed);
                }
            }
            if sp != 0 {
                eprintln!("[netherite] JIT rax=0 -> redirect to scratch 0x{sp:x} (rip=0x{rip:x})");
                unsafe {
                    let rax_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RAX * 8) as *mut u64;
                    *rax_ptr = sp as u64;
                }
                return;
            }
        }
        // Generalized redirect: any remaining non-canonical or low (nonzero)
        // GPR in JIT code points at an invalid address; redirect to a shared
        // scratch page so the faulting load/store reads/writes zeroes instead.
        // provenance: debugging aid — evidence: crash rip=0x1486fc680 r8=0xff...
        {
            static SCRATCH_GEN: AtomicU64 = AtomicU64::new(0);
            let mut sp = SCRATCH_GEN.load(Ordering::Relaxed) as usize;
            if sp == 0 {
                extern "C" {
                    fn mmap(
                        addr: usize,
                        len: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        off: i64,
                    ) -> usize;
                }
                let p = unsafe { mmap(0, 0x101000, 7, 0x22, -1, 0) };
                if p != usize::MAX {
                    unsafe { core::ptr::write_bytes(p as *mut u8, 0, 0x101000) };
                    sp = p + 0x1000;
                    SCRATCH_GEN.store(sp as u64, Ordering::Relaxed);
                }
            }
            if sp != 0 {
                // indices into ucontext gregs for the GPRs we may redirect.
                // (skip rbp=10, rsp=15, rip=16, rsi=9, rcx=14 already handled)
                const REGS: [usize; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 13]; // r8..r15,rdi,rbx,rdx,rax
                let mut redirected = false;
                for &idx in REGS.iter() {
                    let val = reg(ucontext_const, idx);
                    if val != 0 && (val > 0x7fffffffffff || val < 0x100000) {
                        unsafe {
                            let p = ucontext_mut.add(GREGS_OFFSET + idx * 8) as *mut u64;
                            *p = sp as u64;
                        }
                        redirected = true;
                    }
                }
                if redirected {
                    eprintln!(
                        "[netherite] JIT redirected bad GPRs to scratch 0x{sp:x} (rip=0x{rip:x})"
                    );
                    return;
                }
            }
        }
        // For non-PE (libc/JIT) write faults, make the page writable and resume.
        // provenance: debugging aid — evidence: libc AVX memcpy fault.
        {
            static JIT_WRITE_RESUMES: AtomicU64 = AtomicU64::new(0);
            let n = JIT_WRITE_RESUMES.load(Ordering::Relaxed);
            if n < 200 {
                let page = (fault as usize) & !0xfff;
                extern "C" {
                    fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
                }
                if page >= 0x1000 && unsafe { mprotect(page, 0x1000, 7) } == 0 {
                    JIT_WRITE_RESUMES.store(n + 1, Ordering::Relaxed);
                    eprintln!("[netherite] JIT write fault: mprotected 0x{page:x} RWX (fault=0x{fault:x}) resume #{}", n + 1);
                    return;
                }
            }
        }
        // Generalized JIT fault recovery: if the faulting address is not backed
        // by any mapping (use-after-free / wild pointer) OR equals one of the
        // GPR values, redirect the offending register(s) to a scratch page so
        // the load/store reads/writes zeroes instead of aborting.
        // provenance: debugging aid — evidence: crash rip=0x140120fbb fault=0x555035d81ba4.
        {
            // Check whether the fault page is mapped.
            let mut mapped = false;
            if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
                for line in maps.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.is_empty() {
                        continue;
                    }
                    let mut r = parts[0].split('-');
                    let lo = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                    let hi = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                    if fault >= lo && fault < hi {
                        mapped = true;
                        break;
                    }
                }
            }
            // Candidate scratch page.
            static SCRATCH2: AtomicU64 = AtomicU64::new(0);
            let mut sp = SCRATCH2.load(Ordering::Relaxed) as usize;
            if sp == 0 {
                extern "C" {
                    fn mmap(
                        addr: usize,
                        len: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        off: i64,
                    ) -> usize;
                }
                let p = unsafe { mmap(0, 0x101000, 7, 0x22, -1, 0) };
                if p != usize::MAX {
                    unsafe { core::ptr::write_bytes(p as *mut u8, 0, 0x101000) };
                    sp = p + 0x1000;
                    SCRATCH2.store(sp as u64, Ordering::Relaxed);
                }
            }
            if sp != 0 {
                // Redirect any GPR whose value == fault, or whose value's page
                // is unmapped and in the same low-ish range, to scratch.
                const REGS: [usize; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 10];
                let mut redirected = false;
                for &idx in REGS.iter() {
                    let val = reg(ucontext_const, idx);
                    if val == fault || (!mapped && val != 0 && val > 0x100000) {
                        // Only redirect if the register plausibly points at the
                        // faulting address (exact match) to avoid corrupting
                        // unrelated state.
                        if val == fault {
                            unsafe {
                                let p = ucontext_mut.add(GREGS_OFFSET + idx * 8) as *mut u64;
                                *p = sp as u64;
                            }
                            redirected = true;
                        }
                    }
                }
                if redirected {
                    static JIT_GEN_REDIRECTS: AtomicU64 = AtomicU64::new(0);
                    let n = JIT_GEN_REDIRECTS.load(Ordering::Relaxed);
                    if n < 5000 {
                        JIT_GEN_REDIRECTS.store(n + 1, Ordering::Relaxed);
                        eprintln!("[netherite] JIT redirected faulting register(s) to scratch 0x{sp:x} (rip=0x{rip:x} fault=0x{fault:x}) #{}", n + 1);
                        return;
                    }
                }
            }
        }
        // Patch the faulting JIT instruction to ret (0xc3) and continue.
        // provenance: debugging aid — evidence: JIT crash rip=0x7ffff7f9b000.
        static JIT_PATCH_COUNT: AtomicU64 = AtomicU64::new(0);
        let n = JIT_PATCH_COUNT.load(Ordering::Relaxed);
        if n < 100 {
            JIT_PATCH_COUNT.store(n + 1, Ordering::Relaxed);
            unsafe {
                let page = (rip as usize) & !0xfff;
                extern "C" {
                    fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
                }
                mprotect(page, 0x1000, 7);
                *(rip as *mut u8) = 0xc3;
                mprotect(page, 0x1000, 5);
            }
            eprintln!("[netherite] JIT patched rip=0x{rip:x} to ret (#{} )", n + 1);
            return;
        }
        eprintln!("[netherite] JIT unhandled fault at rip=0x{rip:x} fault=0x{fault:x} rsi=0x{rsi:x} rcx=0x{rcx:x} (aborting)");
        eprintln!(
            "[netherite] JIT caller: [rsp]=0x{:x} [rbp+8]=0x{:x} [rbp]=0x{:x}",
            unsafe { *(rsp as *const usize) },
            unsafe { *((rbp as usize + 8) as *const usize) },
            unsafe { *(rbp as *const usize) }
        );
        // Skip byte dump for JIT regions (may be unreadable).
    }

    eprintln!("[netherite] signal {signal}: rip=0x{rip:x} (image+0x{:x}) rsp=0x{rsp:x} rbp=0x{rbp:x} fault=0x{fault:x}", rip.wrapping_sub(base));
    eprintln!("[netherite]   rax=0x{rax:x} rcx=0x{rcx:x} rdx=0x{rdx:x} rsi=0x{rsi:x} rdi=0x{rdi:x} r8=0x{r8:x} r9=0x{r9:x}");
    eprintln!(
        "[netherite]   LAST_GUARD_TARGET=0x{last_guard:x} (image+0x{:x})",
        last_guard.wrapping_sub(base)
    );
    let pe_ret = LAST_GUARD_PE_RET.load(Ordering::Relaxed);
    eprintln!(
        "[netherite]   LAST_GUARD_PE_RET=0x{pe_ret:x} (image+0x{:x})",
        pe_ret.wrapping_sub(base)
    );
    let caller_rsi = LAST_GUARD_CALLER_RSI.load(Ordering::Relaxed);
    let caller_rdi = LAST_GUARD_CALLER_RDI.load(Ordering::Relaxed);
    let r8v = LAST_GUARD_R8.load(Ordering::Relaxed);
    eprintln!("[netherite]   caller rsi=0x{caller_rsi:x} rdi=0x{caller_rdi:x} r8=0x{r8v:x}");
    let ac = ALLOC_CALLER.load(Ordering::Relaxed);
    eprintln!(
        "[netherite]   ALLOC_CALLER=0x{ac:x} (image+0x{:x})",
        ac.wrapping_sub(base)
    );
    if (rbp & 0x7) == 0 && rbp >= 0x10000 && rbp <= 0x800000000000 {
        let rbp_saved = unsafe { *(rbp as *const u64) };
        let rbp_ret = unsafe { (rbp as *const u64).add(1).read_unaligned() };
        eprintln!(
            "[netherite]   [rbp]=0x{rbp_saved:x} [rbp+8]=0x{rbp_ret:x} (image+0x{:x})",
            rbp_ret.wrapping_sub(base)
        );
    } else {
        eprintln!("[netherite]   [rbp] skipped (misaligned/out-of-range)");
    }
    let b1 = unsafe { *(0x140217fbcusize as *const u8) };
    let b2 = unsafe { *(0x140217fd4usize as *const u8) };
    let b3 = unsafe { *(0x14009d5a5usize as *const u8) };
    let b4 = unsafe { *(0x14009d6d0usize as *const u8) };
    eprintln!("[netherite]   bytes: 0x217fbc=0x{b1:02x} 0x217fd4=0x{b2:02x} 0x9d5a5=0x{b3:02x} 0x9d6d0=0x{b4:02x}");
    let gptr = unsafe { *(0x15233e1a8usize as *const usize) };
    eprintln!("[netherite]   global@0x15233e1a8 = 0x{gptr:x}");
    // Walk rbp chain to identify recursion.
    eprintln!("[netherite]   rbp chain:");
    let mut cur_rbp = rbp;
    for i in 0..40usize {
        if cur_rbp < 0x10000 || cur_rbp > 0x800000000000 {
            break;
        }
        if (cur_rbp & 0x7) != 0 {
            break;
        }
        let saved = unsafe { *(cur_rbp as *const u64) };
                                let ret = unsafe { (cur_rbp as *const u64).add(1).read_unaligned() };
        eprintln!(
            "[netherite]     frame {}: rbp=0x{cur_rbp:x} ret=0x{ret:x} (image+0x{:x})",
            i,
            ret.wrapping_sub(base)
        );
        if saved <= cur_rbp {
            break;
        }
        cur_rbp = saved;
    }
    eprintln!("[netherite]   stack dump (rsp=0x{rsp:x}):",);
    for i in 0..16usize {
        let v = unsafe { (rsp as *const u64).add(i).read_unaligned() };
        eprintln!(
            "[netherite]     rsp+0x{:x}: 0x{v:x} (image+0x{:x})",
            i * 8,
            v.wrapping_sub(base)
        );
    }
    // Watch-page single-step re-arm: after a watch fault we made the page
    // writable and set TF. This SIGTRAP fires once the (retried) write
    // instruction completes; re-protect the page read-only and clear TF.
    // provenance: diagnostic — evidence: corruption trace.
    if signal == SIGTRAP && WATCH_REARM.load(Ordering::Relaxed) {
        unsafe {
            let efl_ptr = ucontext_mut.add(GREGS_OFFSET + REG_EFL * 8) as *mut u64;
            *efl_ptr &= !0x100u64;
        }
        let page = WATCH_PAGE.load(Ordering::Relaxed) as usize;
        if page != 0 {
            unsafe { mprotect(page, WATCH_SIZE, 1) }; // PROT_READ
        }
        WATCH_REARM.store(false, Ordering::Relaxed);
        return;
    }
    // Watch-page write fault: log the offender, make the page writable for one
    // instruction, set TF so the next SIGTRAP re-arms protection.
    // provenance: diagnostic — evidence: corruption trace.
    if signal == SIGSEGV {
        let page = WATCH_PAGE.load(Ordering::Relaxed) as usize;
        if page != 0 && fault >= page as u64 && fault < (page + WATCH_SIZE) as u64 {
            eprintln!(
                "[watch] WRITE to 0x{fault:x} by RIP 0x{rip:x} (image+0x{:x}) rax=0x{rax:x} rcx=0x{rcx:x} rdx=0x{rdx:x}",
                rip.wrapping_sub(base)
            );
            if fault == 0x152876748 {
                eprintln!("[watch] *** TARGET 0x152876748 WRITTEN ***");
            }
            unsafe { mprotect(page, WATCH_SIZE, 7) }; // PROT_READ|WRITE|EXEC
            unsafe {
                let efl_ptr = ucontext_mut.add(GREGS_OFFSET + REG_EFL * 8) as *mut u64;
                *efl_ptr |= 0x100u64;
            }
            WATCH_REARM.store(true, Ordering::Relaxed);
            return;
        }
    }
    // If this is a SIGTRAP on an int3 (0xcc) instruction, skip it by
    // advancing RIP by one byte. Only act on a genuine int3; a SIGTRAP on
    // any other byte (e.g. a ret 0xc3) is left alone so execution proceeds
    // normally instead of skipping an instruction and corrupting state.
    // provenance: debugging aid.
    if signal == SIGTRAP {
        let rip_val = unsafe {
            *(ucontext_mut.add(GREGS_OFFSET + REG_RIP * 8) as *const u64)
        };
        let byte_at_rip = if rip_val > 0x1000 {
            unsafe { *(rip_val as *const u8) }
        } else {
            0u8
        };
        eprintln!("[segv] SIGTRAP at 0x{rip_val:x} byte=0x{byte_at_rip:02x}");
        // Always clear TF to stop single-step traps from recurring.
        unsafe {
            let efl_ptr = ucontext_mut.add(GREGS_OFFSET + REG_EFL * 8) as *mut u64;
            let before = *efl_ptr;
            *efl_ptr &= !0x100u64;
            let after = *efl_ptr;
            eprintln!("[segv] TF clear: efl before=0x{before:x} after=0x{after:x} rip_val=0x{rip_val:x}");
        }
        // Only advance RIP for a genuine int3 (0xcc). For a ret (0xc3) or
        // any other byte, let the CPU execute the instruction normally.
        // provenance: debugging aid.
        if byte_at_rip == 0xcc {
            unsafe {
                let rip_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RIP * 8) as *mut u64;
                *rip_ptr += 1;
            }
        }
        return;
    }
    // Find which module contains the RIP.
    let mut module_info = String::new();
    if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
        for line in maps.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }
            let range = parts[0];
            let mut r = range.split('-');
            let lo = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
            let hi = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
            if rip >= lo && rip < hi {
                module_info = format!("{} offset=0x{:x}", line, rip - lo);
                break;
            }
        }
    }

    // For PE faults: redirect bad (non-canonical/null/low) registers to scratch,
    // and make read-only pages writable for write faults.
    // provenance: debugging aid.
    if in_pe_text && ENABLE_RECOVERY_HACKS {
        // Pattern: mov [r8+r14*4], rdx (49 89 14 f0) -> NOP 4 bytes.
        // provenance: debugging aid — evidence: crash rip=0x1401d54b3.
        let b0 = unsafe { *(rip as *const u8) };
        let b1 = unsafe { *(rip as *const u8).add(1) };
        let b2 = unsafe { *(rip as *const u8).add(2) };
        let b3 = unsafe { *(rip as *const u8).add(3) };
        if b0 == 0x49 && b1 == 0x89 && b2 == 0x14 && b3 == 0xf0 {
            let page = (rip as usize) & !0xfff;
            extern "C" {
                fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
            }
            unsafe { mprotect(page, 0x1000, 7) };
            unsafe {
                for i in 0..4usize {
                    *(rip as *mut u8).add(i) = 0x90;
                }
            }
            unsafe { mprotect(page, 0x1000, 5) };
            eprintln!("[netherite] NOPed mov[r8+r14*4],rdx at 0x{rip:x} and continuing");
            return;
        }
        // Register redirect.
        {
            static SCRATCH_PE: AtomicU64 = AtomicU64::new(0);
            let mut sp = SCRATCH_PE.load(Ordering::Relaxed) as usize;
            if sp == 0 {
                extern "C" {
                    fn mmap(
                        addr: usize,
                        len: usize,
                        prot: i32,
                        flags: i32,
                        fd: i32,
                        off: i64,
                    ) -> usize;
                }
                let p = unsafe { mmap(0, 0x101000, 7, 0x22, -1, 0) };
                if p != usize::MAX {
                    unsafe { core::ptr::write_bytes(p as *mut u8, 0, 0x101000) };
                    sp = p + 0x1000;
                    SCRATCH_PE.store(sp as u64, Ordering::Relaxed);
                }
            }
            // Determine whether the fault address lives in an unmapped page (garbage
            // pointer) so we can also redirect registers that hold it exactly.
            // provenance: debugging aid — evidence: crash rip=0x141a408e0.
            let mut fault_unmapped = false;
            if fault != 0 {
                if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
                    let mut found = false;
                    for line in maps.lines() {
                        let parts: Vec<&str> = line.split_whitespace().collect();
                        if parts.is_empty() {
                            continue;
                        }
                        let mut r = parts[0].split('-');
                        let lo = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                        let hi = u64::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                        if fault >= lo && fault < hi {
                            found = true;
                            break;
                        }
                    }
                    fault_unmapped = !found;
                }
            }
            if sp != 0 {
                const REGS: [usize; 14] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14]; // r8..r15,rdi,rsi,rbx,rdx,rax,rcx
                let mut redirected = false;
                for &idx in REGS.iter() {
                    let val = reg(ucontext_const, idx);
                    let is_bad = val == 0
                        || val > 0x7fffffffffff
                        || (val != 0 && val < 0x100000)
                        || (fault_unmapped && val == fault);
                    if is_bad {
                        unsafe {
                            let p = ucontext_mut.add(GREGS_OFFSET + idx * 8) as *mut u64;
                            *p = sp as u64;
                        }
                        redirected = true;
                    }
                }
                if redirected {
                    static PE_REG_REDIRECTS: AtomicU64 = AtomicU64::new(0);
                    let n = PE_REG_REDIRECTS.load(Ordering::Relaxed);
                    if n < 50000 {
                        PE_REG_REDIRECTS.store(n + 1, Ordering::Relaxed);
                        eprintln!(
                            "[netherite] PE redirected bad regs to scratch (rip=0x{rip:x}) #{}",
                            n + 1
                        );
                        return;
                    }
                }
            }
        }
        // Write fault to read-only page.
        static PE_WRITE_RESUMES: AtomicU64 = AtomicU64::new(0);
        let n = PE_WRITE_RESUMES.load(Ordering::Relaxed);
        if n < 200 {
            let page = (fault as usize) & !0xfff;
            extern "C" {
                fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
            }
            if page >= 0x1000 && unsafe { mprotect(page, 0x1000, 7) } == 0 {
                PE_WRITE_RESUMES.store(n + 1, Ordering::Relaxed);
                eprintln!("[netherite] PE write fault: mprotected 0x{page:x} RWX (fault=0x{fault:x}) resume #{}", n + 1);
                return;
            }
        }
    }
    let rp = RET_PAGE_ADDR.load(Ordering::Relaxed);
    // Dump bytes at RIP for diagnosis.
    eprintln!("[netherite] bytes@rip:");
    eprintln!("[netherite] bytes@rip:");
    for i in 0..16usize {
        let b = unsafe { *((rip as usize + i) as *const u8) };
        eprintln!("  +{}: 0x{:02x}", i, b);
    }
    eprintln!("[netherite] aborting (signal={signal}) rip=0x{rip:x} fault=0x{fault:x} module: {module_info}");
    std::process::abort();
}

pub fn install(image_base: u64) {
    IMAGE_BASE.store(image_base, Ordering::Relaxed);
    let action = SigAction {
        handler: report as extern "C" fn(i32, *mut c_void, *mut c_void) as usize,
        mask: [0; 16],
        flags: SA_SIGINFO,
        _pad: 0,
        restorer: 0,
    };
    for signal in [SIGTRAP, SIGABRT, SIGILL, SIGBUS, SIGSEGV] {
        unsafe {
            sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}
