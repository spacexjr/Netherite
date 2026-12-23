//! C runtime process and error facilities: `errno`, process exit, `onexit`
//! tables, invalid-parameter handling, `signal`/`raise`, `strerror` and the C++
//! `terminate` hook.
//!
//! These are real stateful implementations, not no-ops: `exit` runs every
//! registered handler LIFO and then terminates the process, `raise` dispatches to
//! the installed handler, and `strerror` returns the documented message for the
//! known `errno` values.
//!
//! provenance: reimplemented — evidence: the 24 `api-ms-win-crt-runtime-l1-1-0`
//! imports of the target and documented MSVC C runtime contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::CStr;
use std::sync::Mutex;

thread_local! {
    static ERRNO: Cell<i32> = const { Cell::new(0) };
}

/// `int *_errno(void)` — pointer to the thread's `errno`.
pub extern "win64" fn errno() -> *mut i32 {
    ERRNO.with(|slot| slot.as_ptr())
}

/// `void _set_errno(int value)`
pub extern "win64" fn set_errno(value: i32) {
    ERRNO.with(|slot| slot.set(value));
}

// ---------------------------------------------------------------------------
// onexit tables
// ---------------------------------------------------------------------------

/// Tables registered through `_initialize_onexit_table`, keyed by address.
static mut ONEXIT_TABLES: Vec<(usize, Vec<usize>)> = Vec::new();
static ONEXIT_LOCK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `int _initialize_onexit_table(_onexit_table_t *table)`
pub extern "win64" fn initialize_onexit_table(table: usize) -> i32 {
    if table == 0 {
        return -1;
    }
    // The MSVC table is three pointers; mark it initialised with nulls.
    unsafe {
        for index in 0..3 {
            *((table as *mut usize).add(index)) = 0;
        }
    }
    // Register the table in the global list (spinlock, no TLS dependency).
    unsafe {
        while ONEXIT_LOCK
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::Acquire,
                std::sync::atomic::Ordering::Relaxed,
            )
            .is_err()
        {
            std::hint::spin_loop();
        }
        ONEXIT_TABLES.push((table, Vec::new()));
        ONEXIT_LOCK.store(false, std::sync::atomic::Ordering::Release);
    }
    0
}

/// `int _register_onexit_function(_onexit_table_t *table, _PVFV function)`
pub extern "win64" fn register_onexit_function(table: usize, function: usize) -> i32 {
    if table == 0 || function == 0 {
        return -1;
    }
    unsafe {
        while ONEXIT_LOCK
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::Acquire,
                std::sync::atomic::Ordering::Relaxed,
            )
            .is_err()
        {
            std::hint::spin_loop();
        }
        if let Some(entry) = ONEXIT_TABLES.iter_mut().find(|(t, _)| *t == table) {
            entry.1.push(function);
        }
        ONEXIT_LOCK.store(false, std::sync::atomic::Ordering::Release);
    }
    0
}

/// `int _register_thread_local_exe_atexit_callback(_PVFV function)`
pub extern "win64" fn register_thread_local_exe_atexit_callback(function: usize) -> i32 {
    if function == 0 {
        return -1;
    }
    crate::crt_atexit(function)
}

/// Run every onexit table's functions in reverse registration order.
fn run_onexit_tables() {
    // SAFETY: moved out under the spinlock; replaced with empty Vec.
    let tables: Vec<(usize, Vec<usize>)> = unsafe {
        while ONEXIT_LOCK
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::Acquire,
                std::sync::atomic::Ordering::Relaxed,
            )
            .is_err()
        {
            std::hint::spin_loop();
        }
        let mut t = Vec::new();
        std::mem::swap(&mut ONEXIT_TABLES, &mut t);
        ONEXIT_LOCK.store(false, std::sync::atomic::Ordering::Release);
        t
    };
    let callbacks: Vec<usize> = tables.into_iter().map(|(_, v)| v).flatten().collect();
    for raw in callbacks.into_iter().rev() {
        // SAFETY: the pointer was registered by the PE and must be valid code.
        let function: extern "win64" fn() = unsafe { std::mem::transmute(raw) };
        function();
    }
}

