//! Real Win32 (`kernel32` / api-set) implementations for the PE runtime.
//!
//! `#![allow(clippy::not_unsafe_ptr_arg_deref)]` — several functions accept
//! raw pointer parameters (`*mut u8`, `*const u8`, etc.) that are documented
//! as "the caller owns the buffer"; the body uses `unsafe` as appropriate.
#![allow(clippy::not_unsafe_ptr_arg_deref)]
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
pub mod cpp;
pub mod crt_string;
pub mod env;
pub mod fibers;
pub mod heap;
pub mod library;
pub mod memory;
pub mod teb;
pub mod tls;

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

/// `DWORD GetCurrentProcessId(void)`
extern "win64" fn get_current_process_id() -> u32 {
    std::process::id()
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

/// `int _crt_atexit(void (*func)(void))` — register, return 0.
extern "win64" fn crt_atexit(function: usize) -> i32 {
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

/// Table of the implemented symbols.
const SYMBOLS: &[&str] = &[
    "GetSystemTimeAsFileTime",
    "GetCurrentThreadId",
    "GetCurrentProcessId",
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
    "_strdup",
    "_wcsdup",
    "_dupenv_s",
    "_wdupenv_s",
];

/// Address of a real implementation, or `None`.
pub fn implementation_address(symbol: &str) -> Option<u64> {
    macro_rules! address_of {
        ($function:path) => {
            $function as *const () as usize as u64
        };
    }
    let address = match symbol {
        "GetSystemTimeAsFileTime" => address_of!(get_system_time_as_file_time),
        "GetCurrentThreadId" => address_of!(get_current_thread_id),
        "GetCurrentProcessId" => address_of!(get_current_process_id),
        "QueryPerformanceCounter" => address_of!(query_performance_counter),
        "QueryPerformanceFrequency" => address_of!(query_performance_frequency),
        "GetTickCount" => address_of!(get_tick_count),
        "GetTickCount64" => address_of!(get_tick_count64),
        "Sleep" => address_of!(sleep),
        "IsDebuggerPresent" => address_of!(is_debugger_present),
        "IsProcessorFeaturePresent" => address_of!(is_processor_feature_present),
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
        "memset" => address_of!(crate::memory::memset),
        "memcpy" => address_of!(crate::memory::memcpy),
        "memmove" => address_of!(crate::memory::memmove),
        "memcmp" => address_of!(crate::memory::memcmp),
        "memchr" => address_of!(crate::memory::memchr),
        "strlen" => address_of!(crate::memory::strlen),
        "wcslen" => address_of!(crate::memory::wcslen),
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
        // MallocRedirect.dll — CRT string helpers (crt_string.rs)
        "_strdup" => address_of!(crate::crt_string::strdup),
        "_wcsdup" => address_of!(crate::crt_string::wcsdup),
        "_dupenv_s" => address_of!(crate::crt_string::dupenv_s),
        "_wdupenv_s" => address_of!(crate::crt_string::wdupenv_s),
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
            // For other symbols from libraryloader api-sets, fall through to None
            // (explicit-failure stub), since we do not implement those here.
            return None;
        }

        if library.is_empty()
            || is_kernel_family(library)
            || is_crt_family(library)
            || is_allocator_family(library)
        {
            implementation_address(symbol)
        } else {
            None
        }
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
        assert!(imports.resolve("KERNEL32.dll", "CreateFileW").is_none());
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
        assert!(imports.resolve("fmod.dll", "malloc").is_none());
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
