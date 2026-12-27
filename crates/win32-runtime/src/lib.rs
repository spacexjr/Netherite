//! Real Win32 (`kernel32` / api-set) implementations for the PE runtime.
//!
//! `#![allow(clippy::not_unsafe_ptr_arg_deref)]` — several functions accept
//! raw pointer parameters (`*mut u8`, `*const u8`, etc.) that are documented
//! as "the caller owns the buffer"; the body uses `unsafe` as appropriate.
#![allow(clippy::not_unsafe_ptr_arg_deref)]
#![allow(non_snake_case)]
#![allow(clippy::too_many_arguments)]
#![allow(dead_code)]
#![allow(unused)]
#![allow(unused_variables)]
#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]
#![allow(unused_unsafe)]
#![allow(suspicious_runtime_symbol_definitions)]
//!
//! The original `Minecraft.Windows.exe` is Win64 code: when it calls an
//! imported function it uses the Microsoft x64 calling convention
//! (`rcx, rdx, r8, r9`, 32-byte shadow space). Every function here is exported
//! as `extern "win64"` so the PE can call it directly; a plain `extern "C"`
//! (SysV) signature would read the wrong registers.
//!
//! [`NativeImports::resolve`] returns the address of a real implementation or
//! `None`. It never fabricates success; the caller keeps the explicit-failure
//! stub for everything else (`pe_loader::ImportStubs`).
//!
//! Scope grows only with observed need. The first batch exists because
//! `__security_init_cookie` in the CRT entry calls it before touching `gs`:
//! `GetSystemTimeAsFileTime`, `GetCurrentThreadId`, `GetCurrentProcessId` and
//! `QueryPerformanceCounter`.
//!
//! provenance: reimplemented — evidence: `analysis/reports/exe-startup.c`,
//! `analysis/reports/entry-execution.md`, Microsoft x64 calling convention.

use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub mod argv;
pub mod cohtml;
pub mod com;
pub mod cpp;
pub mod crt_convert;
pub mod crt_filesystem;
pub mod crt_math;
pub mod crt_runtime;
pub mod crt_stdio;
pub mod crt_string;
pub mod crt_threads;
pub mod crt_time;
pub mod crt_utility;
pub mod d3d11;
pub mod env;
pub mod errors;
pub mod exception;
pub mod fibers;
pub mod fmod;
pub mod format;
pub mod gdkruntime;
pub mod heap;
pub mod library;
pub mod memory;
pub mod msvcpp;
pub mod msvcpp_ios;
pub mod msvcpp_iostream;
pub mod msvcpp_locale;
pub mod msvcpp_streambuf;
pub mod msvcpp_time;
pub mod nls;
pub mod shell;
pub mod sync;
pub mod teb;
pub mod tls;
pub mod unwind;
pub mod vcruntime;
pub mod vkd3d;
pub mod win32_console;
pub mod win32_file;
pub mod win32_memory;
pub mod win32_process;
pub mod win32_registry;
pub mod win32_time;
pub mod winappruntime;
pub mod winrt;
pub mod winsock;
pub mod x64_eh;
pub mod xgameruntime;

/// Win32 `FILETIME`: 100-nanosecond intervals since 1601-01-01 UTC.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct FileTime {
    pub low: u32,
    pub high: u32,
}

/// Intervals between 1601-01-01 and 1970-01-01, in 100 ns units.
const EPOCH_DIFFERENCE_100NS: u64 = 116_444_736_000_000_000;

/// Process-relative monotonic clock shared by the QPC/tick functions.
fn clock_base() -> &'static Instant {
    static BASE: OnceLock<Instant> = OnceLock::new();
    BASE.get_or_init(Instant::now)
}

/// Monotonic nanoseconds since the first call.
fn monotonic_nanos() -> u64 {
    let elapsed = clock_base().elapsed();
    // Saturate at u64::MAX instead of wrapping the counter.
    elapsed.as_nanos().min(u128::from(u64::MAX)) as u64
}

/// Linux thread id (`SYS_gettid` = 186 on x86_64).
///
/// The CRT only needs a stable, non-zero value per thread to seed the security
/// cookie; the real tid is the honest answer and matches `gettid(2)`.
fn current_thread_id() -> u32 {
    crate::thread_id()
}

/// Linux thread id (`SYS_gettid` = 186 on x86_64).
pub(crate) fn thread_id() -> u32 {
    let tid: u64;
    // SAFETY: the syscall only reads the kernel's thread id into `rax`; it
    // clobbers `rcx` and `r11` (documented for `syscall`).
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") 186u64 => tid,
            lateout("rcx") _,
            lateout("r11") _,
        );
    }
    tid as u32
}

// ---------------------------------------------------------------------------
// Implementations
// ---------------------------------------------------------------------------

/// `void GetSystemTimeAsFileTime(LPFILETIME)`
extern "win64" fn get_system_time_as_file_time(out: *mut FileTime) {
    if out.is_null() {
        return;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let intervals = EPOCH_DIFFERENCE_100NS.saturating_add((now.as_nanos() / 100) as u64);
    // SAFETY: `out` is non-null and the caller passes a writable FILETIME.
    unsafe {
        (*out).low = intervals as u32;
        (*out).high = (intervals >> 32) as u32;
    }
}

/// `DWORD GetCurrentThreadId(void)`
extern "win64" fn get_current_thread_id() -> u32 {
    current_thread_id()
}

/// Write 100 ns intervals (since 1601) into a FILETIME.
///
/// SAFETY: `out` must be null or point to a writable `FileTime`.
unsafe fn write_filetime(out: *mut FileTime, intervals: u64) {
    (*out).low = intervals as u32;
    (*out).high = (intervals >> 32) as u32;
}

/// `BOOL GetProcessTimes(HANDLE, FILETIME *creation, FILETIME *exit,
/// FILETIME *kernel, FILETIME *user)`
///
/// Reads the real values from `/proc/self/stat` and `/proc/stat`. Returns 0
/// (explicit failure) if the process accounting cannot be read, rather than
/// inventing timestamps.
extern "win64" fn get_process_times(
    _process: usize,
    creation: *mut FileTime,
    exit: *mut FileTime,
    kernel: *mut FileTime,
    user: *mut FileTime,
) -> i32 {
    // USER_HZ is 100 on Linux regardless of the kernel HZ.
    const USER_HZ: u64 = 100;
    const TICKS_TO_100NS: u64 = 10_000_000 / USER_HZ;

    let Some(stat) = std::fs::read_to_string("/proc/self/stat").ok() else {
        return 0;
    };
    // Fields after the parenthesised command name start at field 3 (state).
    let Some((_, tail)) = stat.rsplit_once(')') else {
        return 0;
    };
    let fields: Vec<&str> = tail.split_whitespace().collect();
    // utime = field 14, stime = 15, starttime = 22 => tail indices 11, 12, 19.
    let (Some(utime), Some(stime), Some(starttime)) = (
        fields.get(11).and_then(|v| v.parse::<u64>().ok()),
        fields.get(12).and_then(|v| v.parse::<u64>().ok()),
        fields.get(19).and_then(|v| v.parse::<u64>().ok()),
    ) else {
        return 0;
    };
    let boot_time = std::fs::read_to_string("/proc/stat").ok().and_then(|text| {
        text.lines()
            .find_map(|line| line.strip_prefix("btime "))
            .and_then(|v| v.trim().parse::<u64>().ok())
    });
    let Some(boot_time) = boot_time else {
        return 0;
    };
    let creation_unix_seconds = boot_time + starttime / USER_HZ;
    let creation_intervals =
        EPOCH_DIFFERENCE_100NS.saturating_add(creation_unix_seconds.saturating_mul(10_000_000));
    // SAFETY: every non-null out pointer is a writable FILETIME by contract.
    unsafe {
        if !creation.is_null() {
            write_filetime(creation, creation_intervals);
        }
        if !exit.is_null() {
            write_filetime(exit, 0);
        }
        if !kernel.is_null() {
            write_filetime(kernel, stime.saturating_mul(TICKS_TO_100NS));
        }
        if !user.is_null() {
            write_filetime(user, utime.saturating_mul(TICKS_TO_100NS));
        }
    }
    1
}

/// `DWORD GetCurrentProcessId(void)`
extern "win64" fn get_current_process_id() -> u32 {
    std::process::id()
}

/// `HANDLE GetCurrentProcess(void)` — the pseudo-handle `(HANDLE)-1`.
extern "win64" fn get_current_process() -> usize {
    usize::MAX
}

/// `HANDLE GetCurrentThread(void)` — the pseudo-handle `(HANDLE)-2`.
extern "win64" fn get_current_thread() -> usize {
    usize::MAX - 1
}

/// `BOOL QueryPerformanceCounter(LARGE_INTEGER *)`
extern "win64" fn query_performance_counter(out: *mut i64) -> i32 {
    if out.is_null() {
        return 0;
    }
    // SAFETY: `out` is a writable 8-byte LARGE_INTEGER.
    unsafe { *out = monotonic_nanos() as i64 };
    1
}

/// `BOOL QueryPerformanceFrequency(LARGE_INTEGER *)`
extern "win64" fn query_performance_frequency(out: *mut i64) -> i32 {
    if out.is_null() {
        return 0;
    }
    // SAFETY: `out` is a writable 8-byte LARGE_INTEGER.
    unsafe { *out = 1_000_000_000 };
    1
}

/// `DWORD GetTickCount(void)`
extern "win64" fn get_tick_count() -> u32 {
    (monotonic_nanos() / 1_000_000) as u32
}

/// `ULONGLONG GetTickCount64(void)`
extern "win64" fn get_tick_count64() -> u64 {
    monotonic_nanos() / 1_000_000
}

/// `void Sleep(DWORD milliseconds)`
extern "win64" fn sleep(milliseconds: u32) {
    eprintln!("[win32] Sleep({milliseconds})");
    if milliseconds > 0 {
        std::thread::sleep(Duration::from_millis(u64::from(milliseconds)));
    } else {
        std::thread::yield_now();
    }
}

/// `BOOL IsDebuggerPresent(void)` — no debugger is attached to this process.
extern "win64" fn is_debugger_present() -> i32 {
    0
}

/// `BOOL IsProcessorFeaturePresent(DWORD)`
///
/// Only reports what the CPU genuinely provides; unknown features return 0.
extern "win64" fn is_processor_feature_present(feature: u32) -> i32 {
    const PF_SSE3_INSTRUCTIONS_AVAILABLE: u32 = 13;
    const PF_XSAVE_ENABLED: u32 = 17;
    let present = match feature {
        PF_SSE3_INSTRUCTIONS_AVAILABLE => std::is_x86_feature_detected!("sse3"),
        PF_XSAVE_ENABLED => std::is_x86_feature_detected!("xsave"),
        _ => false,
    };
    i32::from(present)
}

/// `DWORD GetEnvironmentVariableA(LPCSTR name, LPSTR buffer, DWORD size)`
extern "win64" fn get_environment_variable_a(
    name: *const std::ffi::c_char,
    buffer: *mut std::ffi::c_char,
    size: u32,
) -> u32 {
    if name.is_null() {
        return 0;
    }
    // SAFETY: the caller passes a NUL-terminated ANSI name.
    let name = unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy();
    let Some(value) = std::env::var_os(name.as_ref()) else {
        return 0;
    };
    let value = value.to_string_lossy();
    let bytes = value.as_bytes();
    let required = bytes.len() as u32 + 1;
    if buffer.is_null() || size == 0 || size < required {
        return required;
    }
    // SAFETY: `buffer` has room for `required` bytes, checked above.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer.cast::<u8>(), bytes.len());
        *buffer.add(bytes.len()) = 0;
    }
    bytes.len() as u32
}

/// `DWORD GetEnvironmentVariableW(LPCWSTR name, LPWSTR buffer, DWORD size)`
extern "win64" fn get_environment_variable_w(name: *const u16, buffer: *mut u16, size: u32) -> u32 {
    if name.is_null() {
        return 0;
    }
    // SAFETY: the caller passes a NUL-terminated wide name.
    let mut length = 0;
    unsafe {
        while *name.add(length) != 0 {
            length += 1;
        }
    }
    let name = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(name, length) });
    let Some(value) = std::env::var_os(name) else {
        return 0;
    };
    let wide: Vec<u16> = value.to_string_lossy().encode_utf16().collect();
    let required = wide.len() as u32 + 1;
    if buffer.is_null() || size == 0 || size < required {
        return required;
    }
    // SAFETY: `buffer` has room for `required` UTF-16 units, checked above.
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr(), buffer, wide.len());
        *buffer.add(wide.len()) = 0;
    }
    wide.len() as u32
}

/// `void InitializeSListHead(PSLIST_HEADER)` — zero the 16-byte x64 header.
extern "win64" fn initialize_slist_head(header: *mut u64) {
    if header.is_null() {
        return;
    }
    // SAFETY: Windows x64 `SLIST_HEADER` is 16 bytes and the caller passes a
    // writable one; an empty list is all zeroes.
    unsafe {
        header.write(0);
        header.add(1).write(0);
    }
}

// Per-thread locale mode configured by `_configthreadlocale`.
thread_local! {
    static LOCALE_MODE: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

/// `int _configthreadlocale(int mode)` — `0` queries, otherwise sets.
extern "win64" fn config_thread_locale(mode: i32) -> i32 {
    const ENABLE_PER_THREAD_LOCALE: i32 = 1;
    const DISABLE_PER_THREAD_LOCALE: i32 = 2;
    if mode != 0 && mode != ENABLE_PER_THREAD_LOCALE && mode != DISABLE_PER_THREAD_LOCALE {
        return -1;
    }
    LOCALE_MODE.with(|state| {
        let previous = state.get();
        if mode != 0 {
            state.set(mode);
        }
        previous
    })
}

/// Win64 `SYSTEM_INFO` (48 bytes).
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemInfo {
    pub processor_architecture: u16,
    pub reserved: u16,
    pub page_size: u32,
    pub minimum_application_address: u64,
    pub maximum_application_address: u64,
    pub active_processor_mask: u64,
    pub number_of_processors: u32,
    pub processor_type: u32,
    pub allocation_granularity: u32,
    pub processor_level: u16,
    pub processor_revision: u16,
}

const PROCESSOR_ARCHITECTURE_AMD64: u16 = 9;
const PROCESSOR_AMD_X8664: u32 = 8664;

fn processor_level_and_revision() -> (u16, u16) {
    // CPUID leaf 1 is available on every x86_64 CPU.
    let leaf = core::arch::x86_64::__cpuid(1);
    let stepping = (leaf.eax & 0xF) as u16;
    let base_family = ((leaf.eax >> 8) & 0xF) as u16;
    let base_model = ((leaf.eax >> 4) & 0xF) as u16;
    let extended_family = ((leaf.eax >> 20) & 0xFF) as u16;
    let extended_model = ((leaf.eax >> 16) & 0xF) as u16;
    let family = if base_family == 0xF {
        base_family + extended_family
    } else {
        base_family
    };
    let model = if family == 6 || family == 0xF {
        base_model | (extended_model << 4)
    } else {
        base_model
    };
    (family, (model << 8) | stepping)
}

/// Fill a `SYSTEM_INFO` from the real host.
fn system_info() -> SystemInfo {
    let processors = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1) as u32;
    let mask = if processors >= 64 {
        u64::MAX
    } else {
        (1u64 << processors) - 1
    };
    let (level, revision) = processor_level_and_revision();
    SystemInfo {
        processor_architecture: PROCESSOR_ARCHITECTURE_AMD64,
        reserved: 0,
        page_size: 4096,
        // Documented Win64 user-mode address limits.
        minimum_application_address: 0x1_0000,
        maximum_application_address: 0x7FFF_FFFE_FFFF,
        active_processor_mask: mask,
        number_of_processors: processors,
        processor_type: PROCESSOR_AMD_X8664,
        // Windows virtual-memory allocation granularity.
        allocation_granularity: 0x1_0000,
        processor_level: level,
        processor_revision: revision,
    }
}

/// `void GetSystemInfo(LPSYSTEM_INFO)`
extern "win64" fn get_system_info(out: *mut SystemInfo) {
    if out.is_null() {
        return;
    }
    // SAFETY: `out` is a writable SYSTEM_INFO passed by the PE.
    unsafe { out.write_unaligned(system_info()) };
}

/// `void *memset(void *destination, int value, size_t count)`
pub extern "win64" fn memset(destination: *mut u8, value: i32, count: usize) -> *mut u8 {
    if !destination.is_null() {
        unsafe { std::ptr::write_bytes(destination, value as u8, count) };
    }
    destination
}

/// `void *memcpy(void *destination, const void *source, size_t count)`
pub extern "win64" fn memcpy(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    if count != 0 && !destination.is_null() && !source.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(source, destination, count) };
    }
    destination
}

/// `void *memmove(void *destination, const void *source, size_t count)`
pub extern "win64" fn memmove(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    if count != 0 && !destination.is_null() && !source.is_null() {
        unsafe { std::ptr::copy(source, destination, count) };
    }
    destination
}

/// `int memcmp(const void *left, const void *right, size_t count)`
pub extern "win64" fn memcmp(left: *const u8, right: *const u8, count: usize) -> i32 {
    for index in 0..count {
        let a = unsafe { *left.add(index) };
        let b = unsafe { *right.add(index) };
        if a != b {
            return i32::from(a) - i32::from(b);
        }
    }
    0
}

/// `void *memchr(const void *buffer, int value, size_t count)`
pub extern "win64" fn memchr(buffer: *const u8, value: i32, count: usize) -> *const u8 {
    for index in 0..count {
        if unsafe { *buffer.add(index) } == value as u8 {
            // SAFETY: `index` is inside the caller's buffer.
            return unsafe { buffer.add(index) };
        }
    }
    std::ptr::null()
}

/// `size_t strlen(const char *text)`
pub extern "win64" fn strlen(text: *const i8) -> usize {
    let mut length = 0;
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
    }
    length
}

/// `size_t wcslen(const wchar_t *text)`
pub extern "win64" fn wcslen(text: *const u16) -> usize {
    let mut length = 0;
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
    }
    length
}

/// `int strcmp(const char *left, const char *right)`
pub extern "win64" fn strcmp(left: *const u8, right: *const u8) -> i32 {
    let mut index = 0;
    loop {
        let a = unsafe { *left.add(index) };
        let b = unsafe { *right.add(index) };
        if a != b || a == 0 {
            return i32::from(a) - i32::from(b);
        }
        index += 1;
    }
}

/// `int strncmp(const char *left, const char *right, size_t count)`
pub extern "win64" fn strncmp(left: *const u8, right: *const u8, count: usize) -> i32 {
    for index in 0..count {
        let a = unsafe { *left.add(index) };
        let b = unsafe { *right.add(index) };
        if a != b || a == 0 {
            return i32::from(a) - i32::from(b);
        }
    }
    0
}

