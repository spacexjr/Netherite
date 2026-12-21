//! Minimal crash reporter for the experimental entry-point run.
//!
//! When the mapped PE faults, the default Linux behavior is a bare `SIGSEGV`
//! with no location. `netherite-run --enter` installs this handler so the
//! faulting instruction pointer, stack pointer and fault address are printed,
//! which tells us whether the next frontier is a `gs:[...]` access, a null
//! function pointer, etc.
//!
//! It only reports and aborts: it never pretends the fault was handled.
//! The `ucontext_t` offsets are the x86_64 glibc layout (`REG_RIP = 16`,
//! `REG_RSP = 15`, `REG_CR2 = 22` inside `gregs`, which starts at byte 40).
//!
//! provenance: reimplemented — evidence: Linux `sigaction(2)`,
//! `/usr/include/x86_64-linux-gnu/sys/ucontext.h`.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};

const SIGTRAP: i32 = 5;
const SIGABRT: i32 = 6;
const SIGILL: i32 = 4;
const SIGBUS: i32 = 7;
const SIGSEGV: i32 = 11;
const SA_SIGINFO: i32 = 4;

/// `ucontext_t.uc_mcontext.gregs` starts after
/// `uc_flags (8) + uc_link (8) + uc_stack (24)`.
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

static IMAGE_BASE: AtomicU64 = AtomicU64::new(0);

/// Last target passed to __guard_dispatch_icall (stored by the Rust guard
/// dispatcher in run.rs). Printed on crash to identify which vtable/slot
/// jumped into bad code.
pub static LAST_GUARD_TARGET: AtomicU64 = AtomicU64::new(0);

/// Instance (rcx) passed to __guard_dispatch_icall before dispatch. Stored by
/// the Rust guard dispatcher in run.rs.
pub static LAST_GUARD_INSTANCE: AtomicU64 = AtomicU64::new(0);

/// PE return address captured by guard_disp before calling guard_helper.
pub static LAST_GUARD_PE_RET: AtomicU64 = AtomicU64::new(0);

/// Vtable pointer (*[instance]) captured by guard_disp at entry, before rcx
/// is overwritten. Tells us whether *[instance] is already wrong at entry.
pub static LAST_GUARD_VTABLE_PTR: AtomicU64 = AtomicU64::new(0);

/// Size (rdx) passed to __guard_dispatch_icall. Stored to restore before dispatch.
pub static LAST_GUARD_SIZE: AtomicU64 = AtomicU64::new(0);

/// rax value at entry of guard_disp (before any clobber). Stored to diagnose
/// the paradox where PE reads vtable[1] but guard receives a different target.
pub static LAST_GUARD_RAX_ENTRY: AtomicU64 = AtomicU64::new(0);

/// Caller's rsi saved across the guard_helper call (guard_helper is a Rust fn
/// that may clobber rsi). Restored before dispatch so the PE caller's rsi
/// (e.g. the map pointer in 0x140076960) survives the guard call.
pub static LAST_GUARD_CALLER_RSI: AtomicU64 = AtomicU64::new(0);

/// Caller's rdi saved across the guard_helper call (guard_helper is a Rust fn
/// that may clobber rdi). Restored before dispatch so the PE caller's rdi
/// survives the guard call (e.g. the stack key pointer in 0x140491990).
pub static LAST_GUARD_CALLER_RDI: AtomicU64 = AtomicU64::new(0);

/// glibc `struct sigaction` (handler, 128-byte mask, flags, restorer).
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
    fn dladdr(addr: *const c_void, info: *mut DlInfo) -> i32;
    fn backtrace(buf: *mut *mut c_void, size: i32) -> i32;
    fn backtrace_symbols(buf: *const *mut c_void, size: i32) -> *mut *mut i8;
}

#[repr(C)]
struct DlInfo {
    dli_fname: *const i8,
    dli_fbase: *mut c_void,
    dli_sname: *const i8,
    dli_saddr: *mut c_void,
}

fn reg(ucontext: *const u8, index: usize) -> u64 {
    // SAFETY: the kernel passes a valid ucontext_t; these offsets are within
    // its gregs array for x86_64 glibc.
    unsafe { *(ucontext.add(GREGS_OFFSET + index * 8) as *const u64) }
}

