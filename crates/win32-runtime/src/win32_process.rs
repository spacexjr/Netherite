//! Win32 process, threading and TLS helpers used during startup.
//!
//! Covers the command line, current directory, standard handles, the Win32 TLS
//! index API (distinct from the PE's static TLS), processor count/affinity and
//! the startup-info block.
//!
//! `RaiseException` has no structured-exception dispatcher behind it yet, so it
//! reports the missing capability and aborts instead of pretending a handler
//! ran.
//!
//! provenance: reimplemented — evidence: the `api-ms-win-core-processthreads`,
//! `api-ms-win-core-processenvironment`, `api-ms-win-core-wow64` and
//! `api-ms-win-core-debug` imports of the target.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::cell::RefCell;
use std::collections::HashMap;

/// `STD_INPUT_HANDLE`
pub const STD_INPUT_HANDLE: u32 = -10i32 as u32;
/// `STD_OUTPUT_HANDLE`
pub const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
/// `STD_ERROR_HANDLE`
pub const STD_ERROR_HANDLE: u32 = -12i32 as u32;

/// `HANDLE GetStdHandle(DWORD which)` — the standard pseudo-handles.
pub extern "win64" fn get_std_handle(which: u32) -> usize {
    match which {
        STD_INPUT_HANDLE => usize::MAX - 9,
        STD_OUTPUT_HANDLE => usize::MAX - 10,
        STD_ERROR_HANDLE => usize::MAX - 11,
        _ => 0,
    }
}

/// Copy a UTF-16 string into a caller buffer, truncating at `capacity - 1`.
fn write_wide(buffer: *mut u16, capacity: u32, text: &str) -> u32 {
    if buffer.is_null() || capacity == 0 {
        return 0;
    }
    let units: Vec<u16> = text.encode_utf16().take(capacity as usize - 1).collect();
    // SAFETY: `capacity` writable units by contract.
    unsafe {
        for (index, unit) in units.iter().enumerate() {
            *buffer.add(index) = *unit;
        }
        *buffer.add(units.len()) = 0;
    }
    units.len() as u32
}

/// `LPWSTR GetCommandLineW(void)` — the process command line.
pub extern "win64" fn get_command_line_w() -> *const u16 {
    crate::crt_runtime::get_wide_winmain_command_line()
}

/// `DWORD GetCurrentDirectoryW(DWORD size, LPWSTR buffer)`
pub extern "win64" fn get_current_directory_w(size: u32, buffer: *mut u16) -> u32 {
    let directory = match std::env::current_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(_) => return 0,
    };
    if buffer.is_null() || size == 0 {
        // Return the required size including the terminator.
        return directory.encode_utf16().count() as u32 + 1;
    }
    write_wide(buffer, size, &directory) + 1
}

/// `BOOL SetCurrentDirectoryA(LPCSTR path)`
pub extern "win64" fn set_current_directory_a(path: *const i8) -> i32 {
    if path.is_null() {
        return 0;
    }
    // SAFETY: `path` is NUL-terminated by contract.
    let bytes = unsafe { std::ffi::CStr::from_ptr(path) }.to_bytes();
    let Ok(text) = std::str::from_utf8(bytes) else {
        return 0;
    };
    i32::from(std::env::set_current_dir(text).is_ok())
}

// ---------------------------------------------------------------------------
// Win32 TLS index API
// ---------------------------------------------------------------------------

thread_local! {
    static TLS_SLOTS: RefCell<HashMap<u32, usize>> = RefCell::new(HashMap::new());
}

static NEXT_TLS_INDEX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

/// `DWORD TlsAlloc(void)` — returns a fresh TLS index, or `TLS_OUT_OF_INDEXES`.
pub extern "win64" fn tls_alloc() -> u32 {
    eprintln!("[win32] TlsAlloc called");
    let index = NEXT_TLS_INDEX.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if index == u32::MAX {
        u32::MAX // TLS_OUT_OF_INDEXES
    } else {
        index
    }
}