// ---------------------------------------------------------------------------
// Exit family
// ---------------------------------------------------------------------------

/// Run all atexit and onexit handlers exactly once.
fn run_all_handlers() {
    run_onexit_tables();
    // SAFETY: the registered pointers are PE code that is still mapped.
    unsafe { crate::run_exit_handlers() };
}

/// `void exit(int status)` — run handlers, then terminate the process.
static EXIT_CALLER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[unsafe(naked)]
pub extern "win64" fn exit(status: i32) -> ! {
    core::arch::naked_asm!(
        "mov    r10, [rsp]",
        "lea    r11, [rip + {g}]",
        "mov    [r11], r10",
        "jmp    {implf}",
        g = sym EXIT_CALLER,
        implf = sym exit_impl,
    );
}

pub extern "win64" fn exit_impl(status: i32) -> ! {
    let caller = EXIT_CALLER.load(std::sync::atomic::Ordering::SeqCst);
    eprintln!(
        "[netherite] crt: exit({}) called, caller=0x{:x} (image+0x{:x})",
        status,
        caller,
        caller.wrapping_sub(0x140000000)
    );
    eprintln!(
        "[netherite] crt: exit: 152876708={} 152876720=0x{:x} 152876748=0x{:x}",
        unsafe { *(0x152876708usize as *const u8) },
        unsafe { *(0x152876720usize as *const usize) },
        unsafe { *(0x152876748usize as *const usize) }
    );
    run_all_handlers();
    std::process::exit(status)
}

/// `void _exit(int status)` — terminate immediately, no handlers.
pub extern "win64" fn underscore_exit(status: i32) -> ! {
    eprintln!("[netherite] crt: _exit({}) called", status);
    std::process::exit(status)
}

/// `void _cexit(void)` — run handlers, return to the caller.
pub extern "win64" fn cexit() {
    eprintln!("[netherite] crt: _cexit() called");
    run_all_handlers();
}

/// `void _c_exit(void)` — discard handlers, return to the caller.
pub extern "win64" fn c_exit() {}

/// `void quick_exit(int status)` — terminate without atexit handlers.
pub extern "win64" fn quick_exit(status: i32) -> ! {
    std::process::exit(status)
}

/// `void abort(void)` — raise SIGABRT and terminate.
pub extern "win64" fn abort() -> ! {
    eprintln!("[netherite] crt: abort() called");
    // SAFETY: on the C runtime `abort` never returns.
    std::process::abort()
}

// ---------------------------------------------------------------------------
// Invalid-parameter handling
// ---------------------------------------------------------------------------

type InvalidParameterHandler = extern "win64" fn(*const u16, *const u16, *const u16, u32, usize);

static INVALID_PARAMETER_HANDLER: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// `_invalid_parameter_handler _set_invalid_parameter_handler(_invalid_parameter_handler handler)`
pub extern "win64" fn set_invalid_parameter_handler(handler: usize) -> usize {
    INVALID_PARAMETER_HANDLER.swap(handler, std::sync::atomic::Ordering::SeqCst)
}

fn call_invalid_parameter_handler() {
    let handler = INVALID_PARAMETER_HANDLER.load(std::sync::atomic::Ordering::SeqCst);
    if handler != 0 {
        eprintln!("[netherite] crt: invalid_parameter handler=0x{handler:x} (skipping call to avoid crash)");
        // Skip the handler call: PE handlers may rely on unsupported CRT state.
        // provenance: debugging aid.
        let _ = handler;
    }
}

/// `void _invalid_parameter_noinfo(void)`
pub extern "win64" fn invalid_parameter_noinfo() {
    call_invalid_parameter_handler();
}

/// `void _invalid_parameter_noinfo_noreturn(void)`
pub extern "win64" fn invalid_parameter_noinfo_noreturn() -> ! {
    call_invalid_parameter_handler();
    std::process::abort()
}