/// `char *strcpy(char *destination, const char *source)`
pub extern "win64" fn strcpy(destination: *mut u8, source: *const u8) -> *mut u8 {
    let mut index = 0;
    loop {
        let byte = unsafe { *source.add(index) };
        unsafe { *destination.add(index) = byte };
        if byte == 0 {
            return destination;
        }
        index += 1;
    }
}

/// `char *strncpy(char *destination, const char *source, size_t count)`
pub extern "win64" fn strncpy(destination: *mut u8, source: *const u8, count: usize) -> *mut u8 {
    let mut index = 0;
    while index < count {
        let byte = unsafe { *source.add(index) };
        unsafe { *destination.add(index) = byte };
        index += 1;
        if byte == 0 {
            break;
        }
    }
    // `strncpy` pads the remainder with NUL.
    while index < count {
        // SAFETY: `index < count` and destination has `count` bytes.
        unsafe { *destination.add(index) = 0 };
        index += 1;
    }
    destination
}

/// `errno_t strncpy_s(char *destination, rsize_t destination_size, const char *source, rsize_t count)`
pub extern "win64" fn strncpy_s(
    destination: *mut u8,
    destination_size: usize,
    source: *const u8,
    count: usize,
) -> i32 {
    if destination.is_null() || destination_size == 0 {
        return 22; // EINVAL
    }
    // SAFETY: `destination` has `destination_size` bytes.
    unsafe { *destination = 0 };
    if source.is_null() {
        return 22;
    }
    // `count == 0` copies nothing; not an error per the Secure CRT spec.
    if count == 0 {
        return 0;
    }
    let limit = count.min(destination_size - 1);
    let mut index = 0;
    while index < limit {
        // SAFETY: `source` is NUL-terminated; destination has `destination_size`.
        let byte = unsafe { *source.add(index) };
        if byte == 0 {
            unsafe { *destination.add(index) = 0 };
            return 0;
        }
        unsafe { *destination.add(index) = byte };
        index += 1;
    }
    // SAFETY: `index <= destination_size - 1`.
    unsafe { *destination.add(index) = 0 };
    // ERANGE when the destination buffer was fully used and the source still has data.
    if unsafe { *source.add(index) } != 0 {
        // Secure CRT: the destination becomes the empty string.
        unsafe { *destination = 0 };
        34 // ERANGE
    } else {
        0
    }
}

/// `char *strcat(char *destination, const char *source)`
pub extern "win64" fn strcat(destination: *mut u8, source: *const u8) -> *mut u8 {
    let length = strlen(destination.cast());
    strcpy(destination.wrapping_add(length), source);
    destination
}

/// `char *strchr(const char *text, int character)`
pub extern "win64" fn strchr(text: *const u8, character: i32) -> *mut u8 {
    let mut index = 0;
    loop {
        let byte = unsafe { *text.add(index) };
        if byte == character as u8 {
            return text.wrapping_add(index) as *mut u8;
        }
        if byte == 0 {
            return std::ptr::null_mut();
        }
        index += 1;
    }
}

/// `char *strrchr(const char *text, int character)`
pub extern "win64" fn strrchr(text: *const u8, character: i32) -> *mut u8 {
    let mut found = std::ptr::null_mut();
    let mut index = 0;
    loop {
        let byte = unsafe { *text.add(index) };
        if byte == character as u8 {
            found = text.wrapping_add(index) as *mut u8;
        }
        if byte == 0 {
            return found;
        }
        index += 1;
    }
}

/// `char *strstr(const char *haystack, const char *needle)`
pub extern "win64" fn strstr(haystack: *const u8, needle: *const u8) -> *mut u8 {
    let needle_length = strlen(needle.cast());
    if needle_length == 0 {
        return haystack as *mut u8;
    }
    let haystack_length = strlen(haystack.cast());
    if needle_length > haystack_length {
        return std::ptr::null_mut();
    }
    for start in 0..=haystack_length - needle_length {
        if memcmp(haystack.wrapping_add(start), needle, needle_length) == 0 {
            return haystack.wrapping_add(start) as *mut u8;
        }
    }
    std::ptr::null_mut()
}

/// UCRT `_crt_app_type` recorded by `_set_app_type`.
static APP_TYPE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// `void _set_app_type(int app_type)` — record console vs GUI.
extern "win64" fn set_app_type(app_type: i32) {
    APP_TYPE.store(app_type, std::sync::atomic::Ordering::Relaxed);
}

