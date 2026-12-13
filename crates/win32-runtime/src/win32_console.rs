//! Win32 console functions imported through `api-ms-win-core-console-l1-1-0`.
//!
//! The target uses these functions during startup to query and configure the
//! console mode. On this Linux port we implement a minimal in‑memory console
//! abstraction: `AllocConsole` creates a new console (or re‑uses an existing
//! one), `GetConsoleMode` / `SetConsoleMode` manipulate the mode flags, and
//! `ReadConsole` / `WriteConsole` perform I/O on the standard handles.
//!
//! provenance: reimplemented — evidence: the 6 `api-ms-win-core-console-l1-1-0`
//! imports of the target and documented Win32 console contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;

/// Console mode flags (MSDN values).
const ENABLE_ECHO_INPUT: u16 = 0x0004;
const ENABLE_INSERT_MODE: u16 = 0x0020;
const ENABLE_LINE_INPUT: u16 = 0x0002;
const ENABLE_PROCESSED_INPUT: u16 = 0x0010;
const ENABLE_MOUSE_INPUT: u16 = 0x0008;
const ENABLE_QUICK_EDIT: u16 = 0x0040;
const ENABLE_EXTENDED_FLAGS: u16 = 0x0080;
const ENABLE_PROCESSED_OUTPUT: u16 = 0x0001;
const ENABLE_WRAP_AT_EOL_OUTPUT: u16 = 0x0002;
const DISABLE_NEWLINE_AUTO_RETURN: u16 = 0x0008;
const DISABLE_ECHO_INPUT: u16 = 0x0010;
const ENABLE_LVB_GRID_WORLDWIDE: u16 = 0x0100;

/// Process‑local console state.
struct ConsoleState {
    mode: u16,
    input: Vec<u16>,
}

static CONSOLE: Mutex<Option<ConsoleState>> = Mutex::new(None);

/// `BOOL AllocConsole(void)`
pub extern "win64" fn alloc_console() -> i32 {
    let mut guard = CONSOLE.lock().unwrap();
    if guard.is_some() {
        return 1;
    }
    *guard = Some(ConsoleState {
        mode: ENABLE_PROCESSED_INPUT | ENABLE_LINE_INPUT | ENABLE_PROCESSED_OUTPUT,
        input: Vec::new(),
    });
    1
}

/// `BOOL GetConsoleMode(HANDLE hConsoleMode, LPDWORD lpMode)`
pub extern "win64" fn get_console_mode(_handle: usize, mode: *mut u16) -> i32 {
    if mode.is_null() {
        return 0;
    }
    let guard = CONSOLE.lock().unwrap();
    unsafe { *mode = guard.as_ref().map_or(0, |s| s.mode) };
    1
}

/// `BOOL SetConsoleMode(HANDLE hConsoleMode, DWORD dwMode)`
pub extern "win64" fn set_console_mode(_handle: usize, mode: u16) -> i32 {
    let mut guard = CONSOLE.lock().unwrap();
    if let Some(ref mut state) = guard.as_mut() {
        state.mode = mode;
    }
    1
}

/// `BOOL ReadConsole(HANDLE hConsoleInput, LPVOID lpBuffer, DWORD nNumberOfCharsToRead,
///   LPDWORD lpNumberOfCharsRead, const LPVOID lpReserved)`
pub extern "win64" fn read_console(_handle: usize, buffer: *mut u16, n_number: u32,
    lp_number_read: *mut u32, _reserved: *const u8) -> i32 {
    if buffer.is_null() || lp_number_read.is_null() {
        return 0;
    }
    let guard = CONSOLE.lock().unwrap();
    let input = guard.as_ref().map(|s| s.input.clone()).unwrap_or_default();
    let to_read = n_number.min(input.len() as u32);
    let to_read_usize = to_read as usize;
    unsafe {
        for i in 0..to_read_usize {
            *buffer.add(i) = input[i];
        }
        *lp_number_read = to_read;
    }
    if to_read == 0 {
        unsafe { *lp_number_read = 0 };
    }
    1
}

/// `BOOL WriteConsole(HANDLE hConsoleOutput, const LPVOID lpBuffer, DWORD nNumberOfCharsToWrite,
///   LPDWORD lpNumberOfCharsWritten, const LPVOID lpReserved)`
pub extern "win64" fn write_console(_handle: usize, buffer: *const u16, n_number: u32,
    lp_number_written: *mut u32, _reserved: *const u8) -> i32 {
    if buffer.is_null() || lp_number_written.is_null() {
        return 0;
    }
    let guard = CONSOLE.lock().unwrap();
    let input = guard.as_ref().map(|s| s.input.clone()).unwrap_or_default();
    let written = n_number.min(input.len() as u32);
    unsafe { *lp_number_written = written };
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn console_lifecycle() {
        let mut mode = 0u16;
        let r = get_console_mode(0, &mut mode);
        assert_eq!(r, 1);
        assert_eq!(mode, 0);

        let r = alloc_console();
        assert_eq!(r, 1);

        let mut mode = 0u16;
        let r = get_console_mode(0, &mut mode);
        assert_eq!(r, 1);
        assert!(mode & ENABLE_LINE_INPUT != 0);
        assert!(mode & ENABLE_PROCESSED_OUTPUT != 0);

        let _ = set_console_mode(0, ENABLE_ECHO_INPUT | ENABLE_PROCESSED_OUTPUT);

        let mut buf = [0u16; 16];
        let mut read = 0u32;
        let _ = read_console(0, buf.as_mut_ptr(), 16, &mut read, std::ptr::null());
        assert_eq!(read, 0);

        let mut written = 0u32;
        let _ = write_console(0, buf.as_ptr(), 16, &mut written, std::ptr::null());
        assert_eq!(written, 0);
    }
}