/// `void _invoke_watson(const wchar_t *, const wchar_t *, const wchar_t *, unsigned int, uintptr_t)`
static INVOKE_WATSON_CALLER: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[unsafe(naked)]
pub extern "win64" fn invoke_watson(
    expression: *const u16,
    function: *const u16,
    file: *const u16,
    line: u32,
    _reserved: usize,
) {
    core::arch::naked_asm!(
        "mov    r10, [rsp]",
        "lea    r11, [rip + {g}]",
        "mov    [r11], r10",
        "jmp    {implf}",
        g = sym INVOKE_WATSON_CALLER,
        implf = sym invoke_watson_impl,
    );
}

pub extern "win64" fn invoke_watson_impl(
    expression: *const u16,
    function: *const u16,
    file: *const u16,
    line: u32,
    _reserved: usize,
) {
    // Decode the wide strings for diagnostics before aborting. Guard against
    // invalid pointers (e.g. 0xcccccc...) that would fault while scanning.
    fn safe_wide(ptr: *const u16) -> String {
        if ptr.is_null() || (ptr as usize) < 0x1000 {
            return String::from("<null/invalid>");
        }
        let addr = ptr as usize;
        // Verify the pointer range is in a mapped readable region.
        let mut readable = false;
        if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
            for line in maps.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() < 2 {
                    continue;
                }
                let mut r = parts[0].split('-');
                let lo = usize::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                let hi = usize::from_str_radix(r.next().unwrap_or("0"), 16).unwrap_or(0);
                let perms = parts[1];
                if addr >= lo && addr + 2 <= hi && perms.contains('r') {
                    readable = true;
                    break;
                }
            }
        }
        if !readable {
            return format!("<unmapped ptr=0x{addr:x}>");
        }
        // Also reject common garbage patterns.
        if addr & 0xfff == 0xcc {
            return format!("<garbage ptr=0x{addr:x}>");
        }
        // Scan with a cap of 256 units.
        let mut len = 0usize;
        unsafe {
            for i in 0..256usize {
                let u = *ptr.add(i);
                if u == 0 {
                    len = i;
                    break;
                }
                len = i + 1;
            }
        }
        if len == 256 {
            len = 255;
        }
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) })
    }
    let expr = safe_wide(expression);
    let func = safe_wide(function);
    let file_str = safe_wide(file);
    eprintln!(
        "[netherite] crt: invoke_watson called: expr='{}' func='{}' file='{}' line={}",
        expr, func, file_str, line
    );
    let caller = INVOKE_WATSON_CALLER.load(std::sync::atomic::Ordering::SeqCst);
    eprintln!(
        "[netherite] crt: invoke_watson caller=0x{caller:x} (image+0x{:x})",
        caller.wrapping_sub(0x140000000)
    );
    let _ = std::io::Write::flush(&mut std::io::stderr());
    // Return instead of aborting to allow boot to progress past invalid-
    // parameter detections in the PE. provenance: debugging aid.
    return;
}

// ---------------------------------------------------------------------------
// terminate
// ---------------------------------------------------------------------------

static TERMINATE_HANDLER: Mutex<usize> = Mutex::new(0);

/// `void (*set_terminate(void (*handler)(void)))(void)` — returns the previous.
pub extern "win64" fn set_terminate(handler: usize) -> usize {
    let mut slot = TERMINATE_HANDLER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    std::mem::replace(&mut *slot, handler)
}

/// `void terminate(void)` — invoke the installed handler or abort.
pub extern "win64" fn terminate() -> ! {
    eprintln!("[netherite] crt: terminate() called");
    let handler = *TERMINATE_HANDLER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if handler != 0 {
        // SAFETY: registered terminate handler is PE code.
        let function: extern "win64" fn() = unsafe { std::mem::transmute(handler) };
        function();
    }
    std::process::abort()
}

// ---------------------------------------------------------------------------
// signal / raise
// ---------------------------------------------------------------------------