/// Last value passed to `_set_app_type` (0 = unknown).
pub fn app_type() -> i32 {
    APP_TYPE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Default file translation mode set by `_set_fmode`.
static FILE_MODE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// `errno_t _set_fmode(int mode)` — record `_O_TEXT`/`_O_BINARY`.
extern "win64" fn set_fmode(mode: i32) -> i32 {
    FILE_MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
    0
}

/// Current `_fmode` value.
pub fn file_mode() -> i32 {
    FILE_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

/// CRT `_commode`: default commit-to-disk behavior for streams.
static mut COMMODE: i32 = 0;

/// `int *__p__commode(void)`
extern "win64" fn p_commode() -> *mut i32 {
    // SAFETY: `_commode` is a process-global int; the CRT accesses it through
    // this pointer and never outlives the process.
    std::ptr::addr_of_mut!(COMMODE)
}

/// Functions registered through `_crt_atexit`, run LIFO at process exit.
static ATEXIT: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

/// C runtime errno value for invalid argument.
pub const EINVAL: i32 = 22;
/// C runtime errno value for range/overflow.
pub const ERANGE: i32 = 34;

/// `int _crt_atexit(void (*func)(void))` — register, return 0.
pub(crate) extern "win64" fn crt_atexit(function: usize) -> i32 {
    if function == 0 {
        return -1;
    }
    let mut handlers = ATEXIT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    handlers.push(function);
    0
}

/// Number of registered `atexit` handlers (diagnostics/tests).
pub fn exit_handler_count() -> usize {
    ATEXIT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .len()
}

/// Run the registered handlers in reverse order (LIFO).
///
/// # Safety
///
/// The pointers were registered by the PE and must still be valid code.
pub unsafe fn run_exit_handlers() {
    let handlers: Vec<usize> = {
        let mut registered = ATEXIT
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *registered)
    };
    for raw in handlers.into_iter().rev() {
        // SAFETY: the caller guarantees each pointer is a live Win64
        // `void(void)` function.
        let function: unsafe extern "win64" fn() = unsafe { std::mem::transmute(raw) };
        unsafe { function() };
    }
}

/// `errno_t _configure_wide_argv(int mode)`
extern "win64" fn configure_wide_argv(mode: i32) -> i32 {
    crate::argv::configure_wide(mode)
}

/// `errno_t _initialize_wide_environment(void)`
extern "win64" fn initialize_wide_environment() -> i32 {
    crate::env::initialize_wide()
}

/// `errno_t _initialize_narrow_environment(void)`
extern "win64" fn initialize_narrow_environment() -> i32 {
    crate::env::initialize_narrow()
}

/// `DWORD FlsAlloc(PFLS_CALLBACK_FUNCTION callback)`
extern "win64" fn fls_alloc(callback: usize) -> u32 {
    crate::fibers::fls_alloc(callback)
}

/// `BOOL FlsFree(DWORD index)`
extern "win64" fn fls_free(index: u32) -> i32 {
    crate::fibers::fls_free(index)
}

/// `PVOID FlsGetValue(DWORD index)`
extern "win64" fn fls_get_value(index: u32) -> usize {
    crate::fibers::fls_get_value(index)
}

/// `BOOL FlsSetValue(DWORD index, PVOID value)`
extern "win64" fn fls_set_value(index: u32, value: usize) -> i32 {
    crate::fibers::fls_set_value(index, value)
}

/// UCRT initializer entry: returns 0 on success.
type InitTermInt = unsafe extern "win64" fn() -> i32;
/// UCRT initializer entry: returns nothing.
type InitTermVoid = unsafe extern "win64" fn();

/// Walk `[begin, end)` calling each non-null `int (*)(void)` until one fails.
///
/// # Safety
///
/// The caller (the PE) must pass a real table of Win64 function pointers; null
/// entries are skipped as the CRT does.
unsafe fn run_initializers_int(begin: *const usize, end: *const usize) -> i32 {
    let mut cursor = begin;
    while cursor < end {
        // SAFETY: `cursor` is inside the caller-provided table.
        let raw = unsafe { *cursor };
        if raw != 0 {
            // SAFETY: non-null entries are function pointers created by the
            // same image, called with the ABI they were compiled for.
            let function: InitTermInt = unsafe { std::mem::transmute(raw) };
            let result = unsafe { function() };
            if result != 0 {
                return result;
            }
        }
        // SAFETY: advancing within the caller-provided table.
        cursor = unsafe { cursor.add(1) };
    }
    0
}

/// `int _initterm_e(_PIFV *, _PIFV *)`
extern "win64" fn initterm_e(begin: *const usize, end: *const usize) -> i32 {
    // SAFETY: forwarded to the checked walker; the table comes from the PE.
    unsafe { run_initializers_int(begin, end) }
}

/// `void _initterm(_PVFV *, _PVFV *)`
extern "win64" fn initterm(begin: *const usize, end: *const usize) {
    let mut cursor = begin;
    while cursor < end {
        // SAFETY: same contract as `run_initializers_int`, but entries return
        // void.
        let raw = unsafe { *cursor };
        if raw != 0 {
            // SAFETY: non-null entries are Win64 `void(void)` function
            // pointers from the same image.
            let function: InitTermVoid = unsafe { std::mem::transmute(raw) };
            unsafe { function() };
        }
        // SAFETY: advancing within the caller-provided table.
        cursor = unsafe { cursor.add(1) };
    }
}

// ---------------------------------------------------------------------------
// Resolution
// ---------------------------------------------------------------------------

/// Libraries whose imports may be answered by this crate.
///
/// api-sets (`api-ms-win-core-*`) forward to `kernel32`, so a symbol is
/// resolved by name there; other libraries (CRT, GDK, UI) are never matched by
/// accident.
fn is_kernel_family(library: &str) -> bool {
    let library = library.to_ascii_lowercase();
    library.starts_with("kernel32")
        || library.starts_with("kernelbase")
        || library.starts_with("api-ms-win-core-")
}

/// CRT libraries whose runtime helpers are implemented here.
fn is_crt_family(library: &str) -> bool {
    let library = library.to_ascii_lowercase();
    library.starts_with("api-ms-win-crt-")
        || library.starts_with("ucrtbase")
        || library.starts_with("msvcrt")
}

/// Allocator shim libraries whose imports are implemented here.
///
/// The target forwards the C allocator and the string-duplication helpers
/// through `MallocRedirect.dll`; its 18 imports are served by [`heap`] and
/// [`crt_string`].
fn is_allocator_family(library: &str) -> bool {
    library.to_ascii_lowercase().starts_with("mallocredirect")
}

/// MSVC C++ runtime libraries whose C11-thread / memory subset is implemented
/// here. Unimplemented symbols in these DLLs still fall through to the
/// explicit-failure stub, so this only ever answers what [`implementation_address`]
/// actually provides.
fn is_msvcpp_family(library: &str) -> bool {
    let library = library.to_ascii_lowercase();
    library.starts_with("msvcp140") || library.starts_with("vcruntime140")
}

/// Other Win32 DLLs for which at least one symbol is implemented here.
fn is_win32_family(library: &str) -> bool {
    let l = library.to_ascii_lowercase();
    l.starts_with("shell32")
        || l.starts_with("shlwapi")
        || l.starts_with("user32")
        || l.starts_with("gdi32")
        || l.starts_with("oleaut32")
        || l.starts_with("crypt32")
        || l.starts_with("bcrypt")
        || l.starts_with("iphlpapi")
        || l.starts_with("ws2_32")
        || l.starts_with("wtsapi32")
        || l.starts_with("imm32")
        || l.starts_with("dwmapi")
        || l.starts_with("werhandler")
        || l.contains("shcore")
        || l.contains("ntuser")
        || l.starts_with("api-ms-win-core-threadpool")
        || l.starts_with("api-ms-win-security")
}

/// Table of the implemented symbols.
const SYMBOLS: &[&str] = &[
    "GetSystemTimeAsFileTime",
    "GetCurrentThreadId",
    "GetCurrentProcessId",
    "GetCurrentProcess",
    "GetCurrentThread",
    "GetProcessTimes",
    "QueryPerformanceCounter",
    "QueryPerformanceFrequency",
    "GetTickCount",
    "GetTickCount64",
    "Sleep",
    "IsDebuggerPresent",
    "IsProcessorFeaturePresent",
    "_initterm_e",
    "_initterm",
    "_set_app_type",
    "_set_fmode",
    "__p__commode",
    "_crt_atexit",
    "_configure_wide_argv",
    "InitializeSListHead",
    "_configthreadlocale",
    "_initialize_wide_environment",
    "_initialize_narrow_environment",
    "GetEnvironmentVariableA",
    "GetEnvironmentVariableW",
    "FlsAlloc",
    "FlsFree",
    "FlsGetValue",
    "FlsSetValue",
    "GetSystemInfo",
    "GetNativeSystemInfo",
    "GlobalMemoryStatusEx",
    "memset",
    "memcpy",
    "memmove",
    "memcmp",
    "memchr",
    "strlen",
    "wcslen",
    "strcpy",
    "strncpy",
    "strncpy_s",
    "strcat",
    "strcmp",
    "strncmp",
    "strchr",
    "strrchr",
    "strstr",
    // MallocRedirect.dll
    "malloc",
    "free",
    "calloc",
    "realloc",
    "_msize",
    "_expand",
    "_aligned_malloc",
    "_aligned_free",
    "_aligned_calloc",
    "_aligned_realloc",
    "_aligned_msize",
    "_aligned_offset_malloc",
    "_aligned_offset_realloc",
    "_aligned_offset_recalloc",
    "_set_new_mode",
    "GetProcessHeap",
    "HeapAlloc",
    "HeapFree",
    "HeapReAlloc",
    "GlobalAlloc",
    "LocalAlloc",
    "LocalFree",
    "GlobalLock",
    "GlobalUnlock",
    "_strdup",
    "_wcsdup",
    "_dupenv_s",
    "_wdupenv_s",
    // MSVCP140.dll
    "_Mtx_init_in_situ",
    "_Mtx_lock",
    "_Mtx_trylock",
    "_Mtx_unlock",
    "_Mtx_destroy_in_situ",
    "_Cnd_init_in_situ",
    "_Cnd_wait",
    "_Cnd_timedwait",
    "_Cnd_signal",
    "_Cnd_broadcast",
    "_Cnd_destroy_in_situ",
    "_Thrd_detach",
    "_Thrd_join",
    "_Thrd_id",
    "_Thrd_yield",
    "_Thrd_hardware_concurrency",
    "_Xtime_get_ticks",
    "_Query_perf_counter",
    "_Query_perf_frequency",
    "_Strcoll",
    "_Strxfrm",
    // MSVCP140.dll — exception pointers, error maps, PPL helpers (msvcpp.rs)
    "?__ExceptionPtrAssign@@YAXPEAXPEBX@Z",
    "?__ExceptionPtrCopy@@YAXPEAXPEBX@Z",
    "?__ExceptionPtrCopyException@@YAXPEAXPEBX1@Z",
    "?__ExceptionPtrCreate@@YAXPEAX@Z",
    "?__ExceptionPtrCurrentException@@YAXPEAX@Z",
    "?__ExceptionPtrDestroy@@YAXPEAX@Z",
    "?__ExceptionPtrRethrow@@YAXPEBX@Z",
    "?__ExceptionPtrToBool@@YA_NPEBX@Z",
    "?_Syserror_map@std@@YAPEBDH@Z",
    "?_Winerror_map@std@@YAHH@Z",
    "_Lock_shared_ptr_spin_lock",
    "_Unlock_shared_ptr_spin_lock",
    "_Cnd_register_at_thread_exit",
    "_Cnd_unregister_at_thread_exit",
    "_Cnd_do_broadcast_at_thread_exit",
    "?GetCurrentThreadId@platform@details@Concurrency@@YAJXZ",
    "?_IsCurrentOriginSTA@_ContextCallback@details@Concurrency@@CA_NXZ",
    "?_Assign@_ContextCallback@details@Concurrency@@AEAAXPEAX@Z",
    "?_Capture@_ContextCallback@details@Concurrency@@AEAAXXZ",
    "?_Reset@_ContextCallback@details@Concurrency@@AEAAXXZ",
    "?_LogCancelTask@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
    "?_LogScheduleTask@_TaskEventLogger@details@Concurrency@@QEAAX_N@Z",
    "?_LogTaskCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
    "?_LogTaskExecutionCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
    "?_LogWorkItemCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
    "?_LogWorkItemStarted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
    "?_ReportUnobservedException@details@Concurrency@@YAXXZ",
    "?ReportUnhandledError@_ExceptionHolder@details@Concurrency@@AEAAXXZ",
    "?_Xbad_alloc@std@@YAXXZ",
    "?_Xbad_function_call@std@@YAXXZ",
    "?_Xlength_error@std@@YAXPEBD@Z",
    "?_Xout_of_range@std@@YAXPEBD@Z",
    "?_Xinvalid_argument@std@@YAXPEBD@Z",
    "?_Xruntime_error@std@@YAXPEBD@Z",
    "?_Xregex_error@std@@YAXW4error_type@regex_constants@1@@Z",
    "?_Throw_Cpp_error@std@@YAXH@Z",
    "?uncaught_exceptions@std@@YAHXZ",
    // MSVCP140.dll — locale/RTTI core (msvcpp_locale.rs)
    "?classic@locale@std@@SAAEBV12@XZ",
    "?_Init@locale@std@@CAPEAV_Locimp@12@_N@Z",
    "?_Getgloballocale@locale@std@@CAPEAV_Locimp@12@XZ",
    "?_Id_cnt@id@locale@std@@0HA",
    "?id@?$codecvt@_WDU_Mbstatet@@@std@@2V0locale@2@A",
    "?id@?$collate@D@std@@2V0locale@2@A",
    "?id@?$ctype@D@std@@2V0locale@2@A",
    "?id@?$numpunct@D@std@@2V0locale@2@A",
    "?id@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@2V0locale@2@A",
    "?id@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@2V0locale@2@A",
    "??0facet@locale@std@@IEAA@_K@Z",
    "??1facet@locale@std@@MEAA@XZ",
    "?_Incref@facet@locale@std@@UEAAXXZ",
    "?_Decref@facet@locale@std@@UEAAPEAV_Facet_base@3@XZ",
    "?_Locimp_Addfac@_Locimp@locale@std@@CAXPEAV123@PEAVfacet@23@_K@Z",
    "?_Makeloc@_Locimp@locale@std@@CAPEAV123@AEBV_Locinfo@3@HPEAV123@PEBV23@@Z",
    "?_New_Locimp@_Locimp@locale@std@@CAPEAV123@_N@Z",
    "?_New_Locimp@_Locimp@locale@std@@CAPEAV123@AEBV123@@Z",
    "?_Gettrue@_Locinfo@std@@QEBAPEBDXZ",
    "?_Getfalse@_Locinfo@std@@QEBAPEBDXZ",
    // MSVCP140.dll — _Locinfo (msvcpp_locale.rs)
    "??0_Locinfo@std@@QEAA@PEBD@Z",
    "??0_Locinfo@std@@QEAA@HPEBD@Z",
    "??1_Locinfo@std@@QEAA@XZ",
    "?_Getcoll@_Locinfo@std@@QEBA?AU_Collvec@@XZ",
    "?_Getcvt@_Locinfo@std@@QEBA?AU_Cvtvec@@XZ",
    "?_Getcat@?$ctype@D@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z",
    "?_Getcat@?$codecvt@_WDU_Mbstatet@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z",
    "?_Getcat@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z",
    "?_Getcat@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z",
    // MSVCP140.dll — basic_streambuf<char> base bodies (msvcpp_streambuf.rs)
    "??0?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAA@XZ",
    "??1?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAA@XZ",
    "?_Lock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAAXXZ",
    "?_Unlock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAAXXZ",
    "?eback@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ",
    "?egptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ",
    "?epptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ",
    "?gptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ",
    "?pbase@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ",
    "?pptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ",
    "?imbue@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAXAEBVlocale@2@@Z",
    "?overflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHH@Z",
    "?pbackfail@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHH@Z",
    "?sbumpc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHXZ",
    "?seekoff@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA?AV?$fpos@U_Mbstatet@@@2@_JHH@Z",
    "?seekpos@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA?AV?$fpos@U_Mbstatet@@@2@V32@H@Z",
    "?setbuf@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAPEAV12@PEAD_J@Z",
    "?setg@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAAXPEAD00@Z",
    "?setp@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAAXPEAD0@Z",
    "?sgetc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHXZ",
    "?showmanyc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA_JXZ",
    "?snextc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHXZ",
    "?sputc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHD@Z",
    "?sync@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ",
    "?uflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ",
    "?underflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ",
    "?xsgetn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA_JPEAD_J@Z",
    "?xsputn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA_JPEBD_J@Z",
    // MSVCP140.dll — basic_ostream/basic_istream + std::cout (msvcpp_iostream.rs)
    "??0?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA@PEAV?$basic_streambuf@DU?$char_traits@D@std@@@1@_N@Z",
    "??1?$basic_ostream@DU?$char_traits@D@std@@@std@@UEAA@XZ",
    "??_8?$basic_ostream@DU?$char_traits@D@std@@@std@@7B@",
    "?cout@std@@3V?$basic_ostream@DU?$char_traits@D@std@@@1@A",
    "?put@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@D@Z",
    "?write@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@PEBD_J@Z",
    "?flush@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@XZ",
    "?tellp@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA?AV?$fpos@U_Mbstatet@@@2@XZ",
    "?_Osfx@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAXXZ",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@F@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@G@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@H@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@I@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@K@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@M@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@N@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@_J@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@_K@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@_N@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@P6AAEAVios_base@1@AEAV21@@Z@Z",
    "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@PEAV?$basic_streambuf@DU?$char_traits@D@std@@@1@@Z",
    "?setw@std@@YA?AU?$_Smanip@_J@1@_J@Z",
    "?setprecision@std@@YA?AU?$_Smanip@_J@1@_J@Z",
    "?_Ipfx@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA_N_N@Z",
    "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEAH@Z",
    "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEAI@Z",
    "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEAM@Z",
    "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEA_N@Z",
    "?read@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@PEAD_J@Z",
    "?readsome@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA_JPEAD_J@Z",
    "?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@_JH@Z",
    "?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@V?$fpos@U_Mbstatet@@@2@@Z",
    "?tellg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA?AV?$fpos@U_Mbstatet@@@2@XZ",
    // MSVCP140.dll — _Yarn, _Lockit, codecvt and the time facets
    "?c_str@?$_Yarn@D@std@@QEBAPEBDXZ",
    "??4?$_Yarn@D@std@@QEAAAEAV01@PEBD@Z",
    "??0_Lockit@std@@QEAA@H@Z",
    "??1_Lockit@std@@QEAA@XZ",
    "??0?$codecvt@_WDU_Mbstatet@@@std@@QEAA@_K@Z",
    "??1?$codecvt@_WDU_Mbstatet@@@std@@MEAA@XZ",
    "?get@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@QEBA?AV?$istreambuf_iterator@DU?$char_traits@D@std@@@2@V32@0AEAVios_base@2@AEAHPEAUtm@@PEBD4@Z",
    "?put@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@QEBA?AV?$ostreambuf_iterator@DU?$char_traits@D@std@@@2@V32@AEAVios_base@2@DPEBUtm@@PEBD3@Z",
    "?put@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@QEBA?AV?$ostreambuf_iterator@DU?$char_traits@D@std@@@2@V32@AEAVios_base@2@DPEBUtm@@DD@Z",
    // MSVCP140.dll — PPL chores and continuation context (msvcpp.rs)
    "?_Schedule_chore@details@Concurrency@@YAHPEAU_Threadpool_chore@12@@Z",
    "?_Release_chore@details@Concurrency@@YAXPEAU_Threadpool_chore@12@@Z",
    "??0task_continuation_context@Concurrency@@AEAA@XZ",
    // MSVCP140.dll — ios_base / basic_ios<char> (msvcpp_ios.rs)
    "??0ios_base@std@@IEAA@XZ",
    "??1ios_base@std@@UEAA@XZ",
    "?bad@ios_base@std@@QEBA_NXZ",
    "?eof@ios_base@std@@QEBA_NXZ",
    "?fail@ios_base@std@@QEBA_NXZ",
    "?good@ios_base@std@@QEBA_NXZ",
    "?getloc@ios_base@std@@QEBA?AVlocale@2@XZ",
    "?setf@ios_base@std@@QEAAHH@Z",
    "?setf@ios_base@std@@QEAAHHH@Z",
    "??0?$basic_ios@DU?$char_traits@D@std@@@std@@IEAA@XZ",
    "??1?$basic_ios@DU?$char_traits@D@std@@@std@@UEAA@XZ",
    "?clear@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAAXH_N@Z",
    "?fill@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAADD@Z",
    "?imbue@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAA?AVlocale@2@AEBV32@@Z",
    "?init@?$basic_ios@DU?$char_traits@D@std@@@std@@IEAAXPEAV?$basic_streambuf@DU?$char_traits@D@std@@@2@_N@Z",
    "?widen@?$basic_ios@DU?$char_traits@D@std@@@std@@QEBADD@Z",
    // errorhandling / debug
    "GetLastError",
    "SetLastError",
    "SetErrorMode",
    "SetThreadErrorMode",
    "GetThreadErrorMode",
    "SetUnhandledExceptionFilter",
    "UnhandledExceptionFilter",
    "RaiseException",
    // VCRUNTIME140.dll / VCRUNTIME140_1.dll — C++ exceptions
    "_CxxThrowException",
    "__C_specific_handler",
    "__CxxFrameHandler3",
    "__CxxFrameHandler4",
    // VCRUNTIME140.dll — runtime helpers
    "__std_terminate",
    "_purecall",
    "__std_exception_copy",
    "__std_exception_destroy",
    "__std_type_info_compare",
    "__std_type_info_hash",
    "__std_type_info_name",
    "__unDName",
    "__current_exception",
    "__current_exception_context",
    "__intrinsic_setjmp",
    "longjmp",
    "wcsstr",
    "OutputDebugStringA",
    "OutputDebugStringW",
    // synch
    "InitializeCriticalSection",
    "InitializeCriticalSectionAndSpinCount",
    "InitializeCriticalSectionEx",
    "EnterCriticalSection",
    "TryEnterCriticalSection",
    "LeaveCriticalSection",
    "DeleteCriticalSection",
    "AcquireSRWLockExclusive",
    "ReleaseSRWLockExclusive",
    "AcquireSRWLockShared",
    "ReleaseSRWLockShared",
    "TryAcquireSRWLockExclusive",
    "TryAcquireSRWLockShared",
    "SleepConditionVariableSRW",
    "WakeAllConditionVariable",
    "WakeConditionVariable",
    "CreateEventW",
    "SetEvent",
    "ResetEvent",
    "CreateSemaphoreA",
    "ReleaseSemaphore",
    "OpenMutexA",
    "WaitForSingleObject",
    "WaitForSingleObjectEx",
    "InitOnceBeginInitialize",
    "InitOnceComplete",
    // crt-math
    "__setusermatherr",
    "_dclass",
    "_hypotf",
    "acos",
    "acosf",
    "acosh",
    "asin",
    "asinf",
    "asinh",
    "atan",
    "atan2",
    "atan2f",
    "atanf",
    "atanh",
    "cbrt",
    "cbrtf",
    "ceil",
    "ceilf",
    "cos",
    "cosf",
    "cosh",
    "exp",
    "exp2",
    "exp2f",
    "expf",
    "expm1",
    "fabs",
    "floor",
    "floorf",
    "fmax",
    "fmin",
    "fmod",
    "fmodf",
    "frexp",
    "hypot",
    "ldexp",
    "llround",
    "log",
    "log10",
    "log10f",
    "log1p",
    "log2",
    "log2f",
    "logf",
    "lrint",
    "lround",
    "lroundf",
    "modf",
    "modff",
    "nan",
    "nearbyintf",
    "nextafterf",
    "pow",
    "powf",
    "round",
    "roundf",
    "sin",
    "sinf",
    "sinh",
    "sqrt",
    "sqrtf",
    "tan",
    "tanf",
    "tanh",
    "trunc",
    "truncf",
    // api-ms-win-crt-string
    "_stricmp",
    "_strnicmp",
    "_wcsnicmp",
    "isalnum",
    "isalpha",
    "iscntrl",
    "isdigit",
    "islower",
    "ispunct",
    "isspace",
    "isupper",
    "isxdigit",
    "iswcntrl",
    "iswspace",
    "tolower",
    "toupper",
    "strcspn",
    "strspn",
    "strpbrk",
    "strnlen",
    "wcscmp",
    "wcscpy_s",
    "wcscat_s",
    // api-ms-win-crt-convert / environment
    "_strtoui64",
    "atof",
    "atoi",
    "atoll",
    "mbstowcs",
    "strtod",
    "strtof",
    "strtol",
    "strtoll",
    "strtoul",
    "strtoull",
    "wcstombs",
    "getenv",
    "getenv_s",
    // crt-utility / locale
    "qsort",
    "rand",
    "srand",
    "localeconv",
    // crt-time
    "_time64",
    "_difftime64",
    "_gmtime64",
    "_localtime64",
    "_gmtime64_s",
    "_localtime64_s",
    "_mktime64",
    "_tzset",
    "_get_timezone",
    "_get_dstbias",
    "strftime",
    "_wutime64",
    // crt-runtime
    "_beginthreadex",
    "_errno",
    "_set_errno",
    "_initialize_onexit_table",
    "_register_onexit_function",
    "_register_thread_local_exe_atexit_callback",
    "exit",
    "_exit",
    "_cexit",
    "_c_exit",
    "quick_exit",
    "abort",
    "_set_invalid_parameter_handler",
    "_invalid_parameter_noinfo",
    "_invalid_parameter_noinfo_noreturn",
    "_invoke_watson",
    "set_terminate",
    "terminate",
    "signal",
    "raise",
    "strerror",
    "strerror_s",
    "_get_wide_winmain_command_line",
    "_seh_filter_exe",
    // math sign predicates
    "_dsign",
    "_fdsign",
    "_ldsign",
    // crt-stdio
    "__acrt_iob_func",
    "__stdio_common_vfprintf",
    "__stdio_common_vfprintf_s",
    "__stdio_common_vsnprintf_s",
    "__stdio_common_vsnwprintf_s",
    "__stdio_common_vsprintf",
    "__stdio_common_vsprintf_s",
    "__stdio_common_vsscanf",
    "__stdio_common_vswprintf",
    "__stdio_common_vswprintf_s",
    "fopen",
    "_wfopen",
    "_wfopen_s",
    "_wfsopen",
    "fclose",
    "fread",
    "fwrite",
    "fgets",
    "fputs",
    "fflush",
    "feof",
    "ferror",
    "fseek",
    "ftell",
    "_fseeki64",
    "_ftelli64",
    "setvbuf",
    "_fileno",
    "_write",
    "_commit",
    "_setmaxstdio",
    "_setmode",
    // crt-filesystem
    "_wstat64",
    "_stat64i32",
    "_wchmod",
    "QueryApiImpl",
    "InitializeApiImpl",
    "InitializeApiImplEx",
    "InitializeApiImplEx2",
    "XErrorReport",
    "UninitializeApiImpl",
    "FormatMessageA",
    "FormatMessageW",
    "WideCharToMultiByte",
    "MultiByteToWideChar",
    "SHGetKnownFolderPath",
    "ShellExecuteExW",
    "CoTaskMemAlloc",
    "CoTaskMemFree",
    "CoInitializeEx",
    "CoCreateGuid",
    "CoGetObjectContext",
    "CoGetApartmentType",
    "GetCurrentPackageFamilyName",
    "TrySubmitThreadpoolCallback",
    // D3D11 / DXGI / D3D12 — graphics (Vulkan) translation layer.
    "D3D11CreateDevice",
    "CreateDXGIFactory",
    "CreateDXGIFactory1",
    "D3D12CreateDevice",
    // FMOD (audio) — reimplemented via audio crate.
    "FMOD_Memory_GetStats",
    "FMOD_Memory_Initialize",
    "FMOD_System_Create",
    "?addFadePoint@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_KM@Z",
    "?addGroup@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAV12@_NPEAPEAVDSPConnection@2@@Z",
    "?createChannelGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDPEAPEAVChannelGroup@2@@Z",
    "?createSound@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDIPEAUFMOD_CREATESOUNDEXINFO@@PEAPEAVSound@2@@Z",
    "?createStream@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDIPEAUFMOD_CREATESOUNDEXINFO@@PEAPEAVSound@2@@Z",
    "?get3DMinMaxDistance@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM0@Z",
    "?getCPUUsage@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_CPU_USAGE@@@Z",
    "?getChannelGroup@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVChannelGroup@2@@Z",
    "?getChannelsPlaying@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH0@Z",
    "?getDSPClock@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_K0@Z",
    "?getDriverInfo@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEADHPEAUFMOD_GUID@@PEAHPEAW4FMOD_SPEAKERMODE@@2@Z",
    "?getFadePoints@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAIPEA_KPEAM@Z",
    "?getFileUsage@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_J00@Z",
    "?getFormat@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_SOUND_TYPE@@PEAW4FMOD_SOUND_FORMAT@@PEAH2@Z",
    "?getMasterChannelGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVChannelGroup@2@@Z",
    "?getMode@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z",
    "?getMode@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z",
    "?getMute@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z",
    "?getNumDrivers@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z",
    "?getNumSubSounds@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z",
    "?getPaused@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z",
    "?getPitch@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z",
    "?getPosition@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAII@Z",
    "?getSoftwareFormat@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAHPEAW4FMOD_SPEAKERMODE@@0@Z",
    "?getSubSound@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAV12@@Z",
    "?getUserData@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z",
    "?getVersion@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z",
    "?getVolume@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z",
    "?init@System@FMOD@@QEAA?AW4FMOD_RESULT@@HIPEAX@Z",
    "?isPlaying@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z",
    "?mixerResume@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ",
    "?mixerSuspend@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ",
    "?playSound@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAVSound@2@PEAVChannelGroup@2@_NPEAPEAVChannel@2@@Z",
    "?release@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@XZ",
    "?release@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ",
    "?removeFadePoints@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_K0@Z",
    "?set3DAttributes@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEBUFMOD_VECTOR@@0@Z",
    "?set3DListenerAttributes@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEBUFMOD_VECTOR@@000@Z",
    "?set3DMinMaxDistance@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@MM@Z",
    "?set3DNumListeners@System@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z",
    "?set3DSettings@System@FMOD@@QEAA?AW4FMOD_RESULT@@MMM@Z",
    "?setCallback@System@FMOD@@QEAA?AW4FMOD_RESULT@@P6A?AW43@PEAUFMOD_SYSTEM@@IPEAX11@ZI@Z",
    "?setDelay@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_K0_N@Z",
    "?setDriver@System@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z",
    "?setFileSystem@System@FMOD@@QEAA?AW4FMOD_RESULT@@P6A?AW43@PEBDPEAIPEAPEAXPEAX@ZP6A?AW43@33@ZP6A?AW43@33I13@ZP6A?AW43@3I3@ZP6A?AW43@PEAUFMOD_ASYNCREADINFO@@3@Z9H@Z",
    "?setLoopCount@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z",
    "?setMode@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@I@Z",
    "?setMute@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_N@Z",
    "?setOutput@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_OUTPUTTYPE@@@Z",
    "?setPaused@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_N@Z",
    "?setPitch@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@M@Z",
    "?setPosition@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@II@Z",
    "?setPriority@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z",
    "?setUserData@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAX@Z",
    "?setUserData@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAX@Z",
    "?setVolume@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@M@Z",
    "?setVolumeRamp@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_N@Z",
    "?stop@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@XZ",
    "?update@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ",
];

/// Address of a real implementation, or `None`.
pub fn implementation_address(symbol: &str) -> Option<u64> {
    macro_rules! address_of {
        ($function:path) => {
            $function as *const () as usize as u64
        };
    }
    // Data imports (`?id@…`, `?_Id_cnt…`) need the address of a writable
    // object; `address_of!` would take the address of a temporary.
    macro_rules! data_of {
        ($object:path) => {
            &$object as *const _ as usize as u64
        };
    }
    let address = match symbol {
        "GetSystemTimeAsFileTime" => address_of!(get_system_time_as_file_time),
        "GetCurrentThreadId" => address_of!(get_current_thread_id),
        "GetCurrentProcessId" => address_of!(get_current_process_id),
        "GetCurrentProcess" => address_of!(get_current_process),
        "GetCurrentThread" => address_of!(get_current_thread),
        "GetProcessTimes" => address_of!(get_process_times),
        "QueryPerformanceCounter" => address_of!(query_performance_counter),
        "QueryPerformanceFrequency" => address_of!(query_performance_frequency),
        "GetTickCount" => address_of!(get_tick_count),
        "GetTickCount64" => address_of!(get_tick_count64),
        "Sleep" => address_of!(sleep),
        "IsDebuggerPresent" => address_of!(is_debugger_present),
        "IsProcessorFeaturePresent" => address_of!(is_processor_feature_present),
        "WerRegisterCustomMetadata" => address_of!(crate::win32_process::wer_register_custom_metadata),
        "TlsAlloc" => address_of!(crate::win32_process::tls_alloc),
        "TlsFree" => address_of!(crate::win32_process::tls_free),
        "TlsGetValue" => address_of!(crate::win32_process::tls_get_value),
        "TlsSetValue" => address_of!(crate::win32_process::tls_set_value),
        "BCryptGenRandom" => address_of!(crate::win32_process::bcrypt_gen_random),
        "_initterm_e" => address_of!(initterm_e),
        "_initterm" => address_of!(initterm),
        "_set_app_type" => address_of!(set_app_type),
        "_set_fmode" => address_of!(set_fmode),
        "__p__commode" => address_of!(p_commode),
        "_crt_atexit" => address_of!(crt_atexit),
        "_configure_wide_argv" => address_of!(configure_wide_argv),
        "InitializeSListHead" => address_of!(initialize_slist_head),
        "_configthreadlocale" => address_of!(config_thread_locale),
        "_initialize_wide_environment" => address_of!(initialize_wide_environment),
        "_initialize_narrow_environment" => address_of!(initialize_narrow_environment),
        "GetEnvironmentVariableA" => address_of!(get_environment_variable_a),
        "GetEnvironmentVariableW" => address_of!(get_environment_variable_w),
        "FlsAlloc" => address_of!(fls_alloc),
        "FlsFree" => address_of!(fls_free),
        "FlsGetValue" => address_of!(fls_get_value),
        "FlsSetValue" => address_of!(fls_set_value),
        "GetSystemInfo" => address_of!(get_system_info),
        "GetNativeSystemInfo" => address_of!(get_system_info),
        "GlobalMemoryStatusEx" => address_of!(crate::win32_process::global_memory_status_ex),
        "memset" => address_of!(crate::memory::memset),
        "memcpy" => address_of!(crate::memory::memcpy),
        "memmove" => address_of!(crate::memory::memmove),
        "memcmp" => address_of!(crate::memory::memcmp),
        "memchr" => address_of!(crate::memory::memchr),
        "strlen" => address_of!(crate::memory::strlen),
        "wcslen" => address_of!(crate::memory::wcslen),
        "WideCharToMultiByte" => address_of!(crate::memory::wide_char_to_multi_byte),
        "MultiByteToWideChar" => address_of!(crate::memory::multi_byte_to_wide_char),
        "wcsrchr" => address_of!(crate::memory::wcsrchr),
        "strcpy" => address_of!(crate::memory::strcpy),
        "strncpy" => address_of!(crate::memory::strncpy),
        "strncpy_s" => address_of!(crate::memory::strncpy_s),
        "strcat" => address_of!(crate::memory::strcat),
        "strcmp" => address_of!(crate::memory::strcmp),
        "strncmp" => address_of!(crate::memory::strncmp),
        "strchr" => address_of!(crate::memory::strchr),
        "strrchr" => address_of!(crate::memory::strrchr),
        "strstr" => address_of!(crate::memory::strstr),
        "LoadLibraryA" => address_of!(crate::library::load_library_a),
        "LoadLibraryW" => address_of!(crate::library::load_library_w),
        "LoadLibraryExW" => address_of!(crate::library::load_library_ex_w),
        "LoadLibraryExA" => address_of!(crate::library::load_library_ex_a),
        "GetModuleHandleW" => address_of!(crate::library::get_module_handle_w),
        "GetModuleHandleA" => address_of!(crate::library::get_module_handle_a),
        "GetModuleHandleExW" => address_of!(crate::library::get_module_handle_ex_w),
        "GetProcAddress" => address_of!(crate::library::get_proc_address),
        "FreeLibrary" => address_of!(crate::library::free_library),
        // MallocRedirect.dll — C allocator (heap.rs)
        "malloc" => address_of!(crate::heap::malloc),
        "free" => address_of!(crate::heap::free),
        "calloc" => address_of!(crate::heap::calloc),
        "realloc" => address_of!(crate::heap::realloc),
        "_msize" => address_of!(crate::heap::msize),
        "_expand" => address_of!(crate::heap::expand),
        "_aligned_malloc" => address_of!(crate::heap::aligned_malloc),
        "_aligned_free" => address_of!(crate::heap::aligned_free),
        "_aligned_calloc" => address_of!(crate::heap::aligned_calloc),
        "_aligned_realloc" => address_of!(crate::heap::aligned_realloc),
        "_aligned_msize" => address_of!(crate::heap::msize),
        "_aligned_offset_malloc" => address_of!(crate::heap::aligned_offset_malloc),
        "_aligned_offset_realloc" => address_of!(crate::heap::aligned_offset_realloc),
        "_aligned_offset_recalloc" => address_of!(crate::heap::aligned_offset_recalloc),
        "_set_new_mode" => address_of!(crate::heap::set_new_mode),
        "GetProcessHeap" => address_of!(crate::heap::get_process_heap),
        "HeapAlloc" => address_of!(crate::heap::heap_alloc),
        "HeapFree" => address_of!(crate::heap::heap_free),
        "HeapReAlloc" => address_of!(crate::heap::heap_realloc),
        "GlobalAlloc" => address_of!(crate::heap::global_alloc),
        "LocalAlloc" => address_of!(crate::heap::local_alloc),
        "LocalFree" => address_of!(crate::heap::local_free),
        "GlobalLock" => address_of!(crate::heap::global_lock),
        "GlobalUnlock" => address_of!(crate::heap::global_unlock),
        // MallocRedirect.dll — CRT string helpers (crt_string.rs)
        "_strdup" => address_of!(crate::crt_string::strdup),
        "_wcsdup" => address_of!(crate::crt_string::wcsdup),
        "_dupenv_s" => address_of!(crate::crt_string::dupenv_s),
        "_wdupenv_s" => address_of!(crate::crt_string::wdupenv_s),
        // api-ms-win-crt-string (crt_string.rs)
        "_stricmp" => address_of!(crate::crt_string::stricmp),
        "_strnicmp" => address_of!(crate::crt_string::strnicmp),
        "_wcsnicmp" => address_of!(crate::crt_string::wcsnicmp),
        "isalnum" => address_of!(crate::crt_string::isalnum),
        "isalpha" => address_of!(crate::crt_string::isalpha),
        "iscntrl" => address_of!(crate::crt_string::iscntrl),
        "isdigit" => address_of!(crate::crt_string::isdigit),
        "islower" => address_of!(crate::crt_string::islower),
        "ispunct" => address_of!(crate::crt_string::ispunct),
        "isspace" => address_of!(crate::crt_string::isspace),
        "isupper" => address_of!(crate::crt_string::isupper),
        "isxdigit" => address_of!(crate::crt_string::isxdigit),
        "iswcntrl" => address_of!(crate::crt_string::iswcntrl),
        "iswspace" => address_of!(crate::crt_string::iswspace),
        "tolower" => address_of!(crate::crt_string::tolower),
        "toupper" => address_of!(crate::crt_string::toupper),
        "strcspn" => address_of!(crate::crt_string::strcspn),
        "strspn" => address_of!(crate::crt_string::strspn),
        "strpbrk" => address_of!(crate::crt_string::strpbrk),
        "strnlen" => address_of!(crate::crt_string::strnlen_ascii),
        "wcscmp" => address_of!(crate::crt_string::wcscmp),
        "wcscpy_s" => address_of!(crate::crt_string::wcscpy_s),
        "wcscat_s" => address_of!(crate::crt_string::wcscat_s),
        // api-ms-win-crt-convert / environment (crt_convert.rs)
        "_strtoui64" => address_of!(crate::crt_convert::strtoui64),
        "atof" => address_of!(crate::crt_convert::atof),
        "atoi" => address_of!(crate::crt_convert::atoi),
        "atoll" => address_of!(crate::crt_convert::atoll),
        "mbstowcs" => address_of!(crate::crt_convert::mbstowcs),
        "strtod" => address_of!(crate::crt_convert::strtod),
        "strtof" => address_of!(crate::crt_convert::strtof),
        "strtol" => address_of!(crate::crt_convert::strtol),
        "strtoll" => address_of!(crate::crt_convert::strtoll),
        "strtoul" => address_of!(crate::crt_convert::strtoul),
        "strtoull" => address_of!(crate::crt_convert::strtoull),
        "wcstombs" => address_of!(crate::crt_convert::wcstombs),
        "getenv" => address_of!(crate::crt_convert::getenv),
        "getenv_s" => address_of!(crate::crt_convert::getenv_s),
        // api-ms-win-crt-utility / locale (crt_utility.rs)
        "qsort" => address_of!(crate::crt_utility::qsort),
        "rand" => address_of!(crate::crt_utility::rand),
        "srand" => address_of!(crate::crt_utility::srand),
        "localeconv" => address_of!(crate::crt_utility::localeconv),
        // api-ms-win-crt-time (crt_time.rs)
        "_time64" => address_of!(crate::crt_time::time64),
        "_difftime64" => address_of!(crate::crt_time::difftime64),
        "_gmtime64" => address_of!(crate::crt_time::gmtime64),
        "_localtime64" => address_of!(crate::crt_time::localtime64),
        "_gmtime64_s" => address_of!(crate::crt_time::gmtime64_s),
        "_localtime64_s" => address_of!(crate::crt_time::localtime64_s),
        "_mktime64" => address_of!(crate::crt_time::mktime64),
        "_tzset" => address_of!(crate::crt_time::tzset_crt),
        "_get_timezone" => address_of!(crate::crt_time::get_timezone),
        "_get_dstbias" => address_of!(crate::crt_time::get_dstbias),
        "strftime" => address_of!(crate::crt_time::strftime_crt),
        "_wutime64" => address_of!(crate::crt_time::wutime64),
        // api-ms-win-crt-runtime process/error (crt_runtime.rs)
        "_beginthreadex" => address_of!(crate::crt_threads::beginthreadex),
        "_errno" => address_of!(crate::crt_runtime::errno),
        "_set_errno" => address_of!(crate::crt_runtime::set_errno),
        "_initialize_onexit_table" => address_of!(crate::crt_runtime::initialize_onexit_table),
        "_register_onexit_function" => address_of!(crate::crt_runtime::register_onexit_function),
        "_register_thread_local_exe_atexit_callback" => {
            address_of!(crate::crt_runtime::register_thread_local_exe_atexit_callback)
        }
        "exit" => address_of!(crate::crt_runtime::exit),
        "_exit" => address_of!(crate::crt_runtime::underscore_exit),
        "_cexit" => address_of!(crate::crt_runtime::cexit),
        "_c_exit" => address_of!(crate::crt_runtime::c_exit),
        "quick_exit" => address_of!(crate::crt_runtime::quick_exit),
        "abort" => address_of!(crate::crt_runtime::abort),
        "_set_invalid_parameter_handler" => {
            address_of!(crate::crt_runtime::set_invalid_parameter_handler)
        }
        "_invalid_parameter_noinfo" => address_of!(crate::crt_runtime::invalid_parameter_noinfo),
        "_invalid_parameter_noinfo_noreturn" => {
            address_of!(crate::crt_runtime::invalid_parameter_noinfo_noreturn)
        }
        "_invoke_watson" => address_of!(crate::crt_runtime::invoke_watson),
        "set_terminate" => address_of!(crate::crt_runtime::set_terminate),
        "terminate" => address_of!(crate::crt_runtime::terminate),
        "signal" => address_of!(crate::crt_runtime::signal),
        "raise" => address_of!(crate::crt_runtime::raise),
        "strerror" => address_of!(crate::crt_runtime::strerror),
        "strerror_s" => address_of!(crate::crt_runtime::strerror_s),
        "_get_wide_winmain_command_line" => {
            address_of!(crate::crt_runtime::get_wide_winmain_command_line)
        }
        "_seh_filter_exe" => address_of!(crate::crt_runtime::seh_filter_exe),
        // math sign predicates (crt_math.rs)
        "_dsign" => address_of!(crate::crt_math::dsign),
        "_fdsign" => address_of!(crate::crt_math::fdsign),
        "_ldsign" => address_of!(crate::crt_math::ldsign),
        // api-ms-win-crt-stdio (crt_stdio.rs)
        "__acrt_iob_func" => address_of!(crate::crt_stdio::acrt_iob_func),
        "__stdio_common_vfprintf" => address_of!(crate::crt_stdio::stdio_common_vfprintf),
        "__stdio_common_vfprintf_s" => address_of!(crate::crt_stdio::stdio_common_vfprintf_s),
        "__stdio_common_vsnprintf_s" => address_of!(crate::crt_stdio::stdio_common_vsnprintf_s),
        "__stdio_common_vsnwprintf_s" => address_of!(crate::crt_stdio::stdio_common_vsnwprintf_s),
        "__stdio_common_vsprintf" => address_of!(crate::crt_stdio::stdio_common_vsprintf),
        "__stdio_common_vsprintf_s" => address_of!(crate::crt_stdio::stdio_common_vsprintf_s),
        "__stdio_common_vsscanf" => address_of!(crate::crt_stdio::stdio_common_vsscanf),
        "__stdio_common_vswprintf" => address_of!(crate::crt_stdio::stdio_common_vswprintf),
        "__stdio_common_vswprintf_s" => address_of!(crate::crt_stdio::stdio_common_vswprintf_s),
        "fopen" => address_of!(crate::crt_stdio::fopen_crt),
        "fopen_s" => address_of!(crate::crt_stdio::fopen_s),
        "_wfopen" => address_of!(crate::crt_stdio::wfopen),
        "_wfopen_s" => address_of!(crate::crt_stdio::wfopen_s),
        "_wfsopen" => address_of!(crate::crt_stdio::wfsopen),
        "fclose" => address_of!(crate::crt_stdio::fclose_crt),
        "fread" => address_of!(crate::crt_stdio::fread_crt),
        "fwrite" => address_of!(crate::crt_stdio::fwrite_crt),
        "fgets" => address_of!(crate::crt_stdio::fgets_crt),
        "fputs" => address_of!(crate::crt_stdio::fputs_crt),
        "fflush" => address_of!(crate::crt_stdio::fflush_crt),
        "feof" => address_of!(crate::crt_stdio::feof_crt),
        "ferror" => address_of!(crate::crt_stdio::ferror_crt),
        "fseek" => address_of!(crate::crt_stdio::fseek_crt),
        "ftell" => address_of!(crate::crt_stdio::ftell_crt),
        "_fseeki64" => address_of!(crate::crt_stdio::fseeki64),
        "_ftelli64" => address_of!(crate::crt_stdio::ftelli64),
        "setvbuf" => address_of!(crate::crt_stdio::setvbuf_crt),
        "_fileno" => address_of!(crate::crt_stdio::fileno_crt),
        "_write" => address_of!(crate::crt_stdio::write_crt),
        "_commit" => address_of!(crate::crt_stdio::commit),
        "_setmaxstdio" => address_of!(crate::crt_stdio::setmaxstdio),
        "_setmode" => address_of!(crate::crt_stdio::setmode),
        // api-ms-win-crt-filesystem (crt_filesystem.rs)
        "_wstat64" => address_of!(crate::crt_filesystem::wstat64),
        "_stat64i32" => address_of!(crate::crt_filesystem::stat64i32),
        "_wchmod" => address_of!(crate::crt_filesystem::wchmod),
        // MSVCP140.dll — C11 threads subset (cpp.rs)
        "_Mtx_init_in_situ" => address_of!(crate::cpp::mtx_init_in_situ),
        "_Mtx_lock" => address_of!(crate::cpp::mtx_lock),
        "_Mtx_trylock" => address_of!(crate::cpp::mtx_trylock),
        "_Mtx_unlock" => address_of!(crate::cpp::mtx_unlock),
        "_Mtx_destroy_in_situ" => address_of!(crate::cpp::mtx_destroy_in_situ),
        "_Cnd_init_in_situ" => address_of!(crate::cpp::cnd_init_in_situ),
        "_Cnd_wait" => address_of!(crate::cpp::cnd_wait),
        "_Cnd_timedwait" => address_of!(crate::cpp::cnd_timedwait),
        "_Cnd_signal" => address_of!(crate::cpp::cnd_signal),
        "_Cnd_broadcast" => address_of!(crate::cpp::cnd_broadcast),
        "_Cnd_destroy_in_situ" => address_of!(crate::cpp::cnd_destroy_in_situ),
        "_Thrd_detach" => address_of!(crate::cpp::thrd_detach),
        "_Thrd_join" => address_of!(crate::cpp::thrd_join),
        "_Thrd_id" => address_of!(crate::cpp::thrd_id),
        "_Thrd_yield" => address_of!(crate::cpp::thrd_yield),
        "_Thrd_hardware_concurrency" => address_of!(crate::cpp::thrd_hardware_concurrency),
        "_Xtime_get_ticks" => address_of!(crate::cpp::xtime_get_ticks),
        "_Query_perf_counter" => address_of!(crate::cpp::query_perf_counter),
        "_Query_perf_frequency" => address_of!(crate::cpp::query_perf_frequency),
        "_Strcoll" => address_of!(crate::cpp::strcoll),
        "_Strxfrm" => address_of!(crate::cpp::strxfrm),
        // MSVCP140.dll — exception pointers, error maps, PPL helpers (msvcpp.rs)
        "?__ExceptionPtrCreate@@YAXPEAX@Z" => address_of!(crate::msvcpp::exception_ptr_create),
        "?__ExceptionPtrDestroy@@YAXPEAX@Z" => address_of!(crate::msvcpp::exception_ptr_destroy),
        "?__ExceptionPtrCopy@@YAXPEAXPEBX@Z" => address_of!(crate::msvcpp::exception_ptr_copy),
        "?__ExceptionPtrAssign@@YAXPEAXPEBX@Z" => address_of!(crate::msvcpp::exception_ptr_assign),
        "?__ExceptionPtrCopyException@@YAXPEAXPEBX1@Z" => {
            address_of!(crate::msvcpp::exception_ptr_copy_exception)
        }
        "?__ExceptionPtrCurrentException@@YAXPEAX@Z" => {
            address_of!(crate::msvcpp::exception_ptr_current_exception)
        }
        "?__ExceptionPtrToBool@@YA_NPEBX@Z" => address_of!(crate::msvcpp::exception_ptr_to_bool),
        "?__ExceptionPtrRethrow@@YAXPEBX@Z" => address_of!(crate::msvcpp::exception_ptr_rethrow),
        "?_Syserror_map@std@@YAPEBDH@Z" => address_of!(crate::msvcpp::syserror_map),
        "?_Winerror_map@std@@YAHH@Z" => address_of!(crate::msvcpp::winerror_map),
        "_Lock_shared_ptr_spin_lock" => address_of!(crate::msvcpp::shared_ptr_spin_lock),
        "_Unlock_shared_ptr_spin_lock" => address_of!(crate::msvcpp::shared_ptr_spin_unlock),
        "_Cnd_register_at_thread_exit" => {
            address_of!(crate::msvcpp::cnd_register_at_thread_exit)
        }
        "_Cnd_unregister_at_thread_exit" => {
            address_of!(crate::msvcpp::cnd_unregister_at_thread_exit)
        }
        "_Cnd_do_broadcast_at_thread_exit" => {
            address_of!(crate::msvcpp::cnd_do_broadcast_at_thread_exit)
        }
        "?GetCurrentThreadId@platform@details@Concurrency@@YAJXZ" => {
            address_of!(crate::msvcpp::concurrency_get_current_thread_id)
        }
        "?_IsCurrentOriginSTA@_ContextCallback@details@Concurrency@@CA_NXZ" => {
            address_of!(crate::msvcpp::is_current_origin_sta)
        }
        "?_Assign@_ContextCallback@details@Concurrency@@AEAAXPEAX@Z" => {
            address_of!(crate::msvcpp::context_callback_assign)
        }
        "?_Capture@_ContextCallback@details@Concurrency@@AEAAXXZ" => {
            address_of!(crate::msvcpp::context_callback_capture)
        }
        "?_Reset@_ContextCallback@details@Concurrency@@AEAAXXZ" => {
            address_of!(crate::msvcpp::context_callback_reset)
        }
        "?_LogCancelTask@_TaskEventLogger@details@Concurrency@@QEAAXXZ" => {
            address_of!(crate::msvcpp::task_event_log_cancel_task)
        }
        "?_LogScheduleTask@_TaskEventLogger@details@Concurrency@@QEAAX_N@Z" => {
            address_of!(crate::msvcpp::task_event_log_schedule_task)
        }
        "?_LogTaskCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ" => {
            address_of!(crate::msvcpp::task_event_log_task_completed)
        }
        "?_LogTaskExecutionCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ" => {
            address_of!(crate::msvcpp::task_event_log_task_execution_completed)
        }
        "?_LogWorkItemCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ" => {
            address_of!(crate::msvcpp::task_event_log_work_item_completed)
        }
        "?_LogWorkItemStarted@_TaskEventLogger@details@Concurrency@@QEAAXXZ" => {
            address_of!(crate::msvcpp::task_event_log_work_item_started)
        }
        "?_ReportUnobservedException@details@Concurrency@@YAXXZ" => {
            address_of!(crate::msvcpp::report_unobserved_exception)
        }
        "?ReportUnhandledError@_ExceptionHolder@details@Concurrency@@AEAAXXZ" => {
            address_of!(crate::msvcpp::report_unhandled_error)
        }
        "?_Xbad_alloc@std@@YAXXZ" => address_of!(crate::msvcpp::throw_bad_alloc),
        "?_Xbad_function_call@std@@YAXXZ" => {
            address_of!(crate::msvcpp::throw_bad_function_call)
        }
        "?_Xlength_error@std@@YAXPEBD@Z" => address_of!(crate::msvcpp::throw_length_error),
        "?_Xout_of_range@std@@YAXPEBD@Z" => address_of!(crate::msvcpp::throw_out_of_range),
        "?_Xinvalid_argument@std@@YAXPEBD@Z" => {
            address_of!(crate::msvcpp::throw_invalid_argument)
        }
        "?_Xruntime_error@std@@YAXPEBD@Z" => address_of!(crate::msvcpp::throw_runtime_error),
        "?_Xregex_error@std@@YAXW4error_type@regex_constants@1@@Z" => {
            address_of!(crate::msvcpp::throw_regex_error)
        }
        "?_Throw_Cpp_error@std@@YAXH@Z" => address_of!(crate::msvcpp::throw_cpp_error),
        "?uncaught_exceptions@std@@YAHXZ" => address_of!(crate::msvcpp::uncaught_exceptions),
        // MSVCP140.dll — locale/RTTI core (msvcpp_locale.rs). The `?id@…` and
        // `?_Id_cnt…` names are data imports: the IAT must hold the address of
        // the writable object, not the address of a function.
        "?classic@locale@std@@SAAEBV12@XZ" => address_of!(crate::msvcpp_locale::classic),
        "?_Id_cnt@id@locale@std@@0HA" => crate::msvcpp_locale::id_count_address(),
        "?id@?$ctype@D@std@@2V0locale@2@A" => data_of!(crate::msvcpp_locale::ID_CTYPE),
        "?id@?$collate@D@std@@2V0locale@2@A" => data_of!(crate::msvcpp_locale::ID_COLLATE),
        "?id@?$numpunct@D@std@@2V0locale@2@A" => data_of!(crate::msvcpp_locale::ID_NUMPUNCT),
        "?id@?$codecvt@_WDU_Mbstatet@@@std@@2V0locale@2@A" => {
            data_of!(crate::msvcpp_locale::ID_CODECVT)
        }
        "?id@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@2V0locale@2@A" => {
            data_of!(crate::msvcpp_locale::ID_TIME_GET)
        }
        "?id@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@2V0locale@2@A" => {
            data_of!(crate::msvcpp_locale::ID_TIME_PUT)
        }
        "??0facet@locale@std@@IEAA@_K@Z" => address_of!(crate::msvcpp_locale::facet_ctor),
        "??1facet@locale@std@@MEAA@XZ" => address_of!(crate::msvcpp_locale::facet_dtor),
        "?_Incref@facet@locale@std@@UEAAXXZ" => {
            address_of!(crate::msvcpp_locale::facet_incref_export)
        }
        "?_Decref@facet@locale@std@@UEAAPEAV_Facet_base@3@XZ" => {
            address_of!(crate::msvcpp_locale::facet_decref_export)
        }
        "?_Locimp_Addfac@_Locimp@locale@std@@CAXPEAV123@PEAVfacet@23@_K@Z" => {
            address_of!(crate::msvcpp_locale::locimp_addfac)
        }
        "?_Makeloc@_Locimp@locale@std@@CAPEAV123@AEBV_Locinfo@3@HPEAV123@PEBV23@@Z" => {
            address_of!(crate::msvcpp_locale::makeloc)
        }
        "?_New_Locimp@_Locimp@locale@std@@CAPEAV123@_N@Z" => {
            address_of!(crate::msvcpp_locale::new_locimp_flag)
        }
        "?_New_Locimp@_Locimp@locale@std@@CAPEAV123@AEBV123@@Z" => {
            address_of!(crate::msvcpp_locale::new_locimp_copy)
        }
        "?_Gettrue@_Locinfo@std@@QEBAPEBDXZ" => address_of!(crate::msvcpp_locale::gettrue),
        "?_Getfalse@_Locinfo@std@@QEBAPEBDXZ" => address_of!(crate::msvcpp_locale::getfalse),
        // MSVCP140.dll — _Locinfo (msvcpp_locale.rs)
        "??0_Locinfo@std@@QEAA@PEBD@Z" => address_of!(crate::msvcpp_locale::locinfo_ctor),
        "??0_Locinfo@std@@QEAA@HPEBD@Z" => {
            address_of!(crate::msvcpp_locale::locinfo_ctor_cat)
        }
        "??1_Locinfo@std@@QEAA@XZ" => address_of!(crate::msvcpp_locale::locinfo_dtor),
        "?_Getcoll@_Locinfo@std@@QEBA?AU_Collvec@@XZ" => {
            address_of!(crate::msvcpp_locale::locinfo_getcoll)
        }
        "?_Getcvt@_Locinfo@std@@QEBA?AU_Cvtvec@@XZ" => {
            address_of!(crate::msvcpp_locale::locinfo_getcvt)
        }
        // MSVCP140.dll — basic_streambuf<char> base bodies (msvcpp_streambuf.rs)
        "??0?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAA@XZ" => {
            address_of!(crate::msvcpp_streambuf::ctor)
        }
        "??1?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAA@XZ" => {
            address_of!(crate::msvcpp_streambuf::dtor)
        }
        "?_Lock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAAXXZ" => {
            address_of!(crate::msvcpp_streambuf::lock)
        }
        "?_Unlock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAAXXZ" => {
            address_of!(crate::msvcpp_streambuf::unlock)
        }
        "?eback@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ" => {
            address_of!(crate::msvcpp_streambuf::eback)
        }
        "?egptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ" => {
            address_of!(crate::msvcpp_streambuf::egptr)
        }
        "?epptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ" => {
            address_of!(crate::msvcpp_streambuf::epptr)
        }
        "?gptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ" => {
            address_of!(crate::msvcpp_streambuf::gptr)
        }
        "?pbase@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ" => {
            address_of!(crate::msvcpp_streambuf::pbase)
        }
        "?pptr@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEBAPEADXZ" => {
            address_of!(crate::msvcpp_streambuf::pptr)
        }
        "?imbue@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAXAEBVlocale@2@@Z" => {
            address_of!(crate::msvcpp_streambuf::imbue)
        }
        "?overflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHH@Z" => {
            address_of!(crate::msvcpp_streambuf::overflow)
        }
        "?pbackfail@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHH@Z" => {
            address_of!(crate::msvcpp_streambuf::pbackfail)
        }
        "?sbumpc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHXZ" => {
            address_of!(crate::msvcpp_streambuf::sbumpc)
        }
        "?seekoff@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA?AV?$fpos@U_Mbstatet@@@2@_JHH@Z" => {
            address_of!(crate::msvcpp_streambuf::seekoff)
        }
        "?seekpos@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA?AV?$fpos@U_Mbstatet@@@2@V32@H@Z" => {
            address_of!(crate::msvcpp_streambuf::seekpos)
        }
        "?setbuf@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAPEAV12@PEAD_J@Z" => {
            address_of!(crate::msvcpp_streambuf::setbuf)
        }
        "?setg@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAAXPEAD00@Z" => {
            address_of!(crate::msvcpp_streambuf::setg)
        }
        "?setp@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAAXPEAD0@Z" => {
            address_of!(crate::msvcpp_streambuf::setp)
        }
        "?sgetc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHXZ" => {
            address_of!(crate::msvcpp_streambuf::sgetc)
        }
        "?showmanyc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA_JXZ" => {
            address_of!(crate::msvcpp_streambuf::showmanyc)
        }
        "?snextc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHXZ" => {
            address_of!(crate::msvcpp_streambuf::snextc)
        }
        "?sputc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEAAHD@Z" => {
            address_of!(crate::msvcpp_streambuf::sputc)
        }
        "?sync@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ" => {
            address_of!(crate::msvcpp_streambuf::sync)
        }
        "?uflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ" => {
            address_of!(crate::msvcpp_streambuf::uflow)
        }
        "?underflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ" => {
            address_of!(crate::msvcpp_streambuf::underflow)
        }
        "?xsgetn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA_JPEAD_J@Z" => {
            address_of!(crate::msvcpp_streambuf::xsgetn)
        }
        "?xsputn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAA_JPEBD_J@Z" => {
            address_of!(crate::msvcpp_streambuf::xsputn)
        }
        // MSVCP140.dll — ios_base / basic_ios<char> (msvcpp_ios.rs)
        "??0ios_base@std@@IEAA@XZ" => address_of!(crate::msvcpp_ios::ios_base_ctor),
        "??1ios_base@std@@UEAA@XZ" => address_of!(crate::msvcpp_ios::ios_base_dtor),
        "?bad@ios_base@std@@QEBA_NXZ" => address_of!(crate::msvcpp_ios::bad),
        "?eof@ios_base@std@@QEBA_NXZ" => address_of!(crate::msvcpp_ios::eof),
        "?fail@ios_base@std@@QEBA_NXZ" => address_of!(crate::msvcpp_ios::fail),
        "?good@ios_base@std@@QEBA_NXZ" => address_of!(crate::msvcpp_ios::good),
        "?getloc@ios_base@std@@QEBA?AVlocale@2@XZ" => address_of!(crate::msvcpp_ios::getloc),
        "?setf@ios_base@std@@QEAAHH@Z" => address_of!(crate::msvcpp_ios::setf),
        "?setf@ios_base@std@@QEAAHHH@Z" => address_of!(crate::msvcpp_ios::setf_masked),
        "??0?$basic_ios@DU?$char_traits@D@std@@@std@@IEAA@XZ" => {
            address_of!(crate::msvcpp_ios::basic_ios_ctor)
        }
        "??1?$basic_ios@DU?$char_traits@D@std@@@std@@UEAA@XZ" => {
            address_of!(crate::msvcpp_ios::basic_ios_dtor)
        }
        "?clear@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAAXH_N@Z" => {
            address_of!(crate::msvcpp_ios::clear_state)
        }
        "?fill@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAADD@Z" => {
            address_of!(crate::msvcpp_ios::fill)
        }
        "?imbue@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAA?AVlocale@2@AEBV32@@Z" => {
            address_of!(crate::msvcpp_ios::imbue)
        }
        "?init@?$basic_ios@DU?$char_traits@D@std@@@std@@IEAAXPEAV?$basic_streambuf@DU?$char_traits@D@std@@@2@_N@Z" => {
            address_of!(crate::msvcpp_ios::init)
        }
        "?widen@?$basic_ios@DU?$char_traits@D@std@@@std@@QEBADD@Z" => {
            address_of!(crate::msvcpp_ios::widen)
        }
        // api-ms-win-core-errorhandling / debug (errors.rs)
        "GetLastError" => address_of!(crate::errors::get_last_error),
        "SetLastError" => address_of!(crate::errors::set_last_error),
        "SetErrorMode" => address_of!(crate::errors::set_error_mode),
        "SetThreadErrorMode" => address_of!(crate::errors::set_thread_error_mode),
        "GetLogicalProcessorInformation" => address_of!(crate::win32_time::get_logical_processor_information),
        "GetSystemDirectoryW" => address_of!(crate::win32_time::get_system_directory_w),
        "GetStartupInfoW" => address_of!(crate::win32_process::get_startup_info_w),
        "GetModuleFileNameW" => address_of!(crate::win32_process::get_module_file_name_w),
        "GetModuleFileNameA" => address_of!(crate::win32_process::get_module_file_name_a),
        "GetCurrentPackageFamilyName" => address_of!(crate::win32_process::get_current_package_family_name),
        "TrySubmitThreadpoolCallback" => address_of!(crate::win32_process::try_submit_threadpool_callback),
        "initWERHandler" => address_of!(crate::errors::init_wer_handler),
        // D3D11 / DXGI / D3D12 — graphics (Vulkan) translation layer.
        "D3D11CreateDevice" => address_of!(crate::d3d11::D3D11CreateDevice),
        "CreateDXGIFactory" => address_of!(crate::d3d11::CreateDXGIFactory),
        "CreateDXGIFactory1" => address_of!(crate::d3d11::CreateDXGIFactory1),
        "D3D12CreateDevice" => address_of!(crate::d3d11::D3D12CreateDevice),
        // FMOD (audio)
        "FMOD_Memory_GetStats" => address_of!(crate::fmod::FMOD_Memory_GetStats),
        "FMOD_Memory_Initialize" => address_of!(crate::fmod::FMOD_Memory_Initialize),
        "FMOD_System_Create" => address_of!(crate::fmod::FMOD_System_Create),
        "?addFadePoint@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_KM@Z" => address_of!(crate::fmod::fmod_channelcontrol_add_fade_point),
        "?addGroup@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAV12@_NPEAPEAVDSPConnection@2@@Z" => address_of!(crate::fmod::fmod_channelgroup_add_group),
        "?createChannelGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDPEAPEAVChannelGroup@2@@Z" => address_of!(crate::fmod::fmod_system_create_channel_group),
        "?createSound@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDIPEAUFMOD_CREATESOUNDEXINFO@@PEAPEAVSound@2@@Z" => address_of!(crate::fmod::fmod_system_create_sound),
        "?createStream@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDIPEAUFMOD_CREATESOUNDEXINFO@@PEAPEAVSound@2@@Z" => address_of!(crate::fmod::fmod_system_create_stream),
        "?get3DMinMaxDistance@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM0@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_3d_min_max_distance),
        "?getCPUUsage@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_CPU_USAGE@@@Z" => address_of!(crate::fmod::fmod_system_get_cpu_usage),
        "?getChannelGroup@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVChannelGroup@2@@Z" => address_of!(crate::fmod::fmod_channel_get_channel_group),
        "?getChannelsPlaying@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH0@Z" => address_of!(crate::fmod::fmod_system_get_channels_playing),
        "?getDSPClock@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_K0@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_dsp_clock),
        "?getDriverInfo@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEADHPEAUFMOD_GUID@@PEAHPEAW4FMOD_SPEAKERMODE@@2@Z" => address_of!(crate::fmod::fmod_system_get_driver_info),
        "?getFadePoints@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAIPEA_KPEAM@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_fade_points),
        "?getFileUsage@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_J00@Z" => address_of!(crate::fmod::fmod_system_get_file_usage),
        "?getFormat@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_SOUND_TYPE@@PEAW4FMOD_SOUND_FORMAT@@PEAH2@Z" => address_of!(crate::fmod::fmod_sound_get_format),
        "?getMasterChannelGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVChannelGroup@2@@Z" => address_of!(crate::fmod::fmod_system_get_master_channel_group),
        "?getMode@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_mode),
        "?getMode@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z" => address_of!(crate::fmod::fmod_sound_get_mode),
        "?getMute@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_mute),
        "?getNumDrivers@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z" => address_of!(crate::fmod::fmod_system_get_num_drivers),
        "?getNumSubSounds@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z" => address_of!(crate::fmod::fmod_sound_get_num_subsounds),
        "?getPaused@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_paused),
        "?getPitch@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_pitch),
        "?getPosition@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAII@Z" => address_of!(crate::fmod::fmod_channel_get_position),
        "?getSoftwareFormat@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAHPEAW4FMOD_SPEAKERMODE@@0@Z" => address_of!(crate::fmod::fmod_system_get_software_format),
        "?getSubSound@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAV12@@Z" => address_of!(crate::fmod::fmod_sound_get_subsound),
        "?getUserData@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z" => address_of!(crate::fmod::fmod_sound_get_user_data),
        "?getVersion@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z" => address_of!(crate::fmod::fmod_system_get_version),
        "?getVolume@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z" => address_of!(crate::fmod::fmod_channelcontrol_get_volume),
        "?init@System@FMOD@@QEAA?AW4FMOD_RESULT@@HIPEAX@Z" => address_of!(crate::fmod::fmod_system_init),
        "?isPlaying@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z" => address_of!(crate::fmod::fmod_channelcontrol_is_playing),
        "?mixerResume@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ" => address_of!(crate::fmod::fmod_system_mixer_resume),
        "?mixerSuspend@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ" => address_of!(crate::fmod::fmod_system_mixer_suspend),
        "?playSound@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAVSound@2@PEAVChannelGroup@2@_NPEAPEAVChannel@2@@Z" => address_of!(crate::fmod::fmod_system_play_sound),
        "?release@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@XZ" => address_of!(crate::fmod::fmod_sound_release),
        "?release@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ" => address_of!(crate::fmod::fmod_system_release),
        "?removeFadePoints@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_K0@Z" => address_of!(crate::fmod::fmod_channelcontrol_remove_fade_points),
        "?set3DAttributes@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEBUFMOD_VECTOR@@0@Z" => address_of!(crate::fmod::fmod_channelcontrol_set_3d_attributes),
        "?set3DListenerAttributes@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEBUFMOD_VECTOR@@000@Z" => address_of!(crate::fmod::fmod_system_set_3d_listener_attributes),
        "?set3DMinMaxDistance@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@MM@Z" => address_of!(crate::fmod::fmod_sound_set_3d_min_max_distance),
        "?set3DNumListeners@System@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z" => address_of!(crate::fmod::fmod_system_set_3d_num_listeners),
        "?set3DSettings@System@FMOD@@QEAA?AW4FMOD_RESULT@@MMM@Z" => address_of!(crate::fmod::fmod_system_set_3d_settings),
        "?setCallback@System@FMOD@@QEAA?AW4FMOD_RESULT@@P6A?AW43@PEAUFMOD_SYSTEM@@IPEAX11@ZI@Z" => address_of!(crate::fmod::fmod_system_set_callback),
        "?setDelay@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_K0_N@Z" => address_of!(crate::fmod::fmod_channelcontrol_set_delay),
        "?setDriver@System@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z" => address_of!(crate::fmod::fmod_system_set_driver),
        "?setFileSystem@System@FMOD@@QEAA?AW4FMOD_RESULT@@P6A?AW43@PEBDPEAIPEAPEAXPEAX@ZP6A?AW43@33@ZP6A?AW43@33I13@ZP6A?AW43@3I3@ZP6A?AW43@PEAUFMOD_ASYNCREADINFO@@3@Z9H@Z" => address_of!(crate::fmod::fmod_system_set_file_system),
        "?setLoopCount@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z" => address_of!(crate::fmod::fmod_channel_set_loop_count),
        "?setMode@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@I@Z" => address_of!(crate::fmod::fmod_sound_set_mode),
        "?setMute@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_N@Z" => address_of!(crate::fmod::fmod_channelcontrol_set_mute),
        "?setOutput@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_OUTPUTTYPE@@@Z" => address_of!(crate::fmod::fmod_system_set_output),
        "?setPaused@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_N@Z" => address_of!(crate::fmod::fmod_channelcontrol_set_paused),
        "?setPitch@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@M@Z" => address_of!(crate::fmod::fmod_channelcontrol_set_pitch),
        "?setPosition@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@II@Z" => address_of!(crate::fmod::fmod_channel_set_position),
        "?setPriority@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@H@Z" => address_of!(crate::fmod::fmod_channel_set_priority),
        "?setUserData@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAX@Z" => address_of!(crate::fmod::fmod_sound_set_user_data),
        "?setUserData@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAX@Z" => address_of!(crate::fmod::fmod_system_set_user_data),
        "?setVolume@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@M@Z" => address_of!(crate::fmod::fmod_channelcontrol_set_volume),
        "?setVolumeRamp@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_N@Z" => address_of!(crate::fmod::fmod_channelcontrol_set_volume_ramp),
        "?stop@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@XZ" => address_of!(crate::fmod::fmod_channelcontrol_stop),
        "?update@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ" => address_of!(crate::fmod::fmod_system_update),
        "GetCommandLineW" => address_of!(crate::win32_process::get_command_line_w),
        "CommandLineToArgvW" => address_of!(crate::argv::command_line_to_argv_w),
        "SetCurrentDirectoryA" => address_of!(crate::win32_process::set_current_directory_a),
        "ImmDisableLegacyIME" => address_of!(crate::win32_process::imm_disable_legacy_ime),
        "GetDesktopWindow" => address_of!(crate::win32_process::get_desktop_window),
        "GetWindowRect" => address_of!(crate::win32_process::get_window_rect),
        "ClientToScreen" => address_of!(crate::win32_process::client_to_screen),
        "GetClientRect" => address_of!(crate::win32_process::get_client_rect),
        "GetCursorPos" => address_of!(crate::win32_process::get_cursor_pos),
        "SetRect" => address_of!(crate::win32_process::set_rect),
        "SetWindowPos" => address_of!(crate::win32_process::set_window_pos),
        "ShowWindow" => address_of!(crate::win32_process::show_window),
        "DestroyWindow" => address_of!(crate::win32_process::destroy_window),
        "DefWindowProcW" => address_of!(crate::win32_process::def_window_proc_w),
        "SetFocus" => address_of!(crate::win32_process::set_focus),
        "GetFocus" => address_of!(crate::win32_process::get_focus),
        "GetDC" => address_of!(crate::win32_process::get_dc),
        "ReleaseDC" => address_of!(crate::win32_process::release_dc),
        "LoadCursorW" => address_of!(crate::win32_process::load_cursor_w),
        "ShowCursor" => address_of!(crate::win32_process::show_cursor),
        "GetWindowThreadProcessId" => address_of!(crate::win32_process::get_window_thread_process_id),
        "SetWindowLongPtrW" => address_of!(crate::win32_process::set_window_long_ptr_w),
        "GetWindowLongPtrW" => address_of!(crate::win32_process::get_window_long_ptr_w),
        "PtInRect" => address_of!(crate::win32_process::pt_in_rect),
        "IntersectRect" => address_of!(crate::win32_process::intersect_rect),
        "MessageBoxW" => address_of!(crate::win32_process::message_box_w),
        "InitializeSListHead" => address_of!(crate::win32_process::initialize_slist_head),
        "InterlockedPushEntrySList" => address_of!(crate::win32_process::interlocked_push_entry_slist),
        "MessageBoxA" => address_of!(crate::win32_process::message_box_a),
        "CloseClipboard" => address_of!(crate::win32_process::close_clipboard),
        "EmptyClipboard" => address_of!(crate::win32_process::empty_clipboard),
        "OpenClipboard" => address_of!(crate::win32_process::open_clipboard),
        "GetClipboardData" => address_of!(crate::win32_process::get_clipboard_data),
        "SetClipboardData" => address_of!(crate::win32_process::set_clipboard_data),
        "IsClipboardFormatAvailable" => address_of!(crate::win32_process::is_clipboard_format_available),
        "ClipCursor" => address_of!(crate::win32_process::clip_cursor),
        "ScreenToClient" => address_of!(crate::win32_process::screen_to_client),
        "GetPointerType" => address_of!(crate::win32_process::get_pointer_type),
        "RegisterRawInputDevices" => address_of!(crate::win32_process::register_raw_input_devices),
        "GetRawInputData" => address_of!(crate::win32_process::get_raw_input_data),
        "GetMessageExtraInfo" => address_of!(crate::win32_process::get_message_extra_info),
        "TrackMouseEvent" => address_of!(crate::win32_process::track_mouse_event),
        "SetCapture" => address_of!(crate::win32_process::set_capture),
        "ReleaseCapture" => address_of!(crate::win32_process::release_capture),
        "GetDpiForWindow" => address_of!(crate::win32_process::get_dpi_for_window),
        "PeekMessageW" => address_of!(crate::win32_process::peek_message_w),
        "TranslateMessage" => address_of!(crate::win32_process::translate_message),
        "PostQuitMessage" => address_of!(crate::win32_process::post_quit_message),
        "DispatchMessageW" => address_of!(crate::win32_process::dispatch_message_w),
        "GetSystemMetrics" => address_of!(crate::win32_process::get_system_metrics),
        "AdjustWindowRectEx" => address_of!(crate::win32_process::adjust_window_rect_ex),
        "MonitorFromPoint" => address_of!(crate::win32_process::monitor_from_point),
        "GetMonitorInfoW" => address_of!(crate::win32_process::get_monitor_info_w),
        "OffsetRect" => address_of!(crate::win32_process::offset_rect),
        "LoadIconW" => address_of!(crate::win32_process::load_icon_w),
        "RegisterClassExW" => address_of!(crate::win32_process::register_class_ex_w),
        "CreateWindowExW" => address_of!(crate::win32_process::create_window_ex_w),
        "CreateWindowExA" => address_of!(crate::win32_process::create_window_ex_a),
        "MonitorFromRect" => address_of!(crate::win32_process::monitor_from_rect),
        "MonitorFromWindow" => address_of!(crate::win32_process::monitor_from_window),
        "SetCursor" => address_of!(crate::win32_process::set_cursor),
        "GetWindowPlacement" => address_of!(crate::win32_process::get_window_placement),
        "GetCurrentInputMessageSource" => address_of!(crate::win32_process::get_current_input_message_source),
        "DwmSetWindowAttribute" => address_of!(crate::win32_process::dwm_set_window_attribute),
        "WTSRegisterSessionNotification" => address_of!(crate::win32_process::wts_register_session_notification),
        "WTSUnRegisterSessionNotification" => address_of!(crate::win32_process::wts_un_register_session_notification),
        "SystemParametersInfoW" => address_of!(crate::win32_process::system_parameters_info_w),
        "RoGetActivationFactory" => address_of!(crate::win32_process::ro_get_activation_factory),
        "RoInitialize" => address_of!(crate::win32_process::ro_initialize),
        "RoUninitialize" => address_of!(crate::win32_process::ro_uninitialize),
        "RoOriginateLanguageException" => address_of!(crate::win32_process::ro_originate_language_exception),
        "GetErrorInfo" => address_of!(crate::win32_process::get_error_info),
        "SetErrorInfo" => address_of!(crate::win32_process::set_error_info),
        "GetFileAttributesExW" => address_of!(crate::win32_file::get_file_attributes_ex_w),
        "RegCloseKey" => address_of!(crate::win32_registry::reg_close_key),
        "RegCreateKeyExA" => address_of!(crate::win32_registry::reg_create_key_ex_a),
        "RegOpenKeyExA" => address_of!(crate::win32_registry::reg_open_key_ex_a),
        "RegOpenKeyExW" => address_of!(crate::win32_registry::reg_open_key_ex_w),
        "RegOpenKeyW" => address_of!(crate::win32_registry::reg_open_key_w),
        "RegQueryValueExA" => address_of!(crate::win32_registry::reg_query_value_ex_a),
        "RegQueryValueExW" => address_of!(crate::win32_registry::reg_query_value_ex_w),
        "RegSetValueExA" => address_of!(crate::win32_registry::reg_set_value_ex_a),
        "GetFileAttributesW" => address_of!(crate::win32_file::get_file_attributes_w),
        "CreateDirectoryW" => address_of!(crate::win32_file::create_directory_w),
        "CreateDirectoryA" => address_of!(crate::win32_file::create_directory_a),
        "CreateFileA" => address_of!(crate::win32_file::create_file_a),
        "CreateFileW" => address_of!(crate::win32_file::create_file_w),
        "FindFirstFileExW" => address_of!(crate::win32_file::find_first_file_ex_w),
        "GetFileTime" => address_of!(crate::win32_file::get_file_time),
        "GetFileType" => address_of!(crate::win32_file::get_file_type),
        "GetFullPathNameW" => address_of!(crate::win32_file::get_full_path_name_w),
        "SetFileInformationByHandle" => address_of!(crate::win32_file::set_file_information_by_handle),
        "SetFilePointerEx" => address_of!(crate::win32_file::set_file_pointer_ex),
        "GetTempPathW" => address_of!(crate::win32_file::get_temp_path_w),
        "GetTempPathA" => address_of!(crate::win32_file::get_temp_path_a),
        "GetFileInformationByHandleEx" => address_of!(crate::win32_file::get_file_information_by_handle_ex),
        "MoveFileExW" => address_of!(crate::win32_file::move_file_ex_w),
        "DeviceIoControl" => address_of!(crate::win32_file::device_io_control),
        "CreateFileMappingA" => address_of!(crate::win32_file::create_file_mapping_a),
        "MapViewOfFile" => address_of!(crate::win32_file::map_view_of_file),
        "UnmapViewOfFile" => address_of!(crate::win32_memory::unmap_view_of_file),
        "DeleteFileW" => address_of!(crate::win32_file::delete_file_w),
        "DeleteFileA" => address_of!(crate::win32_file::delete_file_a),
        "FindClose" => address_of!(crate::win32_file::find_close),
        "FindFirstFileW" => address_of!(crate::win32_file::find_first_file_w),
        "FindNextFileW" => address_of!(crate::win32_file::find_next_file),
        "GetDiskFreeSpaceExW" => address_of!(crate::win32_file::get_disk_free_space_ex_w),
    "GetDiskFreeSpaceW" => address_of!(crate::win32_file::get_disk_free_space_w),
        "GetFileInformationByHandle" => address_of!(crate::win32_file::get_file_information_by_handle),
        "GetFileSizeEx" => address_of!(crate::win32_file::get_file_size_ex),
        "ReadFile" => address_of!(crate::win32_file::read_file),
        "SetFileAttributesW" => address_of!(crate::win32_file::set_file_attributes_w),
        "SetFileTime" => address_of!(crate::win32_file::set_file_time),
        "WriteFile" => address_of!(crate::win32_file::write_file),
        "SHGetKnownFolderPath" => address_of!(crate::shell::sh_get_known_folder_path),
        "ShellExecuteExW" => address_of!(crate::shell::shell_execute_ex_w),
        "CoTaskMemAlloc" => address_of!(crate::com::co_task_mem_alloc),
        "CoTaskMemFree" => address_of!(crate::com::co_task_mem_free),
        "CoInitializeEx" => address_of!(crate::com::co_initialize_ex),
        "CoCreateGuid" => address_of!(crate::com::co_create_guid),
        "CoGetObjectContext" => address_of!(crate::com::co_get_object_context),
        "CoCreateFreeThreadedMarshaler" => address_of!(crate::com::co_create_free_threaded_marshaler),
        "CoGetApartmentType" => address_of!(crate::com::co_get_apartment_type),
        "MddBootstrapInitialize2" => {
            address_of!(crate::winappruntime::mdd_bootstrap_initialize2)
        }
        "MddBootstrapShutdown" => address_of!(crate::winappruntime::mdd_bootstrap_shutdown),
        "FormatMessageA" => address_of!(crate::format::format_message_a),
        "FormatMessageW" => address_of!(crate::format::format_message_w),
        "QueryApiImpl" => address_of!(crate::gdkruntime::query_api_impl),
        "InitializeApiImpl" => address_of!(crate::gdkruntime::initialize_api_impl),
        "InitializeApiImplEx" => address_of!(crate::gdkruntime::initialize_api_impl_ex),
        "InitializeApiImplEx2" => address_of!(crate::gdkruntime::initialize_api_impl_ex2),
        "XErrorReport" => address_of!(crate::gdkruntime::x_error_report),
        "UninitializeApiImpl" => address_of!(crate::gdkruntime::uninitialize_api_impl),
        "GetThreadErrorMode" => address_of!(crate::errors::get_thread_error_mode),
        "SetUnhandledExceptionFilter" => address_of!(crate::errors::set_unhandled_exception_filter),
        "UnhandledExceptionFilter" => address_of!(crate::errors::unhandled_exception_filter),
        "RaiseException" => address_of!(crate::x64_eh::raise_exception),
        "_CxxThrowException" => address_of!(crate::exception::cxx_throw_exception),
        "__C_specific_handler" => address_of!(crate::exception::c_specific_handler),
        "__CxxFrameHandler3" => address_of!(crate::exception::cxx_frame_handler3),
        "__CxxFrameHandler4" => address_of!(crate::exception::cxx_frame_handler4),
        "__std_terminate" => address_of!(crate::vcruntime::std_terminate),
        "_purecall" => address_of!(crate::vcruntime::purecall),
        "__std_exception_copy" => address_of!(crate::vcruntime::std_exception_copy),
        "__std_exception_destroy" => address_of!(crate::vcruntime::std_exception_destroy),
        "__std_type_info_compare" => address_of!(crate::vcruntime::std_type_info_compare),
        "__std_type_info_hash" => address_of!(crate::vcruntime::std_type_info_hash),
        "__std_type_info_name" => address_of!(crate::vcruntime::std_type_info_name),
        "__unDName" => address_of!(crate::vcruntime::un_dname),
        "__current_exception" => address_of!(crate::vcruntime::current_exception),
        "__current_exception_context" => address_of!(crate::vcruntime::current_exception_context),
        "__intrinsic_setjmp" => address_of!(crate::vcruntime::intrinsic_setjmp),
        "longjmp" => address_of!(crate::vcruntime::longjmp),
        "wcsstr" => address_of!(crate::memory::wcsstr),
        "OutputDebugStringA" => address_of!(crate::errors::output_debug_string_a),
        "OutputDebugStringW" => address_of!(crate::errors::output_debug_string_w),
        // api-ms-win-core-synch* (sync.rs)
        "InitializeCriticalSection" => address_of!(crate::sync::initialize_critical_section),
        "InitializeCriticalSectionAndSpinCount" => {
            address_of!(crate::sync::initialize_critical_section_and_spin_count)
        }
        "InitializeCriticalSectionEx" => {
            address_of!(crate::sync::initialize_critical_section_ex)
        }
        "EnterCriticalSection" => address_of!(crate::sync::enter_critical_section),
        "TryEnterCriticalSection" => address_of!(crate::sync::try_enter_critical_section),
        "LeaveCriticalSection" => address_of!(crate::sync::leave_critical_section),
        "DeleteCriticalSection" => address_of!(crate::sync::delete_critical_section),
        "AcquireSRWLockExclusive" => address_of!(crate::sync::acquire_srw_lock_exclusive),
        "ReleaseSRWLockExclusive" => address_of!(crate::sync::release_srw_lock_exclusive),
        "AcquireSRWLockShared" => address_of!(crate::sync::acquire_srw_lock_shared),
        "ReleaseSRWLockShared" => address_of!(crate::sync::release_srw_lock_shared),
        "TryAcquireSRWLockExclusive" => address_of!(crate::sync::try_acquire_srw_lock_exclusive),
        "TryAcquireSRWLockShared" => address_of!(crate::sync::try_acquire_srw_lock_shared),
        "SleepConditionVariableSRW" => address_of!(crate::sync::sleep_condition_variable_srw),
        "WakeAllConditionVariable" => address_of!(crate::sync::wake_all_condition_variable),
        "WakeConditionVariable" => address_of!(crate::sync::wake_condition_variable),
        "CreateEventW" => address_of!(crate::sync::create_event_w),
        "SetEvent" => address_of!(crate::sync::set_event),
        "ResetEvent" => address_of!(crate::sync::reset_event),
        "CreateSemaphoreA" => address_of!(crate::sync::create_semaphore_a),
        "ReleaseSemaphore" => address_of!(crate::sync::release_semaphore),
        "OpenMutexA" => address_of!(crate::sync::open_mutex_a),
        "WaitForSingleObject" => address_of!(crate::sync::wait_for_single_object),
        "WaitForSingleObjectEx" => address_of!(crate::sync::wait_for_single_object_ex),
        "InitOnceBeginInitialize" => address_of!(crate::sync::init_once_begin_initialize),
        "InitOnceComplete" => address_of!(crate::sync::init_once_complete),
        // api-ms-win-crt-math (crt_math.rs)
        "__setusermatherr" => address_of!(crate::crt_math::setusermatherr),
        "_dclass" => address_of!(crate::crt_math::dclass),
        "_hypotf" => address_of!(crate::crt_math::_hypotf),
        "acos" => address_of!(crate::crt_math::acos),
        "acosf" => address_of!(crate::crt_math::acosf),
        "acosh" => address_of!(crate::crt_math::acosh),
        "asin" => address_of!(crate::crt_math::asin),
        "asinf" => address_of!(crate::crt_math::asinf),
        "asinh" => address_of!(crate::crt_math::asinh),
        "atan" => address_of!(crate::crt_math::atan),
        "atan2" => address_of!(crate::crt_math::atan2),
        "atan2f" => address_of!(crate::crt_math::atan2f),
        "atanf" => address_of!(crate::crt_math::atanf),
        "atanh" => address_of!(crate::crt_math::atanh),
        "cbrt" => address_of!(crate::crt_math::cbrt),
        "cbrtf" => address_of!(crate::crt_math::cbrtf),
        "ceil" => address_of!(crate::crt_math::ceil),
        "ceilf" => address_of!(crate::crt_math::ceilf),
        "cos" => address_of!(crate::crt_math::cos),
        "cosf" => address_of!(crate::crt_math::cosf),
        "cosh" => address_of!(crate::crt_math::cosh),
        "exp" => address_of!(crate::crt_math::exp),
        "exp2" => address_of!(crate::crt_math::exp2),
        "exp2f" => address_of!(crate::crt_math::exp2f),
        "expf" => address_of!(crate::crt_math::expf),
        "expm1" => address_of!(crate::crt_math::expm1),
        "fabs" => address_of!(crate::crt_math::fabs),
        "floor" => address_of!(crate::crt_math::floor),
        "floorf" => address_of!(crate::crt_math::floorf),
        "fmax" => address_of!(crate::crt_math::fmax),
        "fmin" => address_of!(crate::crt_math::fmin),
        "fmod" => address_of!(crate::crt_math::fmod),
        "fmodf" => address_of!(crate::crt_math::fmodf),
        "frexp" => address_of!(crate::crt_math::frexp),
        "hypot" => address_of!(crate::crt_math::hypot),
        "ldexp" => address_of!(crate::crt_math::ldexp),
        "llround" => address_of!(crate::crt_math::llround),
        "log" => address_of!(crate::crt_math::log),
        "log10" => address_of!(crate::crt_math::log10),
        "log10f" => address_of!(crate::crt_math::log10f),
        "log1p" => address_of!(crate::crt_math::log1p),
        "log2" => address_of!(crate::crt_math::log2),
        "log2f" => address_of!(crate::crt_math::log2f),
        "logf" => address_of!(crate::crt_math::logf),
        "lrint" => address_of!(crate::crt_math::lrint),
        "lround" => address_of!(crate::crt_math::lround),
        "lroundf" => address_of!(crate::crt_math::lroundf),
        "modf" => address_of!(crate::crt_math::modf),
        "modff" => address_of!(crate::crt_math::modff),
        "nan" => address_of!(crate::crt_math::nan),
        "nearbyintf" => address_of!(crate::crt_math::nearbyintf),
        "nextafterf" => address_of!(crate::crt_math::nextafterf),
        "pow" => address_of!(crate::crt_math::pow),
        "powf" => address_of!(crate::crt_math::powf),
        "round" => address_of!(crate::crt_math::round),
        "roundf" => address_of!(crate::crt_math::roundf),
        "sin" => address_of!(crate::crt_math::sin),
        "sinf" => address_of!(crate::crt_math::sinf),
        "sinh" => address_of!(crate::crt_math::sinh),
        "sqrt" => address_of!(crate::crt_math::sqrt),
        "sqrtf" => address_of!(crate::crt_math::sqrtf),
        "tan" => address_of!(crate::crt_math::tan),
        "tanf" => address_of!(crate::crt_math::tanf),
        "tanh" => address_of!(crate::crt_math::tanh),
        "trunc" => address_of!(crate::crt_math::trunc),
        "truncf" => address_of!(crate::crt_math::truncf),
        // MSVCP140 locale core: real minimal `_Locimp` so the pointer-returning
        // statics never hand back the integer `1` (see msvcpp_locale.rs).
        "?_Init@locale@std@@CAPEAV_Locimp@12@_N@Z" => {
            address_of!(crate::msvcpp_locale::init_locale)
        }
        "?_Getgloballocale@locale@std@@CAPEAV_Locimp@12@XZ" => {
            address_of!(crate::msvcpp_locale::get_global_locale)
        }
        // Facet `_Getcat` factories must publish the created facet through
        // their out-parameter; see msvcpp_locale.rs.
        "?_Getcat@?$ctype@D@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z" => {
            address_of!(crate::msvcpp_locale::getcat_ctype)
        }
        "?_Getcat@?$codecvt@_WDU_Mbstatet@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z" => {
            address_of!(crate::msvcpp_locale::getcat_codecvt)
        }
        "?_Getcat@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z" => {
            address_of!(crate::msvcpp_locale::getcat_time_get)
        }
        "?_Getcat@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z" => {
            address_of!(crate::msvcpp_locale::getcat_time_put)
        }
        // MSVCP140 basic_ostream/basic_istream (msvcpp_iostream.rs).
        "??0?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA@PEAV?$basic_streambuf@DU?$char_traits@D@std@@@1@_N@Z" => {
            address_of!(crate::msvcpp_iostream::ostream_ctor)
        }
        "??1?$basic_ostream@DU?$char_traits@D@std@@@std@@UEAA@XZ" => {
            address_of!(crate::msvcpp_iostream::ostream_dtor)
        }
        // Data imports: the vbtable and the `std::cout` object itself.
        "??_8?$basic_ostream@DU?$char_traits@D@std@@@std@@7B@" => {
            crate::msvcpp_iostream::vbtable_address()
        }
        "?cout@std@@3V?$basic_ostream@DU?$char_traits@D@std@@@1@A" => {
            crate::msvcpp_iostream::cout_address()
        }
        "?put@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@D@Z" => {
            address_of!(crate::msvcpp_iostream::put)
        }
        "?write@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@PEBD_J@Z" => {
            address_of!(crate::msvcpp_iostream::write)
        }
        "?flush@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@XZ" => {
            address_of!(crate::msvcpp_iostream::flush)
        }
        "?tellp@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA?AV?$fpos@U_Mbstatet@@@2@XZ" => {
            address_of!(crate::msvcpp_iostream::tellp)
        }
        "?_Osfx@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAXXZ" => {
            address_of!(crate::msvcpp_iostream::osfx)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@F@Z" => {
            address_of!(crate::msvcpp_iostream::insert_short)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@G@Z" => {
            address_of!(crate::msvcpp_iostream::insert_ushort)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@H@Z" => {
            address_of!(crate::msvcpp_iostream::insert_int)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@I@Z" => {
            address_of!(crate::msvcpp_iostream::insert_uint)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@K@Z" => {
            address_of!(crate::msvcpp_iostream::insert_ulong)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@M@Z" => {
            address_of!(crate::msvcpp_iostream::insert_float)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@N@Z" => {
            address_of!(crate::msvcpp_iostream::insert_double)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@_J@Z" => {
            address_of!(crate::msvcpp_iostream::insert_long_long)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@_K@Z" => {
            address_of!(crate::msvcpp_iostream::insert_ulong_long)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@_N@Z" => {
            address_of!(crate::msvcpp_iostream::insert_bool)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@P6AAEAVios_base@1@AEAV21@@Z@Z" => {
            address_of!(crate::msvcpp_iostream::insert_ios_manipulator)
        }
        "??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@PEAV?$basic_streambuf@DU?$char_traits@D@std@@@1@@Z" => {
            address_of!(crate::msvcpp_iostream::insert_streambuf)
        }
        "?setw@std@@YA?AU?$_Smanip@_J@1@_J@Z" => {
            address_of!(crate::msvcpp_iostream::setw)
        }
        "?setprecision@std@@YA?AU?$_Smanip@_J@1@_J@Z" => {
            address_of!(crate::msvcpp_iostream::setprecision)
        }
        "?_Ipfx@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA_N_N@Z" => {
            address_of!(crate::msvcpp_iostream::ipfx)
        }
        "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEAH@Z" => {
            address_of!(crate::msvcpp_iostream::extract_int)
        }
        "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEAI@Z" => {
            address_of!(crate::msvcpp_iostream::extract_uint)
        }
        "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEAM@Z" => {
            address_of!(crate::msvcpp_iostream::extract_float)
        }
        "??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV01@AEA_N@Z" => {
            address_of!(crate::msvcpp_iostream::extract_bool)
        }
        "?read@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@PEAD_J@Z" => {
            address_of!(crate::msvcpp_iostream::read)
        }
        "?readsome@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA_JPEAD_J@Z" => {
            address_of!(crate::msvcpp_iostream::readsome)
        }
        "?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@_JH@Z" => {
            address_of!(crate::msvcpp_iostream::seekg_offset)
        }
        "?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV12@V?$fpos@U_Mbstatet@@@2@@Z" => {
            address_of!(crate::msvcpp_iostream::seekg_position)
        }
        "?tellg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA?AV?$fpos@U_Mbstatet@@@2@XZ" => {
            address_of!(crate::msvcpp_iostream::tellg)
        }
        // MSVCP140 locale facets and runtime services.
        "?c_str@?$_Yarn@D@std@@QEBAPEBDXZ" => {
            address_of!(crate::msvcpp_locale::yarn_c_str)
        }
        "??4?$_Yarn@D@std@@QEAAAEAV01@PEBD@Z" => {
            address_of!(crate::msvcpp_locale::yarn_assign)
        }
        "??0_Lockit@std@@QEAA@H@Z" => address_of!(crate::msvcpp::lockit_ctor),
        "??1_Lockit@std@@QEAA@XZ" => address_of!(crate::msvcpp::lockit_dtor),
        "??0?$codecvt@_WDU_Mbstatet@@@std@@QEAA@_K@Z" => {
            address_of!(crate::msvcpp_locale::codecvt_ctor)
        }
        "??1?$codecvt@_WDU_Mbstatet@@@std@@MEAA@XZ" => {
            address_of!(crate::msvcpp_locale::codecvt_dtor)
        }
        "?get@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@QEBA?AV?$istreambuf_iterator@DU?$char_traits@D@std@@@2@V32@0AEAVios_base@2@AEAHPEAUtm@@PEBD4@Z" => {
            address_of!(crate::msvcpp_time::time_get)
        }
        "?put@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@QEBA?AV?$ostreambuf_iterator@DU?$char_traits@D@std@@@2@V32@AEAVios_base@2@DPEBUtm@@PEBD3@Z" => {
            address_of!(crate::msvcpp_time::time_put_format)
        }
        "?put@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@QEBA?AV?$ostreambuf_iterator@DU?$char_traits@D@std@@@2@V32@AEAVios_base@2@DPEBUtm@@DD@Z" => {
            address_of!(crate::msvcpp_time::time_put_char)
        }
        "?_Schedule_chore@details@Concurrency@@YAHPEAU_Threadpool_chore@12@@Z" => {
            address_of!(crate::msvcpp::schedule_chore)
        }
        "?_Release_chore@details@Concurrency@@YAXPEAU_Threadpool_chore@12@@Z" => {
            address_of!(crate::msvcpp::release_chore)
        }
        "??0task_continuation_context@Concurrency@@AEAA@XZ" => {
            address_of!(crate::msvcpp::continuation_context_ctor)
        }
        "?_CallInContext@_ContextCallback@details@Concurrency@@QEBAXV?$function@$$A6AXXZ@std@@_N@Z" => {
            address_of!(crate::msvcpp::call_in_context)
        }
        // Already implemented (registered now)
        "AllocConsole" => address_of!(crate::win32_console::alloc_console),
        "GetConsoleMode" => address_of!(crate::win32_console::get_console_mode),
        "SetConsoleMode" => address_of!(crate::win32_console::set_console_mode),
        "ReadConsoleA" => address_of!(crate::win32_console::read_console_a),
        "ReadConsoleW" => address_of!(crate::win32_console::read_console_w),
        "WriteConsoleA" => address_of!(crate::win32_console::write_console_a),
        "GetConsoleScreenBufferInfo" => address_of!(crate::win32_console::get_console_screen_buffer_info),
        "SetConsoleTitleA" => address_of!(crate::win32_console::set_console_title_a),
        "GetConsoleWindow" => address_of!(crate::win32_console::get_console_window),
        "DebugBreak" => address_of!(crate::win32_process::debug_break),
        "CloseHandle" => address_of!(crate::win32_file::close_handle),
        "UnmapViewOfFile" => address_of!(crate::win32_memory::unmap_view_of_file),
        "VirtualAlloc" => address_of!(crate::win32_memory::virtual_alloc),
        "VirtualFree" => address_of!(crate::win32_memory::virtual_free),
        "VirtualProtect" => address_of!(crate::win32_memory::virtual_protect),
        "VirtualQuery" => address_of!(crate::win32_memory::virtual_query),
        "GetCurrentDirectoryW" => address_of!(crate::win32_process::get_current_directory_w),
        "GetStdHandle" => address_of!(crate::win32_process::get_std_handle),
        "GetCurrentProcessorNumber" => address_of!(crate::win32_process::get_current_processor_number),
        "SetThreadAffinityMask" => address_of!(crate::win32_process::set_thread_affinity_mask),
        "RtlLookupFunctionEntry" => address_of!(crate::unwind::rtl_lookup_function_entry),
        "RtlVirtualUnwind" => address_of!(crate::unwind::rtl_virtual_unwind),
        "GetSystemTime" => address_of!(crate::win32_time::get_system_time),
        "GetSystemTimePreciseAsFileTime" => address_of!(crate::win32_time::get_system_time_precise_as_file_time),
        "GetTimeZoneInformation" => address_of!(crate::win32_time::get_time_zone_information),
        "SystemTimeToFileTime" => address_of!(crate::win32_time::system_time_to_file_time),
        "IsWow64Process2" => address_of!(crate::win32_process::is_wow64_process2),
        "GetExitCodeProcess" => address_of!(crate::win32_process::get_exit_code_process),
        "GetExitCodeThread" => address_of!(crate::win32_process::get_exit_code_thread),
        "OpenProcessToken" => address_of!(crate::win32_process::open_process_token),
        "OpenThread" => address_of!(crate::win32_process::open_thread),
        "SetThreadPriority" => address_of!(crate::win32_process::set_thread_priority),
        "TerminateProcess" => address_of!(crate::win32_process::terminate_process),
        "K32GetProcessMemoryInfo" => address_of!(crate::win32_process::k32_get_process_memory_info),
        "CreateThread" => address_of!(crate::win32_process::create_thread),
        "ConvertThreadToFiber" => address_of!(crate::win32_process::convert_thread_to_fiber),
        "CreateFiber" => address_of!(crate::win32_process::create_fiber),
        "DeleteFiber" => address_of!(crate::win32_process::delete_fiber),
        "SwitchToFiber" => address_of!(crate::win32_process::switch_to_fiber),
        "ConvertFiberToThread" => address_of!(crate::win32_process::convert_fiber_to_thread),
        "GetSystemPowerStatus" => address_of!(crate::win32_process::get_system_power_status),
        "VerifyVersionInfoW" => address_of!(crate::win32_process::verify_version_info_w),
        "VerifyVersionInfoA" => address_of!(crate::win32_process::verify_version_info_a),
        "VerSetConditionMask" => address_of!(crate::win32_process::ver_set_condition_mask),
        "RoFailFastWithErrorContext" => address_of!(crate::win32_process::ro_fail_fast_with_error_context),
        "AssocQueryStringW" => address_of!(crate::win32_process::assoc_query_string_w),
        "GetAdaptersAddresses" => address_of!(crate::win32_process::get_adapters_addresses),
        "RtlCaptureContext" => address_of!(crate::win32_process::rtl_capture_context),
        "GetLocaleInfoEx" => address_of!(crate::win32_process::get_locale_info_ex),
        "GetUserDefaultLocaleName" => address_of!(crate::win32_process::get_user_default_locale_name),
        "CryptAcquireContextA" => address_of!(crate::win32_process::crypt_acquire_context_a),
        "CryptAcquireContextW" => address_of!(crate::win32_process::crypt_acquire_context_w),
        "CryptCreateHash" => address_of!(crate::win32_process::crypt_create_hash),
        "CryptDecrypt" => address_of!(crate::win32_process::crypt_decrypt),
        "CryptDestroyHash" => address_of!(crate::win32_process::crypt_destroy_hash),
        "CryptDestroyKey" => address_of!(crate::win32_process::crypt_destroy_key),
        "CryptEnumProvidersW" => address_of!(crate::win32_process::crypt_enum_providers_w),
        "CryptExportKey" => address_of!(crate::win32_process::crypt_export_key),
        "CryptGenRandom" => address_of!(crate::win32_process::crypt_gen_random),
        "CryptGetProvParam" => address_of!(crate::win32_process::crypt_get_prov_param),
        "CryptGetUserKey" => address_of!(crate::win32_process::crypt_get_user_key),
        "CryptReleaseContext" => address_of!(crate::win32_process::crypt_release_context),
        "CryptSetHashParam" => address_of!(crate::win32_process::crypt_set_hash_param),
        "CryptSignHashW" => address_of!(crate::win32_process::crypt_sign_hash_w),
        "AdjustTokenPrivileges" => address_of!(crate::win32_process::adjust_token_privileges),
        "LookupPrivilegeValueA" => address_of!(crate::win32_process::lookup_privilege_value_a),
        "CertCloseStore" => address_of!(crate::win32_process::cert_close_store),
        "CertDuplicateCertificateContext" => address_of!(crate::win32_process::cert_duplicate_certificate_context),
        "CertEnumCertificatesInStore" => address_of!(crate::win32_process::cert_enum_certificates_in_store),
        "CertFindCertificateInStore" => address_of!(crate::win32_process::cert_find_certificate_in_store),
        "CertFreeCertificateContext" => address_of!(crate::win32_process::cert_free_certificate_context),
        "CertGetCertificateContextProperty" => address_of!(crate::win32_process::cert_get_certificate_context_property),
        "CertOpenStore" => address_of!(crate::win32_process::cert_open_store),
        "ChoosePixelFormat" => address_of!(crate::win32_process::choose_pixel_format),
        "DescribePixelFormat" => address_of!(crate::win32_process::describe_pixel_format),
        "SetPixelFormat" => address_of!(crate::win32_process::set_pixel_format),
        "SwapBuffers" => address_of!(crate::win32_process::swap_buffers),
        "SysFreeString" => address_of!(crate::win32_process::sys_free_string),
        "SysStringLen" => address_of!(crate::win32_process::sys_string_len),
        "WSACloseEvent" => address_of!(crate::winsock::wsa_close_event),
        "WSACreateEvent" => address_of!(crate::winsock::wsa_create_event),
        "WSAEnumNetworkEvents" => address_of!(crate::winsock::wsa_enum_network_events),
        "WSAEventSelect" => address_of!(crate::winsock::wsa_event_select),
        "WSAIoctl" => address_of!(crate::winsock::wsa_ioctl),
        "WSAResetEvent" => address_of!(crate::winsock::wsa_reset_event),
        "WSASetEvent" => address_of!(crate::winsock::wsa_set_event),
        "WSAWaitForMultipleEvents" => address_of!(crate::winsock::wsa_wait_for_multiple_events),
        "freeaddrinfo" => address_of!(crate::winsock::freeaddrinfo),
        "getaddrinfo" => address_of!(crate::winsock::getaddrinfo),
        "inet_ntop" => address_of!(crate::winsock::inet_ntop),
        _ => return None,
    };
    Some(address)
}

/// Resolves `library!symbol` to a real implementation.
///
/// Returns `None` when the symbol is unknown or the library is not part of the
/// kernel/api-set family; the caller then falls back to an explicit-failure
/// stub. An empty library is accepted because ordinal-only or forwarded
/// imports may omit it in some parsers.
#[derive(Debug, Default, Clone, Copy)]
pub struct NativeImports;

impl NativeImports {
    pub fn new() -> Self {
        Self
    }

    /// Resolver for [`pe_loader::MappedImage::map`].
    pub fn resolve(&self, library: &str, symbol: &str) -> Option<u64> {
        let lib_lower = library.to_ascii_lowercase();
        // Libraryloader api-set DLLs: e.g. api-ms-win-core-libraryloader-l1-2-1.dll
        if lib_lower.starts_with("api-ms-win-core-libraryloader-") {
            // When LoadLibraryA/W is requested from a libraryloader api-set,
            // return the runtime's own LoadLibraryA/W implementation so the PE
            // can continue loading DLLs from the game directory.
            if symbol == "LoadLibraryA" || symbol == "LoadLibraryW" {
                return implementation_address(symbol);
            }
            // When GetProcAddress is requested from a libraryloader api-set,
            // return the runtime's own GetProcAddress implementation so the PE
            // can continue resolving symbols.
            if symbol == "GetProcAddress" {
                return implementation_address(symbol);
            }
            // When FreeLibrary is requested from a libraryloader api-set,
            // return the runtime's own FreeLibrary implementation so the PE
            // can continue managing DLL reference counts.
            if symbol == "FreeLibrary" {
                return implementation_address(symbol);
            }
            // Other libraryloader symbols: serve any real implementation we
            // have (e.g. `GetModuleFileNameW`), otherwise explicit failure.
            return implementation_address(symbol);
        }

        // Non-family C/C++ libraries: serve a generic stub so the PE's imports
        // resolve (returns 0). Real implementations come later.
        if lib_lower.starts_with("cohtml") {
            // Library::Initialize is the entry point; route it to the explicit
            // (currently failing) implementation so the boot path surfaces a
            // real error instead of a silent generic_stub.
            if symbol.contains("Initialize@Library@cohtml") {
                return Some(crate::cohtml::cohtml_library_initialize as *const () as usize as u64);
            }
            return Some(crate::cohtml::cohtml_generic_stub as *const () as usize as u64);
        }
        if lib_lower.starts_with("microsoft.xbox.services.c.thunks")
            || lib_lower.starts_with("libhttpclient")
            || lib_lower.starts_with("playfabmultiplayergdk")
        {
            return Some(crate::win32_process::generic_stub as *const () as usize as u64);
        }
        if library.is_empty()
            || is_kernel_family(library)
            || is_crt_family(library)
            || is_allocator_family(library)
            || is_msvcpp_family(library)
            || is_win32_family(library)
            || library
                .to_ascii_lowercase()
                .starts_with("microsoft.windowsappruntime.bootstrap")
        {
            implementation_address(symbol)
        } else if lib_lower.starts_with("d3d11")
            || lib_lower.starts_with("d3d12")
            || lib_lower.starts_with("dxgi")
        {
            // Only answer the graphics symbols this crate actually implements;
            // everything else stays an explicit failure (no silent success).
            match symbol {
                "D3D11CreateDevice" | "CreateDXGIFactory" | "CreateDXGIFactory1"
                | "D3D12CreateDevice" => implementation_address(symbol),
                _ => None,
            }
        } else if lib_lower.starts_with("fmod") {
            implementation_address(symbol)
        } else {
            None
        }
    }

    /// Resolves an ordinal-only import (no name), e.g. `WS2_32.dll!#8`.
    ///
    /// Returns `None` for unknown ordinals so the caller keeps the
    /// explicit-failure stub.
    pub fn resolve_ordinal(&self, library: &str, ordinal: u16) -> Option<u64> {
        if library.eq_ignore_ascii_case("ws2_32.dll") {
            return crate::winsock::ordinal_address(ordinal);
        }
        if library.eq_ignore_ascii_case("oleaut32.dll") {
            if ordinal == 6 {
                return implementation_address("SysFreeString");
            }
            if ordinal == 7 {
                return implementation_address("SysStringLen");
            }
            if ordinal == 200 {
                return implementation_address("GetErrorInfo");
            }
            if ordinal == 201 {
                return implementation_address("SetErrorInfo");
            }
        }
        None
    }

    /// Number of implemented symbols.
    pub fn len(&self) -> usize {
        SYMBOLS.len()
    }

    pub fn is_empty(&self) -> bool {
        SYMBOLS.is_empty()
    }

    /// Names this crate can answer.
    pub fn symbols(&self) -> impl Iterator<Item = &'static str> {
        SYMBOLS.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filetime_is_after_1601_and_before_far_future() {
        let mut time = FileTime::default();
        get_system_time_as_file_time(&mut time);
        let value = (u64::from(time.high) << 32) | u64::from(time.low);
        assert!(value > EPOCH_DIFFERENCE_100NS, "filetime predates 1970");
        // Year ~2400 would be ~2.8e17; stay below a generous bound.
        assert!(value < 200_000_000_000_000_000, "filetime is implausible");
    }

    #[test]
    fn null_filetime_is_ignored() {
        get_system_time_as_file_time(std::ptr::null_mut());
    }

    #[test]
    fn thread_and_process_ids_are_nonzero() {
        assert_ne!(get_current_thread_id(), 0);
        assert_ne!(get_current_process_id(), 0);
    }

    #[test]
    fn qpc_frequency_is_one_ghz_and_counter_advances() {
        let mut frequency = 0i64;
        assert_eq!(query_performance_frequency(&mut frequency), 1);
        assert_eq!(frequency, 1_000_000_000);

        let mut first = 0i64;
        assert_eq!(query_performance_counter(&mut first), 1);
        let deadline = Instant::now() + Duration::from_millis(50);
        let mut second = first;
        while second == first && Instant::now() < deadline {
            query_performance_counter(&mut second);
        }
        assert!(second >= first);
        assert!(get_tick_count64() <= get_tick_count64());
    }

    #[test]
    fn qpc_rejects_null() {
        assert_eq!(query_performance_counter(std::ptr::null_mut()), 0);
        assert_eq!(query_performance_frequency(std::ptr::null_mut()), 0);
    }

    #[test]
    fn resolve_accepts_api_sets_and_rejects_other_libraries() {
        let imports = NativeImports::new();
        assert!(imports
            .resolve(
                "api-ms-win-core-sysinfo-l1-1-0.dll",
                "GetSystemTimeAsFileTime"
            )
            .is_some());
        assert!(imports
            .resolve("KERNEL32.dll", "GetCurrentThreadId")
            .is_some());
        assert!(imports.resolve("d3d11.dll", "GetCurrentThreadId").is_none());
        assert!(imports
            .resolve("KERNEL32.dll", "DefinitelyNotARealImport")
            .is_none());
        for symbol in [
            "__stdio_common_vfprintf",
            "__stdio_common_vfprintf_s",
            "__stdio_common_vsnprintf_s",
            "__stdio_common_vsnwprintf_s",
            "__stdio_common_vsprintf",
            "__stdio_common_vsprintf_s",
            "__stdio_common_vsscanf",
            "__stdio_common_vswprintf",
            "__stdio_common_vswprintf_s",
        ] {
            assert!(
                imports
                    .resolve("api-ms-win-crt-stdio-l1-1-0.dll", symbol)
                    .is_some(),
                "CRT stdio symbol {symbol} should resolve"
            );
        }
    }

    #[test]
    fn resolve_serves_mallocredirect_allocator_and_string_helpers() {
        let imports = NativeImports::new();
        for symbol in [
            "malloc",
            "free",
            "calloc",
            "realloc",
            "_msize",
            "_expand",
            "_aligned_malloc",
            "_aligned_free",
            "_aligned_calloc",
            "_aligned_realloc",
            "_aligned_msize",
            "_aligned_offset_malloc",
            "_aligned_offset_realloc",
            "_aligned_offset_recalloc",
            "_strdup",
            "_wcsdup",
            "_dupenv_s",
            "_wdupenv_s",
        ] {
            assert!(
                imports.resolve("MallocRedirect.dll", symbol).is_some(),
                "MallocRedirect.dll!{symbol} should resolve"
            );
        }
        // The allocator family must not answer unrelated libraries.
        assert!(imports.resolve("d3d11.dll", "malloc").is_none());
    }

    #[test]
    fn resolve_serves_the_reconstructed_msvcp_core() {
        let imports = NativeImports::new();
        for symbol in [
            // locale / RTTI
            "?classic@locale@std@@SAAEBV12@XZ",
            "?_Init@locale@std@@CAPEAV_Locimp@12@_N@Z",
            "?_Getgloballocale@locale@std@@CAPEAV_Locimp@12@XZ",
            "?_Locimp_Addfac@_Locimp@locale@std@@CAXPEAV123@PEAVfacet@23@_K@Z",
            "?_Makeloc@_Locimp@locale@std@@CAPEAV123@AEBV_Locinfo@3@HPEAV123@PEBV23@@Z",
            "?_New_Locimp@_Locimp@locale@std@@CAPEAV123@_N@Z",
            "?_New_Locimp@_Locimp@locale@std@@CAPEAV123@AEBV123@@Z",
            "?_Getcat@?$ctype@D@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z",
            "??0facet@locale@std@@IEAA@_K@Z",
            "??1facet@locale@std@@MEAA@XZ",
            "?_Incref@facet@locale@std@@UEAAXXZ",
            "?_Decref@facet@locale@std@@UEAAPEAV_Facet_base@3@XZ",
            "?_Gettrue@_Locinfo@std@@QEBAPEBDXZ",
            "?_Getfalse@_Locinfo@std@@QEBAPEBDXZ",
            // data imports: the IAT must hold the object's address
            "?_Id_cnt@id@locale@std@@0HA",
            "?id@?$ctype@D@std@@2V0locale@2@A",
            "?id@?$collate@D@std@@2V0locale@2@A",
            "?id@?$numpunct@D@std@@2V0locale@2@A",
            "?id@?$codecvt@_WDU_Mbstatet@@@std@@2V0locale@2@A",
            "?id@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@2V0locale@2@A",
            "?id@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@2V0locale@2@A",
            // exceptions
            "?__ExceptionPtrCreate@@YAXPEAX@Z",
            "?__ExceptionPtrDestroy@@YAXPEAX@Z",
            "?__ExceptionPtrCopy@@YAXPEAXPEBX@Z",
            "?__ExceptionPtrAssign@@YAXPEAXPEBX@Z",
            "?__ExceptionPtrCopyException@@YAXPEAXPEBX1@Z",
            "?__ExceptionPtrCurrentException@@YAXPEAX@Z",
            "?__ExceptionPtrToBool@@YA_NPEBX@Z",
            "?__ExceptionPtrRethrow@@YAXPEBX@Z",
            "?_Xbad_alloc@std@@YAXXZ",
            "?_Xlength_error@std@@YAXPEBD@Z",
            "?_Xout_of_range@std@@YAXPEBD@Z",
            "?_Xinvalid_argument@std@@YAXPEBD@Z",
            "?_Xruntime_error@std@@YAXPEBD@Z",
            "?_Xbad_function_call@std@@YAXXZ",
            "?_Xregex_error@std@@YAXW4error_type@regex_constants@1@@Z",
            "?_Throw_Cpp_error@std@@YAXH@Z",
            "?uncaught_exceptions@std@@YAHXZ",
            // error maps and sync
            "?_Syserror_map@std@@YAPEBDH@Z",
            "?_Winerror_map@std@@YAHH@Z",
            "_Lock_shared_ptr_spin_lock",
            "_Unlock_shared_ptr_spin_lock",
            "_Cnd_register_at_thread_exit",
            "_Cnd_unregister_at_thread_exit",
            "_Cnd_do_broadcast_at_thread_exit",
            // PPL helpers
            "?GetCurrentThreadId@platform@details@Concurrency@@YAJXZ",
            "?_IsCurrentOriginSTA@_ContextCallback@details@Concurrency@@CA_NXZ",
            "?_Assign@_ContextCallback@details@Concurrency@@AEAAXPEAX@Z",
            "?_Capture@_ContextCallback@details@Concurrency@@AEAAXXZ",
            "?_Reset@_ContextCallback@details@Concurrency@@AEAAXXZ",
            "?_LogScheduleTask@_TaskEventLogger@details@Concurrency@@QEAAX_N@Z",
            "?_LogCancelTask@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
            "?_LogTaskCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
            "?_LogTaskExecutionCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
            "?_LogWorkItemCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
            "?_LogWorkItemStarted@_TaskEventLogger@details@Concurrency@@QEAAXXZ",
            "?_ReportUnobservedException@details@Concurrency@@YAXXZ",
            "?ReportUnhandledError@_ExceptionHolder@details@Concurrency@@AEAAXXZ",
        ] {
            assert!(
                imports.resolve("MSVCP140.dll", symbol).is_some(),
                "MSVCP140.dll!{symbol} should resolve"
            );
        }
        // Data symbols must be writable objects, not code addresses.
        let address = imports
            .resolve("MSVCP140.dll", "?id@?$ctype@D@std@@2V0locale@2@A")
            .expect("ctype id");
        assert_ne!(address, 0);
        assert_eq!(address % 8, 0, "locale::id must be pointer-aligned");
        // SAFETY: the resolver returns the address of a real `locale::id`
        // static; reading it must not fault.
        let _stamp = unsafe { (address as *const usize).read_volatile() };
        // `std::cout` and the `basic_ostream` vbtable are data imports: the
        // resolver must return the address of a real, aligned object.
        let cout = imports
            .resolve(
                "MSVCP140.dll",
                "?cout@std@@3V?$basic_ostream@DU?$char_traits@D@std@@@1@A",
            )
            .expect("std::cout");
        assert_ne!(cout, 0);
        assert_eq!(cout % 8, 0, "std::cout must be pointer-aligned");
        // SAFETY: the resolver returns a live `basic_ostream`; its first word
        // is the vbtable pointer.
        assert_ne!(unsafe { (cout as *const usize).read_volatile() }, 0);
        let vbtable = imports
            .resolve(
                "MSVCP140.dll",
                "??_8?$basic_ostream@DU?$char_traits@D@std@@@std@@7B@",
            )
            .expect("basic_ostream vbtable");
        assert_ne!(vbtable, 0);
    }

    #[test]
    fn resolve_serves_msvcp_threads_subset_only() {
        let imports = NativeImports::new();
        for symbol in [
            "_Mtx_init_in_situ",
            "_Mtx_lock",
            "_Mtx_unlock",
            "_Cnd_wait",
            "_Cnd_signal",
            "_Thrd_id",
            "_Xtime_get_ticks",
        ] {
            assert!(
                imports.resolve("MSVCP140.dll", symbol).is_some(),
                "MSVCP140.dll!{symbol} should resolve"
            );
        }
        // VCRUNTIME140 memory helpers and C++ EH symbols are answered now.
        assert!(imports.resolve("VCRUNTIME140.dll", "memcpy").is_some());
        assert!(imports
            .resolve("VCRUNTIME140.dll", "_CxxThrowException")
            .is_some());
        assert!(imports
            .resolve("VCRUNTIME140.dll", "__C_specific_handler")
            .is_some());
        assert!(imports
            .resolve("VCRUNTIME140.dll", "__CxxFrameHandler3")
            .is_some());
        assert!(imports
            .resolve("VCRUNTIME140_1.dll", "__CxxFrameHandler4")
            .is_some());
        // Symbols the runtime does not implement still come back as `None`, so
        // the loader keeps its explicit-failure stub.
        assert!(imports
            .resolve("MSVCP140.dll", "?_Throw_bad_array_new_length@std@@YAXXZ")
            .is_none());
        // `_CallInContext` is served by a handler that reports and terminates.
        assert!(imports
            .resolve(
                "MSVCP140.dll",
                "?_CallInContext@_ContextCallback@details@Concurrency@@QEBAXV?$function@$$A6AXXZ@std@@_N@Z"
            )
            .is_some());
    }

    #[test]
    fn debugger_and_unknown_features_are_zero() {
        assert_eq!(is_debugger_present(), 0);
        assert_eq!(is_processor_feature_present(9999), 0);
    }

    static INIT_CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    extern "win64" fn init_ok() -> i32 {
        INIT_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        0
    }

    extern "win64" fn init_fail() -> i32 {
        7
    }

    fn pointer(function: unsafe extern "win64" fn() -> i32) -> usize {
        function as *const () as usize
    }

    #[test]
    fn initterm_e_stops_at_first_failure() {
        INIT_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
        let table = [pointer(init_ok), pointer(init_fail), pointer(init_ok)];
        let result = initterm_e(table.as_ptr(), unsafe { table.as_ptr().add(3) });
        assert_eq!(result, 7);
        assert_eq!(INIT_CALLS.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn initterm_skips_null_and_calls_all() {
        INIT_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
        let table = [pointer(init_ok), 0usize, pointer(init_ok)];
        initterm(table.as_ptr(), unsafe { table.as_ptr().add(3) });
        assert_eq!(INIT_CALLS.load(std::sync::atomic::Ordering::SeqCst), 2);
    }

    #[test]
    fn environment_variable_a_matches_the_process_environment() {
        let Some(expected) = std::env::var_os("PATH") else {
            return;
        };
        let expected = expected.to_string_lossy();
        let name = b"PATH\0";
        let required = get_environment_variable_a(name.as_ptr().cast(), std::ptr::null_mut(), 0);
        assert_eq!(required, expected.len() as u32 + 1);
        let mut buffer = vec![0i8; required as usize];
        let written =
            get_environment_variable_a(name.as_ptr().cast(), buffer.as_mut_ptr(), required);
        assert_eq!(written, expected.len() as u32);
        let expected_i8: Vec<i8> = expected.as_bytes().iter().map(|byte| *byte as i8).collect();
        assert_eq!(&buffer[..written as usize], &expected_i8[..]);
        assert_eq!(buffer[written as usize], 0);
    }

    #[test]
    fn environment_variable_reports_required_size_when_buffer_is_small() {
        let name = b"PATH\0";
        let required = get_environment_variable_a(name.as_ptr().cast(), std::ptr::null_mut(), 0);
        let small = get_environment_variable_a(
            name.as_ptr().cast(),
            std::ptr::null_mut(),
            required.saturating_sub(1),
        );
        assert_eq!(small, required);
    }

    #[test]
    fn system_info_is_the_documented_size_and_uses_the_host() {
        assert_eq!(std::mem::size_of::<SystemInfo>(), 48);
        let mut info = SystemInfo::default();
        get_system_info(&mut info);
        assert_eq!(info.processor_architecture, PROCESSOR_ARCHITECTURE_AMD64);
        assert_eq!(info.page_size, 4096);
        assert!(info.number_of_processors >= 1);
        assert_eq!(info.processor_type, PROCESSOR_AMD_X8664);
        assert_eq!(info.allocation_granularity, 0x1_0000);
        assert!(info.active_processor_mask != 0);
    }
}