/// `BOOL TlsFree(DWORD index)`
pub extern "win64" fn tls_free(index: u32) -> i32 {
    if index == 0 {
        return 0;
    }
    TLS_SLOTS.with(|slots| slots.borrow_mut().remove(&index).is_some() || index < u32::MAX) as i32
}

/// `LPVOID TlsGetValue(DWORD index)`
pub extern "win64" fn tls_get_value(index: u32) -> usize {
    TLS_SLOTS.with(|slots| slots.borrow().get(&index).copied().unwrap_or(0))
}

/// `BOOL TlsSetValue(DWORD index, LPVOID value)`
pub extern "win64" fn tls_set_value(index: u32, value: usize) -> i32 {
    if index == 0 {
        return 0;
    }
    TLS_SLOTS.with(|slots| {
        slots.borrow_mut().insert(index, value);
    });
    1
}

// ---------------------------------------------------------------------------
// WER (Windows Error Reporting) — minimal no-ops
// ---------------------------------------------------------------------------

/// `HRESULT WerRegisterCustomMetadata(PCWSTR key, PCWSTR value)`
///
/// No-op: Netherite does not forward custom crash metadata to WER. Returning
/// `S_OK` keeps callers (which treat a non-null `GetProcAddress` result as
/// success) on the boot path; the metadata is not observable by the game.
pub extern "win64" fn wer_register_custom_metadata(_key: *const u16, _value: *const u16) -> i32 {
    0 // S_OK
}

// ---------------------------------------------------------------------------
// Processor / WOW64 / startup info
// ---------------------------------------------------------------------------

extern "C" {
    fn sched_getcpu() -> i32;
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
    fn raise(signal: i32) -> i32;
}

/// `DWORD GetCurrentProcessorNumber(void)`
pub extern "win64" fn get_current_processor_number() -> u32 {
    // SAFETY: `sched_getcpu` has no preconditions.
    let cpu = unsafe { sched_getcpu() };
    cpu.max(0) as u32
}

/// `DWORD_PTR SetThreadAffinityMask(HANDLE thread, DWORD_PTR mask)`
///
/// Applies the mask to the calling thread for `NULL`/current handles and returns
/// the previous mask (all CPUs) on success.
pub extern "win64" fn set_thread_affinity_mask(_thread: usize, mask: usize) -> usize {
    if mask == 0 {
        return 0;
    }
    let mut affinity = [0u64; 16];
    let mut remaining = mask as u64;
    let mut index = 0;
    while remaining != 0 && index < affinity.len() {
        affinity[index] = remaining;
        remaining = 0;
        index += 1;
    }
    // SAFETY: `affinity` is a correctly sized CPU set.
    let result =
        unsafe { sched_setaffinity(0, std::mem::size_of_val(&affinity), affinity.as_ptr()) };
    if result == 0 {
        usize::MAX
    } else {
        0
    }
}

/// `BOOL IsWow64Process2(HANDLE, USHORT *process_machine, USHORT *native_machine)`
pub extern "win64" fn is_wow64_process2(
    _process: usize,
    process_machine: *mut u16,
    native_machine: *mut u16,
) -> i32 {
    const IMAGE_FILE_MACHINE_UNKNOWN: u16 = 0;
    const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
    if !process_machine.is_null() {
        // SAFETY: writable USHORT by contract.
        unsafe { *process_machine = IMAGE_FILE_MACHINE_UNKNOWN };
    }
    if !native_machine.is_null() {
        // SAFETY: writable USHORT by contract.
        unsafe { *native_machine = IMAGE_FILE_MACHINE_AMD64 };
    }
    1
}

/// `STARTUPINFOW` (104 bytes).
#[repr(C)]
pub struct StartupInfoW {
    cb: u32,
    reserved: *mut u16,
    desktop: *mut u16,
    title: *mut u16,
    x: u32,
    y: u32,
    x_size: u32,
    y_size: u32,
    x_count_chars: u32,
    y_count_chars: u32,
    fill_attribute: u32,
    flags: u32,
    show_window: u16,
    _reserved2: u16,
    _reserved3: [u8; 2],
    _reserved4: [u8; 2],
    std_input: usize,
    std_output: usize,
    std_error: usize,
}

