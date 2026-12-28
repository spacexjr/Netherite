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
const REG_EFL: usize = 17;

static IMAGE_BASE: AtomicU64 = AtomicU64::new(0);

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

extern "C" fn report(signal: i32, _info: *mut c_void, ucontext: *mut c_void) {
    let ucontext_const = ucontext as *const u8;
    let ucontext_mut = ucontext as *mut u8;
    let rip = reg(ucontext_const, REG_RIP);
    let rsp = reg(ucontext_const, REG_RSP);
    let rbp = reg(ucontext_const, REG_RBP);
    let fault = reg(ucontext_const, REG_CR2);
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
    let mut in_pe_module = false;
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
    if !in_pe_text && (fault == rip || fault < 0x10000) {
        // Find or create a ret page.
        static RET_PAGE: AtomicU64 = AtomicU64::new(0);
        static REDIRECT_COUNT: AtomicU64 = AtomicU64::new(0);
        let cnt = REDIRECT_COUNT.fetch_add(1, Ordering::Relaxed);
        if cnt > 50 {
            eprintln!("[netherite] too many redirects ({cnt}), aborting");
            std::process::abort();
        }
        let mut rp = RET_PAGE.load(Ordering::Relaxed) as usize;
        if rp == 0 {
            // Use mmap with a high hint (above mmap_min_addr).
            extern "C" {
                fn mmap(
                    addr: usize,
                    len: usize,
                    prot: i32,
                    flags: i32,
                    fd: i32,
                    offset: i64,
                ) -> usize;
            }
            let p = unsafe { mmap(0x100000, 0x1000, 7, 0x22, -1, 0) };
            if p != usize::MAX {
                unsafe { core::ptr::write_bytes(p as *mut u8, 0xc3, 0x1000) };
                rp = p;
                RET_PAGE.store(rp as u64, Ordering::Relaxed);
            }
        }
        if rp != 0 {
            let rsp = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_RSP * 8) as *const u64) };
            let ret = if rsp != 0 { unsafe { *(rsp as *const u64) } } else { 0 };
            static CNT: AtomicU64 = AtomicU64::new(0);
            let n = CNT.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "[netherite] null call #{} redirected to ret page 0x{rp:x}: rip=0x{rip:x} rsp=0x{rsp:x} [rsp]=0x{ret:x} (image+0x{:x})",
                n, ret.wrapping_sub(base)
            );
            if n < 5 {
                let rax = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_RAX * 8) as *const u64) };
                let rcx = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_RCX * 8) as *const u64) };
                let rdx = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_RDX * 8) as *const u64) };
                let rsi = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_RSI * 8) as *const u64) };
                let rdi = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_RDI * 8) as *const u64) };
                let r8  = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_R8  * 8) as *const u64) };
                let r9  = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_R9  * 8) as *const u64) };
                let rbp = unsafe { *(ucontext_mut.add(GREGS_OFFSET + REG_RBP * 8) as *const u64) };
                eprintln!("  regs: rax=0x{rax:x} rcx=0x{rcx:x} rdx=0x{rdx:x} rsi=0x{rsi:x} rdi=0x{rdi:x} r8=0x{r8:x} r9=0x{r9:x} rbp=0x{rbp:x}");
                for i in 0..16usize {
                    let a = rsp + (i as u64)*8;
                    let v = if a != 0 { unsafe { *(a as *const u64) } } else { 0 };
                    eprintln!("  stack[{}] @0x{:x} = 0x{:x} (image+0x{:x})", i, a, v, v.wrapping_sub(base));
                }
            }
            unsafe {
                let rip_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RIP * 8) as *mut u64;
                *rip_ptr = rp as u64;
            }
            return;
        }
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
        let rbp_ret = unsafe { *((rbp as *const u64).add(1)) };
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
        let ret = unsafe { *((cur_rbp as *const u64).add(1)) };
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
        let v = unsafe { *((rsp as *const u64).add(i)) };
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
    // advancing RIP by one byte and resume execution. This keeps the boot
    // moving past debug breaks embedded after _invoke_watson calls.
    // provenance: debugging aid.
    if signal == SIGTRAP {
        // Advance RIP past the trap instruction (int3 = 1 byte) so execution
        // resumes after the breakpoint instead of re-executing it.
        // provenance: debugging aid.
        unsafe {
            let rax_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RAX * 8) as *mut u64;
            *rax_ptr = 0;
            let rip_ptr = ucontext_mut.add(GREGS_OFFSET + REG_RIP * 8) as *mut u64;
            *rip_ptr += 1;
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
    let rp = RET_PAGE_ADDR.load(Ordering::Relaxed);
    // Dump bytes at RIP for diagnosis.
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
