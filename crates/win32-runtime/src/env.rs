//! Process environment block for the CRT wide/narrow environment functions.
//!
//! `_initialize_wide_environment` builds `__wenvp` as a double-null-terminated
//! UTF-16 `NAME=VALUE\0...\0\0` block, exactly the shape `GetEnvironmentStringsW`
//! and the CRT expect. The values come from this process's real Linux
//! environment (converted to UTF-16), not from invented data.
//!
//! The block is leaked on purpose: the CRT keeps the pointer for the process
//! lifetime.
//!
//! provenance: reimplemented — evidence: Win32 environment block format and
//! the `_initialize_wide_environment` import used by the CRT startup.

use std::sync::atomic::{AtomicPtr, Ordering};

static WIDE_BLOCK: AtomicPtr<u16> = AtomicPtr::new(std::ptr::null_mut());
static NARROW_BLOCK: AtomicPtr<i8> = AtomicPtr::new(std::ptr::null_mut());

/// Build a UTF-16 environment block from the real process environment.
fn build_wide() -> Vec<u16> {
    let mut block = Vec::new();
    for (key, value) in std::env::vars_os() {
        let entry = format!("{}={}", key.to_string_lossy(), value.to_string_lossy());
        block.extend(entry.encode_utf16());
        block.push(0);
    }
    block.push(0);
    block
}

/// `_initialize_wide_environment()` — populate `__wenvp`, return 0.
pub fn initialize_wide() -> i32 {
    if !WIDE_BLOCK.load(Ordering::Relaxed).is_null() {
        return 0;
    }
    let block: &'static mut [u16] = Box::leak(build_wide().into_boxed_slice());
    WIDE_BLOCK.store(block.as_mut_ptr(), Ordering::Relaxed);
    0
}

/// `_initialize_narrow_environment()` — populate `__envp`, return 0.
pub fn initialize_narrow() -> i32 {
    if !NARROW_BLOCK.load(Ordering::Relaxed).is_null() {
        return 0;
    }
    let mut block: Vec<i8> = Vec::new();
    for (key, value) in std::env::vars_os() {
        let entry = format!("{}={}", key.to_string_lossy(), value.to_string_lossy());
        block.extend(entry.bytes().map(|byte| byte as i8));
        block.push(0);
    }
    block.push(0);
    let block: &'static mut [i8] = Box::leak(block.into_boxed_slice());
    NARROW_BLOCK.store(block.as_mut_ptr(), Ordering::Relaxed);
    0
}

/// Current `__wenvp` (null before initialization).
pub fn wide_environment() -> *mut u16 {
    WIDE_BLOCK.load(Ordering::Relaxed)
}

/// Current `__envp` (null before initialization).
pub fn narrow_environment() -> *mut i8 {
    NARROW_BLOCK.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_environment_is_double_terminated() {
        assert_eq!(initialize_wide(), 0);
        let block = wide_environment();
        assert!(!block.is_null());
        // SAFETY: the block is a leaked, double-null-terminated wide string.
        unsafe {
            let mut index = 0;
            let mut entries = 0;
            // Walk entries, bounded to avoid an infinite loop on bad input.
            while *block.add(index) != 0 && index < 1_000_000 {
                while *block.add(index) != 0 {
                    index += 1;
                }
                index += 1;
                entries += 1;
            }
            // After the last entry there is a final terminator (double null),
            // even when the environment has zero variables.
            assert_eq!(*block.add(index), 0);
            assert!(entries < 1_000_000);
        }
    }

    #[test]
    fn initialization_is_idempotent() {
        assert_eq!(initialize_narrow(), 0);
        let first = narrow_environment();
        assert_eq!(initialize_narrow(), 0);
        assert_eq!(first, narrow_environment());
    }
}