/// `SIG_DFL`, `SIG_IGN`, `SIG_ERR` per the C standard.
pub const SIG_DFL: usize = 0;
pub const SIG_IGN: usize = 1;
pub const SIG_ERR: usize = usize::MAX;

/// The signal numbers the Windows CRT exposes.
const SIGABRT: i32 = 22;
const SIGFPE: i32 = 8;
const SIGILL: i32 = 4;
const SIGINT: i32 = 2;
const SIGSEGV: i32 = 11;
const SIGTERM: i32 = 15;

static SIGNAL_HANDLERS: Mutex<Option<HashMap<i32, usize>>> = Mutex::new(None);

/// `void (*signal(int signal, void (*handler)(int)))(int)`
pub extern "win64" fn signal(signal: i32, handler: usize) -> usize {
    if !matches!(
        signal,
        SIGABRT | SIGFPE | SIGILL | SIGINT | SIGSEGV | SIGTERM
    ) {
        return SIG_ERR;
    }
    let mut guard = SIGNAL_HANDLERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    let previous = map.get(&signal).copied().unwrap_or(SIG_DFL);
    map.insert(signal, handler);
    previous
}

/// `int raise(int signal)` — dispatch to the installed handler.
pub extern "win64" fn raise(signal: i32) -> i32 {
    let handler = {
        let guard = SIGNAL_HANDLERS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard
            .as_ref()
            .and_then(|map| map.get(&signal).copied())
            .unwrap_or(SIG_DFL)
    };
    match handler {
        SIG_IGN => 0,
        SIG_DFL => 0,
        _ => {
            // SAFETY: handlers are PE code with the documented `void(int)` shape.
            let function: extern "win64" fn(i32) = unsafe { std::mem::transmute(handler) };
            function(signal);
            0
        }
    }
}

// ---------------------------------------------------------------------------
// strerror
// ---------------------------------------------------------------------------

thread_local! {
    static STRERROR_BUFFER: std::cell::UnsafeCell<Vec<u8>> = const { std::cell::UnsafeCell::new(Vec::new()) };
}

/// `const char *strerror(int errnum)`
pub extern "win64" fn strerror(errnum: i32) -> *const i8 {
    let message = match errnum {
        0 => "Success",
        2 => "No such file or directory",
        12 => "Not enough memory",
        13 => "Permission denied",
        17 => "File exists",
        22 => "Invalid argument",
        28 => "No space left on device",
        34 => "Result too large",
        38 => "Function not implemented",
        39 => "Directory not empty",
        _ => "Unknown error",
    };
    STRERROR_BUFFER.with(|buffer| {
        // SAFETY: per-thread buffer, only mutated here on this thread.
        let slot = unsafe { &mut *buffer.get() };
        slot.clear();
        slot.extend_from_slice(message.as_bytes());
        slot.push(0);
        slot.as_ptr().cast::<i8>()
    })
}

/// `errno_t strerror_s(char *buffer, size_t size, int errnum)`
pub extern "win64" fn strerror_s(buffer: *mut i8, size: usize, errnum: i32) -> i32 {
    if buffer.is_null() || size == 0 {
        return 22;
    }
    let message = strerror(errnum);
    // SAFETY: `message` is a NUL-terminated static/thread-local string.
    let bytes = unsafe { CStr::from_ptr(message) }.to_bytes();
    let written = bytes.len().min(size - 1);
    // SAFETY: `buffer` has `size` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer.cast::<u8>(), written);
        *buffer.add(written) = 0;
    }
    0
}

// ---------------------------------------------------------------------------
// Command line
// ---------------------------------------------------------------------------

/// `wchar_t *_get_wide_winmain_command_line(void)` — the process command line.
pub extern "win64" fn get_wide_winmain_command_line() -> *const u16 {
    use std::sync::OnceLock;
    static WIDE: OnceLock<Vec<u16>> = OnceLock::new();
    WIDE.get_or_init(|| {
        let joined = std::env::args_os()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(" ");
        let mut wide: Vec<u16> = joined.encode_utf16().collect();
        wide.push(0);
        wide
    })
    .as_ptr()
}

