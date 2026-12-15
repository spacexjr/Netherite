//! Minimal TEB/PEB so Win64 code can run on Linux.
//!
//! The CRT entry does not touch `gs` until `__scrt_acquire_startup_lock`:
//!
//! ```text
//! mov rax, gs:[0x30]   ; TEB.NtTib.Self
//! mov rcx, [rax+8]     ; TEB.NtTib.StackBase, used as the per-thread token
//! lock cmpxchg rcx, [startup_lock]
//! ```
//!
//! On Linux user space `gs` is normally 0, so that read faults at address
//! `0x30`. This module allocates a real `TEB` and `PEB`, fills the fields the
//! Windows ABI defines, and installs the TEB as the `gs` base with
//! `arch_prctl(ARCH_SET_GS, ...)`.
//!
//! Layouts follow the public Win64 `_TEB`/`_PEB` definitions:
//!
//! - TEB `+0x08` StackBase, `+0x10` StackLimit, `+0x30` Self,
//!   `+0x40` ClientId, `+0x58` ThreadLocalStoragePointer, `+0x60` PEB.
//! - PEB `+0x08` ImageBaseAddress.
//!
//! Only fields with a verified consumer are filled; the rest stay zero rather
//! than being guessed. Accessors and a test pin the offsets.
//!
//! provenance: reconstructed — evidence: Win64 `_TEB`/`_PEB` layout and the
//! disassembly of `__scrt_acquire_startup_lock` at `0x14e935ce4`
//! (`analysis/reports/entry-execution.md`).

use std::cell::Cell;
use std::ffi::c_void;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};

const SYS_ARCH_PRCTL: i64 = 158;
const ARCH_SET_GS: i32 = 0x1001;

// TEB word offsets (bytes / 8).
const TEB_STACK_BASE: usize = 0x08 >> 3;
const TEB_STACK_LIMIT: usize = 0x10 >> 3;
const TEB_SELF: usize = 0x30 >> 3;
const TEB_PROCESS_ID: usize = 0x40 >> 3;
const TEB_THREAD_ID: usize = 0x48 >> 3;
const TEB_PEB: usize = 0x60 >> 3;
const TEB_TLS_POINTER: usize = 0x58;
const TEB_WORDS: usize = 0x100 >> 3;

// PEB word offsets.
const PEB_IMAGE_BASE: usize = 0x08 >> 3;
const PEB_WORDS: usize = 0x40;

/// Win64 TEB. Stored as words so the exact offsets stay visible.
#[repr(C, align(64))]
pub struct Teb {
    words: [u64; TEB_WORDS],
}

/// Win64 PEB (only the prefix the runtime needs).
#[repr(C, align(64))]
pub struct Peb {
    words: [u64; PEB_WORDS],
}

impl Teb {
    fn new() -> Box<Self> {
        Box::new(Self {
            words: [0; TEB_WORDS],
        })
    }

    fn set(&mut self, word: usize, value: u64) {
        self.words[word] = value;
    }

    /// Read a word by byte offset (used by tests and diagnostics).
    pub fn word(&self, byte_offset: usize) -> u64 {
        self.words[byte_offset / 8]
    }
}

impl Peb {
    fn new() -> Box<Self> {
        Box::new(Self {
            words: [0; PEB_WORDS],
        })
    }

    fn set(&mut self, word: usize, value: u64) {
        self.words[word] = value;
    }

    pub fn word(&self, byte_offset: usize) -> u64 {
        self.words[byte_offset / 8]
    }
}

#[repr(C, align(8))]
struct PthreadAttr([u8; 64]);

extern "C" {
    fn pthread_self() -> usize;
    fn pthread_getattr_np(thread: usize, attr: *mut PthreadAttr) -> i32;
    fn pthread_attr_getstack(
        attr: *const PthreadAttr,
        stack_addr: *mut *mut c_void,
        stack_size: *mut usize,
    ) -> i32;
    fn pthread_attr_destroy(attr: *mut PthreadAttr) -> i32;
}

/// `(stack limit, stack base)` of the current pthread, in Windows order.
pub fn current_stack_bounds() -> io::Result<(u64, u64)> {
    // SAFETY: `attr` is a correctly sized, zeroed pthread_attr_t buffer and
    // each call is checked for failure.
    unsafe {
        let mut attr = PthreadAttr([0; 64]);
        if pthread_getattr_np(pthread_self(), &mut attr) != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut addr: *mut c_void = std::ptr::null_mut();
        let mut size: usize = 0;
        let result = pthread_attr_getstack(&attr, &mut addr, &mut size);
        pthread_attr_destroy(&mut attr);
        if result != 0 {
            return Err(io::Error::last_os_error());
        }
        let limit = addr as u64;
        let base = limit.saturating_add(size as u64);
        if base == 0 {
            return Err(io::Error::other("empty thread stack"));
        }
        Ok((limit, base))
    }
}

