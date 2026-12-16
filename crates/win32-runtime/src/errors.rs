//! Win32 error-handling and debug-output subset.
//!
//! These are the `api-ms-win-core-errorhandling` / `debug` imports the target
//! and its DLLs touch during startup: the last-error slot, error-mode flags and
//! the top-level unhandled-exception filter. Each call keeps real state (it is
//! not a no-op), so `GetLastError` observes what `SetLastError` wrote and
//! `SetUnhandledExceptionFilter` returns the previously installed filter.
//!
//! provenance: reimplemented — evidence: the `api-ms-win-core-errorhandling-*`
//! and `api-ms-win-core-debug-*` imports of the target and documented Win32
//! semantics.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

thread_local! {
    static LAST_ERROR: Cell<u32> = const { Cell::new(0) };
    static THREAD_ERROR_MODE: Cell<u32> = const { Cell::new(0) };
}

/// `DWORD GetLastError(void)`
pub extern "win64" fn get_last_error() -> u32 {
    LAST_ERROR.with(Cell::get)
}

/// `void SetLastError(DWORD error)`
pub extern "win64" fn set_last_error(error: u32) {
    LAST_ERROR.with(|slot| slot.set(error));
}

/// Process-wide error mode (`SEM_*` flags).
static PROCESS_ERROR_MODE: AtomicU32 = AtomicU32::new(0);

/// `UINT SetErrorMode(UINT mode)` — returns the previous process mode.
pub extern "win64" fn set_error_mode(mode: u32) -> u32 {
    PROCESS_ERROR_MODE.swap(mode, Ordering::SeqCst)
}

/// `BOOL SetThreadErrorMode(DWORD mode, LPDWORD old_mode)`
pub extern "win64" fn set_thread_error_mode(mode: u32, old_mode: *mut u32) -> i32 {
    let previous = THREAD_ERROR_MODE.with(|slot| slot.replace(mode));
    if !old_mode.is_null() {
        // SAFETY: the caller passes a writable DWORD.
        unsafe { *old_mode = previous };
    }
    1
}

/// `DWORD GetThreadErrorMode(void)`
pub extern "win64" fn get_thread_error_mode() -> u32 {
    THREAD_ERROR_MODE.with(Cell::get)
}

/// Address of the currently installed top-level exception filter, if any.
static UNHANDLED_FILTER: AtomicUsize = AtomicUsize::new(0);

/// `LPTOP_LEVEL_EXCEPTION_FILTER SetUnhandledExceptionFilter(filter)`
///
/// Stores the filter and returns the previous one, exactly like Win32.
pub extern "win64" fn set_unhandled_exception_filter(filter: usize) -> usize {
    UNHANDLED_FILTER.swap(filter, Ordering::SeqCst)
}

/// `LONG UnhandledExceptionFilter(EXCEPTION_POINTERS *)`
///
/// Only called by the OS when an exception escapes user code. This runtime does
/// not yet dispatch structured exceptions, so it reports "continue search"
/// (`EXCEPTION_CONTINUE_SEARCH = 0`) rather than pretending a handler ran.
pub extern "win64" fn unhandled_exception_filter(_exception_pointers: usize) -> i32 {
    0
}

/// `void OutputDebugStringA(const char *text)` — delivered to stderr.
pub extern "win64" fn output_debug_string_a(text: *const i8) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller passes a NUL-terminated ANSI string.
    let message = unsafe { std::ffi::CStr::from_ptr(text) }.to_string_lossy();
    eprintln!("[output-debug-string] {message}");
}

/// `int initWERHandler(void)` — Windows Error Reporting handler initialization.
///
/// No-op on Linux: WER is not available. Returns 0 (success) so callers
/// continue the boot path. provenance: reimplemented — evidence: WERHandler.dll
/// export.
pub extern "win64" fn init_wer_handler() -> i32 {
    0
}

/// `void OutputDebugStringW(const wchar_t *text)` — delivered to stderr.
pub extern "win64" fn output_debug_string_w(text: *const u16) {
    if text.is_null() {
        return;
    }
    let mut length = 0usize;
    // SAFETY: the caller passes a NUL-terminated UTF-16 string.
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
        let slice = std::slice::from_raw_parts(text, length);
        eprintln!("[output-debug-string] {}", String::from_utf16_lossy(slice));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_error_roundtrips_per_thread() {
        set_last_error(5);
        assert_eq!(get_last_error(), 5);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                // A fresh thread starts at zero, like Win32.
                assert_eq!(get_last_error(), 0);
                set_last_error(9);
                assert_eq!(get_last_error(), 9);
            });
        });
        assert_eq!(get_last_error(), 5);
    }

    #[test]
    fn error_mode_returns_previous_value() {
        let previous = set_error_mode(0x8001);
        assert_eq!(set_error_mode(0), 0x8001);
        let mut old = 0u32;
        assert_eq!(set_thread_error_mode(0x8003, &mut old), 1);
        assert_eq!(get_thread_error_mode(), 0x8003);
        assert_eq!(set_thread_error_mode(0, &mut old), 1);
        assert_eq!(old, 0x8003);
        let _ = previous;
    }

    #[test]
    fn unhandled_filter_returns_previous() {
        let first = set_unhandled_exception_filter(0x1234);
        assert_eq!(set_unhandled_exception_filter(0), 0x1234);
        assert_eq!(set_unhandled_exception_filter(first), 0);
        assert_eq!(unhandled_exception_filter(0), 0);
    }
}