extern "C" fn report(signal: i32, _info: *mut c_void, ucontext: *mut c_void) {
    let ucontext = ucontext as *const u8;
    let rip = reg(ucontext, REG_RIP);
    let rsp = reg(ucontext, REG_RSP);
    let rbp = reg(ucontext, REG_RBP);
    let fault = reg(ucontext, REG_CR2);
    let rax = reg(ucontext, REG_RAX);
    let rcx = reg(ucontext, REG_RCX);
    let rdx = reg(ucontext, REG_RDX);
    let rsi = reg(ucontext, REG_RSI);
    let rdi = reg(ucontext, REG_RDI);
    let r8 = reg(ucontext, REG_R8);
    let r9 = reg(ucontext, REG_R9);
    let ret_on_stack = unsafe { (rsp as *const u64).read_unaligned() };
    let base = IMAGE_BASE.load(Ordering::Relaxed);
    let rva = rip.wrapping_sub(base);
    // Resolve the faulting address via dladdr to identify the Rust function.
    let mut dlinfo = DlInfo {
        dli_fname: std::ptr::null(),
        dli_fbase: std::ptr::null_mut(),
        dli_sname: std::ptr::null(),
        dli_saddr: std::ptr::null_mut(),
    };
    let dlret = unsafe { dladdr(rip as *const c_void, &mut dlinfo) };
    let dlname = if dlret != 0 && !dlinfo.dli_sname.is_null() {
        unsafe {
            std::ffi::CStr::from_ptr(dlinfo.dli_sname)
                .to_string_lossy()
                .into_owned()
        }
    } else {
        String::from("<unknown>")
    };
    let dloffset = if dlret != 0 {
        rip.wrapping_sub(dlinfo.dli_saddr as u64)
    } else {
        0
    };
    eprintln!(
        "[netherite] dladdr: ret={dlret} symbol={dlname} +0x{dloffset:x} lib={} fbase=0x{:x}",
        if !dlinfo.dli_fname.is_null() {
            unsafe {
                std::ffi::CStr::from_ptr(dlinfo.dli_fname)
                    .to_string_lossy()
                    .into_owned()
            }
        } else {
            String::from("<none>")
        },
        dlinfo.dli_fbase as usize
    );
    eprintln!(
        "[netherite] signal {signal}: rip=0x{rip:x} (image+0x{rva:x}) \
         rsp=0x{rsp:x} rbp=0x{rbp:x} fault=0x{fault:x}"
    );
    eprintln!(
        "[netherite]   rax=0x{rax:x} rcx=0x{rcx:x} rdx=0x{rdx:x} \
         rsi=0x{rsi:x} rdi=0x{rdi:x} r8=0x{r8:x} r9=0x{r9:x}"
    );
    let last_guard = LAST_GUARD_TARGET.load(Ordering::Relaxed);
    eprintln!(
        "[netherite]   LAST_GUARD_TARGET=0x{last_guard:x} (image+0x{:x})",
        last_guard.wrapping_sub(base)
    );
    // Check the global instance pointer and the page protection.
    let gptr = unsafe { *(0x15233e1a8usize as *const usize) };
    eprintln!("[netherite]   global@0x15233e1a8 = 0x{gptr:x}");
    // Also check the instance vtable.
    if gptr > 0x1000 {
        let inst_vtable = unsafe { *(gptr as *const usize) };
        eprintln!("[netherite]   instance@0x{gptr:x} vtable = 0x{inst_vtable:x}");
    }
    let inst = unsafe { *(0x15233de18usize as *const usize) };
    eprintln!("[netherite]   instance@0x15233de18 vtable = 0x{inst:x}");
    // Check if the page is still read-only.
    if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
        for line in maps.lines() {
            if line.contains("15233e000") {
                eprintln!("[netherite]   maps: {}", line);
            }
        }
    }
    // The crash is inside 0x1403b1130 whose rbp is an interior pointer.
    // Walk one frame to the caller (0x140ae2270) and print its locals.
    // 0x1403b1130: push rbp; push r14; push rsi; push rdi; push rbx;
    //   sub rsp,0x50; lea rbp,[rsp+0x50]
    // saved caller rbp is at (rbp - 0x50) + 0x50 + 0x28 - 0x8 = rbp + 0x20? No.
    // Compute: rsp_after_sub = rbp-0x50; pushes occupy 0x28; entry_rsp = rbp-0x50+0x28+0x50 = rbp+0x28;
    // saved rbp = entry_rsp - 0x8 = rbp+0x20.
    if rbp > 0x1000 {
        let saved_caller_rbp = unsafe { (rbp as *const u64).add(4).read_unaligned() };
        eprintln!("[netherite]   saved caller rbp = 0x{saved_caller_rbp:x}");
        if saved_caller_rbp > 0x1000 {
            let b70 = unsafe { (saved_caller_rbp as *const u8).add(0x70).read_unaligned() };
            let bc0 = unsafe { (saved_caller_rbp as *const u8).add(0xc0).read_unaligned() };
            eprintln!("[netherite]   caller [rbp+0x70]={b70:#x} [rbp+0xc0]={bc0:#x}");
            // Print the 16 bytes being hashed (at caller rbp+0x80)
            let data_ptr = (saved_caller_rbp as usize + 0x80) as *const u8;
            let mut hex = String::new();
            for i in 0..16 {
                hex.push_str(&format!("{:02x} ", unsafe {
                    data_ptr.add(i).read_unaligned()
                }));
            }
            eprintln!("[netherite]   caller [rbp+0x80] (16 bytes): {hex}");
            // edi = caller rbp - 0x80 (stored in 0x140ad6b50 as rbp=edi+0x80)
            let edi = saved_caller_rbp as usize - 0x80;
            eprintln!("[netherite]   inferred edi = 0x{edi:x}");
            // [edi+0x3e8] = COM interface pointer
            let com_ptr = unsafe { (edi as *const u64).add(0x3e8 / 8).read_unaligned() };
            eprintln!("[netherite]   [edi+0x3e8] = 0x{com_ptr:x}");
            // Read init globals
            let global_block = unsafe { (0x152881638usize as *const u64).read_unaligned() };
            let success_flag = unsafe { (0x152881654usize as *const u32).read_unaligned() };
            eprintln!("[netherite]   global 0x152881638 = 0x{global_block:x}  success_flag(0x152881654) = {success_flag}");
            if global_block != 0 {
                let dispatch_fn = unsafe { (global_block as *const u64).add(1).read_unaligned() };
                eprintln!("[netherite]   [global_block+0x8] = 0x{dispatch_fn:x}");
            }
            // Read 0x14ea3a150 globals
            let guard2 = unsafe { (0x1528acee0usize as *const u32).read_unaligned() };
            let flag2 = unsafe { (0x1528acee8usize as *const u32).read_unaligned() };
            eprintln!("[netherite]   guard2(0x1528acee0) = {guard2}  flag2(0x1528acee8) = {flag2}");
            let g152881560 = unsafe { (0x152881560usize as *const u32).read_unaligned() };
            eprintln!("[netherite]   0x152881560 = {g152881560}");
            let guard3 = unsafe { (0x152881564usize as *const u32).read_unaligned() };
            let flag3 = unsafe { (0x15288157cusize as *const u32).read_unaligned() };
            eprintln!("[netherite]   guard3(0x152881564) = {guard3}  flag3(0x15288157c) = {flag3}");
            // Skip com_ptr dereference: the stored value is not a full pointer
            // and dereferencing it faults inside this handler.
        }
    }
    eprintln!(
        "[netherite]   [rsp]=0x{ret_on_stack:x} (image+0x{:x})",
        ret_on_stack.wrapping_sub(base)
    );
    // Scan the stack for values that look like return addresses into the image.
    eprintln!("[netherite]   stack scan (rsp..rsp+0x200): values in image range");
    let mut addr = rsp;
    while addr < rsp + 0x200 {
        // SAFETY: best-effort read; stop if unreadable.
        let val = unsafe { (addr as *const u64).read_unaligned() };
        let rva = val.wrapping_sub(base);
        if rva < 0x10000000 && val > base && val < base + 0x10000000 {
            eprintln!(
                "[netherite]     rsp+0x{:x}: 0x{val:x} (image+0x{rva:x})",
                addr - rsp
            );
        }
        addr += 8;
    }
    // Skip the heavy frame walk; print only the immediate return address.
    let ret0 = unsafe { (rsp as *const u64).read_unaligned() };
    eprintln!(
        "[netherite]   ret@rsp = 0x{ret0:x} (image+0x{:x})",
        ret0.wrapping_sub(base)
    );
    // Print backtrace using libc backtrace().
    let mut bt: [*mut c_void; 64] = [std::ptr::null_mut(); 64];
    let n = unsafe { backtrace(bt.as_mut_ptr(), 64) };
    eprintln!("[netherite] backtrace ({n} frames):");
    for i in 0..n as usize {
        let mut dlinfo = DlInfo {
            dli_fname: std::ptr::null(),
            dli_fbase: std::ptr::null_mut(),
            dli_sname: std::ptr::null(),
            dli_saddr: std::ptr::null_mut(),
        };
        let dlret = unsafe { dladdr(bt[i], &mut dlinfo) };
        let name = if dlret != 0 && !dlinfo.dli_sname.is_null() {
            unsafe {
                std::ffi::CStr::from_ptr(dlinfo.dli_sname)
                    .to_string_lossy()
                    .into_owned()
            }
        } else {
            String::from("<unknown>")
        };
        let lib = if dlret != 0 && !dlinfo.dli_fname.is_null() {
            unsafe {
                std::ffi::CStr::from_ptr(dlinfo.dli_fname)
                    .to_string_lossy()
                    .into_owned()
            }
        } else {
            String::from("<none>")
        };
        eprintln!(
            "  #{}: 0x{:x} {}+0x{:x} ({})",
            i,
            bt[i] as usize,
            name,
            bt[i] as usize - dlinfo.dli_saddr as usize,
            lib
        );
    }
    eprintln!("[netherite] no signal handler is faked; aborting");
    std::process::abort();
}

/// Install the reporter and record the image base for RVA reporting.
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
        // SAFETY: `action` matches the glibc ABI for `sigaction`.
        unsafe {
            sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}