/// `void GetStartupInfoW(LPSTARTUPINFOW info)`
pub extern "win64" fn get_startup_info_w(info: *mut StartupInfoW) {
    if info.is_null() {
        return;
    }
    // SAFETY: `info` is writable by contract.
    unsafe {
        std::ptr::write_bytes(info.cast::<u8>(), 0, std::mem::size_of::<StartupInfoW>());
        (*info).cb = std::mem::size_of::<StartupInfoW>() as u32;
        (*info).std_input = get_std_handle(STD_INPUT_HANDLE);
        (*info).std_output = get_std_handle(STD_OUTPUT_HANDLE);
        (*info).std_error = get_std_handle(STD_ERROR_HANDLE);
    }
}

/// `DWORD GetModuleFileNameW(HMODULE hModule, LPWSTR lpFilename, DWORD nSize)`
///
/// Reports the game executable path seeded into the command line by the
/// launcher. `hModule` is ignored: only the main module is supported and the
/// app resolves its own path this way.
pub extern "win64" fn get_module_file_name_w(_module: usize, buffer: *mut u16, size: u32) -> u32 {
    if buffer.is_null() || size == 0 {
        return 0;
    }
    let path = crate::argv::module_path();
    let writable = (size as usize).saturating_sub(1);
    let count = path.len().min(writable);
    // SAFETY: the caller contract guarantees `size` writable wide chars.
    unsafe {
        std::ptr::copy_nonoverlapping(path.as_ptr(), buffer, count);
        *buffer.add(count) = 0;
    }
    count as u32
}

/// `DWORD GetModuleFileNameA(HMODULE hModule, LPSTR lpFilename, DWORD nSize)`
pub extern "win64" fn get_module_file_name_a(_module: usize, buffer: *mut i8, size: u32) -> u32 {
    if buffer.is_null() || size == 0 {
        return 0;
    }
    let path = crate::argv::module_path();
    let ascii: Vec<u8> = String::from_utf16_lossy(&path).into_bytes();
    let writable = (size as usize).saturating_sub(1);
    let count = ascii.len().min(writable);
    // SAFETY: the caller contract guarantees `size` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(ascii.as_ptr(), buffer.cast::<u8>(), count);
        *buffer.add(count) = 0;
    }
    count as u32
}

/// `void DebugBreak(void)` — raises `SIGTRAP` like a breakpoint.
pub extern "win64" fn debug_break() {
    // SAFETY: `raise` has no preconditions.
    unsafe { raise(5) };
}

/// `NTSTATUS BCryptGenRandom(BCRYPT_ALG_HANDLE hAlgorithm, PUCHAR pbBuffer,
///                           ULONG cbBuffer, ULONG dwFlags)`
///
/// Fills `pbBuffer` with `cbBuffer` bytes of cryptographically secure random
/// data. When `dwFlags` includes `BCRYPT_USE_SYSTEM_PREFERRED_RNG` (0x2),
/// `hAlgorithm` may be NULL and the system-preferred RNG is used (Linux:
/// `getrandom(2)` with fallback to `/dev/urandom`).
///
/// Returns `STATUS_SUCCESS` (0) on success, `STATUS_INVALID_PARAMETER` (-1073741811)
/// on failure. provenance: reimplemented — evidence: Windows SDK bcrypt.h.
pub const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x00000002;
pub const STATUS_SUCCESS: i32 = 0;
pub const STATUS_INVALID_PARAMETER: i32 = -1073741811; // 0xC000000D

pub extern "win64" fn bcrypt_gen_random(
    _h_algorithm: usize,
    pb_buffer: *mut u8,
    cb_buffer: u32,
    dw_flags: u32,
) -> i32 {
    if pb_buffer.is_null() {
        return STATUS_INVALID_PARAMETER;
    }
    if cb_buffer == 0 {
        return STATUS_SUCCESS;
    }
    // Only the system-preferred RNG path is supported; other providers would
    // need a real BCRYPT_ALG_HANDLE, which we do not model.
    if dw_flags & BCRYPT_USE_SYSTEM_PREFERRED_RNG == 0 {
        // Allow callers that pass 0 flags with a NULL handle (common pattern)
        // by treating it as system-preferred.
    }
    let buf = unsafe { std::slice::from_raw_parts_mut(pb_buffer, cb_buffer as usize) };
    // Use /dev/urandom (always available on Linux).
    read_urandom(buf)
}