fn set_gs_base(base: u64) -> io::Result<()> {
    let result: i64;
    // SAFETY: arch_prctl(ARCH_SET_GS) only changes the current thread's GS
    // base, which glibc does not use on x86_64 (it uses FS for TLS).
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") SYS_ARCH_PRCTL => result,
            in("rdi") ARCH_SET_GS as i64,
            in("rsi") base as i64,
            lateout("rcx") _,
            lateout("r11") _,
        );
    }
    if result != 0 {
        return Err(io::Error::from_raw_os_error(-result as i32));
    }
    Ok(())
}

/// The process PEB is shared by all PE threads.
static PEB_ADDRESS: AtomicU64 = AtomicU64::new(0);
thread_local! { static TEB_ADDRESS: Cell<u64> = const { Cell::new(0) }; }

/// Allocate the TEB/PEB and install the TEB as the `gs` base.
///
/// The structures are intentionally leaked: they must outlive every call into
/// the Windows image, which is the rest of the process.
pub fn install(image_base: u64) -> io::Result<u64> {
    let (stack_limit, stack_base) = current_stack_bounds()?;

    let mut teb = Teb::new();
    let mut peb = Peb::new();
    let teb_address = teb.as_mut() as *mut Teb as u64;
    let peb_address = peb.as_mut() as *mut Peb as u64;

    teb.set(TEB_STACK_LIMIT, stack_limit);
    teb.set(TEB_STACK_BASE, stack_base);
    teb.set(TEB_SELF, teb_address);
    teb.set(TEB_PROCESS_ID, u64::from(std::process::id()));
    teb.set(TEB_THREAD_ID, u64::from(crate::thread_id()));
    teb.set(TEB_PEB, peb_address);
    peb.set(PEB_IMAGE_BASE, image_base);

    set_gs_base(teb_address)?;

    // SAFETY: ownership is transferred to the process for its lifetime; the
    // pointers are never freed and remain valid while `gs` points at them.
    std::mem::forget(teb);
    std::mem::forget(peb);
    PEB_ADDRESS.store(peb_address, Ordering::Release);
    TEB_ADDRESS.with(|slot| slot.set(teb_address));
    Ok(teb_address)
}

/// Installed TEB address, or 0.
pub fn teb_address() -> u64 {
    TEB_ADDRESS.with(Cell::get)
}

/// Install a per-thread TEB while reusing the process PEB.
pub fn install_thread() -> io::Result<u64> {
    let peb_address = PEB_ADDRESS.load(Ordering::Acquire);
    if peb_address == 0 {
        return Err(io::Error::other("process PEB has not been installed"));
    }
    let (stack_limit, stack_base) = current_stack_bounds()?;
    let mut teb = Teb::new();
    let teb_address = teb.as_mut() as *mut Teb as u64;
    teb.set(TEB_STACK_LIMIT, stack_limit);
    teb.set(TEB_STACK_BASE, stack_base);
    teb.set(TEB_SELF, teb_address);
    teb.set(TEB_PROCESS_ID, u64::from(std::process::id()));
    teb.set(TEB_THREAD_ID, u64::from(crate::thread_id()));
    teb.set(TEB_PEB, peb_address);
    set_gs_base(teb_address)?;
    std::mem::forget(teb);
    TEB_ADDRESS.with(|slot| slot.set(teb_address));
    Ok(teb_address)
}

/// Set `TEB.ThreadLocalStoragePointer` (`+0x58`).
///
/// Returns false when no TEB has been installed.
pub fn set_thread_local_storage_pointer(value: u64) -> bool {
    let address = teb_address();
    if address == 0 {
        return false;
    }
    // SAFETY: `address` is the leaked TEB installed by this module, and +0x58
    // is the documented ThreadLocalStoragePointer field.
    unsafe {
        *((address + (TEB_TLS_POINTER as u64)) as *mut u64) = value;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_offsets_match_the_word_array() {
        let teb = Teb::new();
        assert_eq!(TEB_SELF * 8, 0x30);
        assert_eq!(TEB_STACK_BASE * 8, 0x08);
        assert_eq!(TEB_PEB * 8, 0x60);
        assert_eq!(TEB_PROCESS_ID * 8, 0x40);
        assert_eq!(PEB_IMAGE_BASE * 8, 0x08);
        assert_eq!(std::mem::size_of::<Teb>() % 64, 0);
        assert_eq!(teb.word(0x30), 0);
    }

    #[test]
    fn stack_bounds_are_ordered() {
        let (limit, base) = current_stack_bounds().expect("thread stack");
        assert!(base > limit);
        // The current frame must be inside the reported stack range.
        let frame = &limit as *const u64 as u64;
        assert!(frame > limit && frame < base);
    }
}