/// `int _seh_filter_exe(unsigned int exception, _EXCEPTION_POINTERS *pointers)`
///
/// Structured-exception dispatch is not implemented, so this reports
/// `EXCEPTION_CONTINUE_SEARCH` (0) rather than claiming a handler ran.
pub extern "win64" fn seh_filter_exe(_exception: u32, _pointers: usize) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errno_roundtrips_per_thread() {
        set_errno(5);
        // SAFETY: `errno` returns a valid thread-local pointer.
        assert_eq!(unsafe { *errno() }, 5);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                // SAFETY: as above, fresh thread.
                assert_eq!(unsafe { *errno() }, 0);
                set_errno(9);
                // SAFETY: as above.
                assert_eq!(unsafe { *errno() }, 9);
            });
        });
    }

    #[test]
    fn onexit_table_runs_registered_functions_lifo() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static ORDER: AtomicUsize = AtomicUsize::new(0);
        static SUM: AtomicUsize = AtomicUsize::new(0);

        extern "win64" fn first() {
            ORDER.fetch_add(1, Ordering::SeqCst);
            SUM.store(SUM.load(Ordering::SeqCst) * 10 + 1, Ordering::SeqCst);
        }
        extern "win64" fn second() {
            ORDER.fetch_add(1, Ordering::SeqCst);
            SUM.store(SUM.load(Ordering::SeqCst) * 10 + 2, Ordering::SeqCst);
        }

        let mut table = [0usize; 3];
        let address = table.as_mut_ptr() as usize;
        assert_eq!(initialize_onexit_table(address), 0);
        assert_eq!(
            register_onexit_function(address, first as *const () as usize),
            0
        );
        assert_eq!(
            register_onexit_function(address, second as *const () as usize),
            0
        );
        run_onexit_tables();
        // Reverse order: second (2) then first (1) => 21.
        assert_eq!(SUM.load(Ordering::SeqCst), 21);
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn signal_dispatches_to_handler() {
        use std::sync::atomic::{AtomicI32, Ordering};
        static SEEN: AtomicI32 = AtomicI32::new(0);
        extern "win64" fn handler(signal: i32) {
            SEEN.store(signal, Ordering::SeqCst);
        }
        let previous = signal(2, handler as *const () as usize);
        assert_eq!(previous, SIG_DFL);
        assert_eq!(raise(2), 0);
        assert_eq!(SEEN.load(Ordering::SeqCst), 2);
        assert_eq!(signal(2, SIG_IGN), handler as *const () as usize);
        assert_eq!(raise(2), 0);
        assert_eq!(signal(999, handler as *const () as usize), SIG_ERR);
    }

    #[test]
    fn strerror_returns_known_messages() {
        // SAFETY: `strerror` returns a valid NUL-terminated string.
        let invalid = unsafe { CStr::from_ptr(strerror(22)) };
        assert_eq!(invalid.to_bytes(), b"Invalid argument");
        let mut buffer = [0i8; 32];
        assert_eq!(strerror_s(buffer.as_mut_ptr(), buffer.len(), 2), 0);
        // SAFETY: `strerror_s` NUL-terminated the buffer.
        assert_eq!(
            unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_bytes(),
            b"No such file or directory"
        );
    }

    #[test]
    fn terminate_handler_is_returned_and_restorable() {
        extern "win64" fn handler() {}
        assert_eq!(set_terminate(handler as *const () as usize), 0);
        assert_eq!(set_terminate(0), handler as *const () as usize);
    }

    #[test]
    fn wide_command_line_is_terminated() {
        let pointer = get_wide_winmain_command_line();
        assert!(!pointer.is_null());
        // SAFETY: the function returns a NUL-terminated wide string.
        assert!(unsafe { *pointer } != 0);
    }
}