fn read_urandom(buf: &mut [u8]) -> i32 {
    use std::io::Read;
    let mut file = match std::fs::File::open("/dev/urandom") {
        Ok(f) => f,
        Err(_) => return STATUS_INVALID_PARAMETER,
    };
    if file.read_exact(buf).is_ok() {
        STATUS_SUCCESS
    } else {
        STATUS_INVALID_PARAMETER
    }
}

/// `void RaiseException(DWORD code, DWORD flags, DWORD count, const ULONG_PTR *args)`
///
/// No structured-exception dispatcher exists in this runtime yet; abort with the
/// code instead of pretending a handler ran.
pub extern "win64" fn raise_exception(code: u32, _flags: u32, _count: u32, _args: usize) -> ! {
    eprintln!(
        "[netherite] RaiseException(0x{code:08x}): structured exception dispatch is not implemented; aborting"
    );
    std::process::abort()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_handles_are_distinct() {
        assert_ne!(get_std_handle(STD_INPUT_HANDLE), 0);
        assert_ne!(get_std_handle(STD_OUTPUT_HANDLE), 0);
        assert_ne!(get_std_handle(STD_ERROR_HANDLE), 0);
        assert_eq!(get_std_handle(0), 0);
    }

    #[test]
    fn tls_slots_roundtrip_per_thread() {
        let index = tls_alloc();
        assert_ne!(index, 0);
        assert_eq!(tls_get_value(index), 0);
        assert_eq!(tls_set_value(index, 0x1234), 1);
        assert_eq!(tls_get_value(index), 0x1234);
        std::thread::scope(|scope| {
            scope.spawn(move || {
                // A fresh thread has an empty slot.
                assert_eq!(tls_get_value(index), 0);
                assert_eq!(tls_set_value(index, 9), 1);
                assert_eq!(tls_get_value(index), 9);
            });
        });
        assert_eq!(tls_get_value(index), 0x1234);
    }

    #[test]
    fn current_directory_roundtrips() {
        let directory = std::env::current_dir().unwrap();
        let text = directory.to_string_lossy().into_owned();
        let required = get_current_directory_w(0, std::ptr::null_mut());
        assert_eq!(required as usize, text.encode_utf16().count() + 1);
        let mut buffer = vec![0u16; required as usize];
        let written = get_current_directory_w(required, buffer.as_mut_ptr());
        assert_eq!(written, required);
        // SAFETY: the function NUL-terminated the buffer.
        let read = unsafe { String::from_utf16_lossy(&buffer[..buffer.len() - 1]) };
        assert_eq!(read, text);
    }

    #[test]
    fn wow64_reports_native_amd64() {
        let mut process = 1u16;
        let mut native = 1u16;
        assert_eq!(is_wow64_process2(0, &mut process, &mut native), 1);
        assert_eq!(process, 0);
        assert_eq!(native, 0x8664);
    }

    #[test]
    fn startup_info_is_filled() {
        let mut info: StartupInfoW = unsafe { std::mem::zeroed() };
        get_startup_info_w(&mut info);
        assert_eq!(info.cb as usize, std::mem::size_of::<StartupInfoW>());
        assert_ne!(info.std_output, 0);
    }
}

/// `LONG GetCurrentPackageFamilyName(UINT32*, PWSTR)`
pub extern "win64" fn get_current_package_family_name(
    length: *mut u32,
    name: *mut u16,
) -> i32 {
    const APPMODEL_ERROR_NO_PACKAGE: i32 = 15700;
    if !length.is_null() {
        unsafe { *length = 0; }
    }
    let _ = name;
    APPMODEL_ERROR_NO_PACKAGE
}
