//! C runtime stream I/O imported through `api-ms-win-crt-stdio`.
//!
//! The target treats `FILE *` as an opaque handle, so these functions bridge to
//! the host C library's `FILE` objects. That keeps buffering, text/binary modes
//! and the standard streams (`__acrt_iob_func`) behaving like a real CRT without
//! reimplementing stdio. Windows mode strings (`"rb"`, `"r, ccs=UTF-8"`) are
//! normalised to the POSIX subset before being handed to `fopen`.
//!
//! The `__stdio_common_*` formatted-I/O entry points are not implemented here;
//! they remain explicit-failure stubs.
//!
//! provenance: reimplemented — evidence: the 32 `api-ms-win-crt-stdio-l1-1-0`
//! imports of the target plus documented MSVC stdio contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::CStr;

/// Opaque host `FILE`.
#[repr(C)]
pub struct File {
    _private: [u8; 0],
}

extern "C" {
    fn fopen(path: *const i8, mode: *const i8) -> *mut File;
    fn fclose(stream: *mut File) -> i32;
    fn fread(pointer: *mut u8, size: usize, count: usize, stream: *mut File) -> usize;
    fn fwrite(pointer: *const u8, size: usize, count: usize, stream: *mut File) -> usize;
    fn fgets(buffer: *mut i8, size: i32, stream: *mut File) -> *mut i8;
    fn fputs(text: *const i8, stream: *mut File) -> i32;
    fn fflush(stream: *mut File) -> i32;
    fn feof(stream: *mut File) -> i32;
    fn ferror(stream: *mut File) -> i32;
    fn fseek(stream: *mut File, offset: i64, whence: i32) -> i32;
    fn ftell(stream: *mut File) -> i64;
    fn fseeko(stream: *mut File, offset: i64, whence: i32) -> i32;
    fn ftello(stream: *mut File) -> i64;
    fn setvbuf(stream: *mut File, buffer: *mut i8, mode: i32, size: usize) -> i32;
    fn fileno(stream: *mut File) -> i32;
    fn write(fd: i32, buffer: *const u8, count: usize) -> isize;
    fn fsync(fd: i32) -> i32;
    static mut stdin: *mut File;
    static mut stdout: *mut File;
    static mut stderr: *mut File;
}

/// `SEEK_SET` / `SEEK_CUR` / `SEEK_END` match the C values used by the target.
const SEEK_SET: i32 = 0;

/// Strip Windows-only mode modifiers, leaving the POSIX subset `rwa+b`.
fn normalize_mode(mode: &[u8]) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(mode.len().min(4) + 1);
    // Everything after a comma is an encoding/commit modifier.
    let head = mode.split(|byte| *byte == b',').next().unwrap_or(mode);
    for byte in head {
        if matches!(byte, b'r' | b'w' | b'a' | b'+' | b'b') && !normalized.contains(byte) {
            normalized.push(*byte);
        }
    }
    if normalized.is_empty() {
        normalized.push(b'r');
    }
    normalized.push(0);
    normalized
}

fn open_path(path: *const i8, mode: *const i8) -> *mut File {
    if path.is_null() || mode.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: both inputs are NUL-terminated strings by contract.
    let mode = unsafe { CStr::from_ptr(mode) }.to_bytes();
    let normalized = normalize_mode(mode);
    // SAFETY: `path` is NUL-terminated; `normalized` is NUL-terminated.
    unsafe { fopen(path, normalized.as_ptr().cast::<i8>()) }
}

fn wide_to_utf8(pointer: *const u16) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    let mut length = 0usize;
    // SAFETY: NUL-terminated wide string by contract.
    unsafe {
        while *pointer.add(length) != 0 {
            length += 1;
        }
        Some(String::from_utf16_lossy(std::slice::from_raw_parts(
            pointer, length,
        )))
    }
}

/// `FILE *__acrt_iob_func(unsigned int index)` — the standard streams.
pub extern "win64" fn acrt_iob_func(index: u32) -> *mut File {
    // SAFETY: libc initialises these global `FILE *` values before `main`.
    unsafe {
        match index {
            0 => stdin,
            1 => stdout,
            2 => stderr,
            _ => std::ptr::null_mut(),
        }
    }
}

/// `FILE *fopen(const char *path, const char *mode)`
pub extern "win64" fn fopen_crt(path: *const i8, mode: *const i8) -> *mut File {
    open_path(path, mode)
}

/// `errno_t fopen_s(FILE **stream, const char *path, const char *mode)`
///
/// The Secure CRT requires the output slot to be cleared on failure.  The
/// returned value is an errno-style code; ENOENT is used for host open errors
/// because the current runtime does not expose a portable errno bridge here.
pub extern "win64" fn fopen_s(
    stream: *mut *mut File,
    path: *const i8,
    mode: *const i8,
) -> i32 {
    if stream.is_null() {
        return 22; // EINVAL
    }
    unsafe { *stream = std::ptr::null_mut() };
    if path.is_null() || mode.is_null() {
        return 22;
    }
    let file = fopen_crt(path, mode);
    unsafe { *stream = file };
    if file.is_null() { 2 } else { 0 }
}

/// `FILE *_wfopen(const wchar_t *path, const wchar_t *mode)`
pub extern "win64" fn wfopen(path: *const u16, mode: *const u16) -> *mut File {
    let (Some(path), Some(mode)) = (wide_to_utf8(path), wide_to_utf8(mode)) else {
        return std::ptr::null_mut();
    };
    let path = match std::ffi::CString::new(path) {
        Ok(value) => value,
        Err(_) => return std::ptr::null_mut(),
    };
    let mode = match std::ffi::CString::new(mode) {
        Ok(value) => value,
        Err(_) => return std::ptr::null_mut(),
    };
    open_path(path.as_ptr(), mode.as_ptr())
}

/// `errno_t _wfopen_s(FILE **stream, const wchar_t *path, const wchar_t *mode)`
pub extern "win64" fn wfopen_s(stream: *mut *mut File, path: *const u16, mode: *const u16) -> i32 {
    if stream.is_null() {
        return 22;
    }
    let file = wfopen(path, mode);
    // SAFETY: `stream` is writable by contract.
    unsafe { *stream = file };
    if file.is_null() {
        2 // ENOENT
    } else {
        0
    }
}

/// `FILE *_wfsopen(const wchar_t *path, const wchar_t *mode, int shflag)`
pub extern "win64" fn wfsopen(path: *const u16, mode: *const u16, _shflag: i32) -> *mut File {
    wfopen(path, mode)
}

/// `int fclose(FILE *stream)`
pub extern "win64" fn fclose_crt(stream: *mut File) -> i32 {
    if stream.is_null() {
        return -1;
    }
    // SAFETY: `stream` came from `fopen`/`__acrt_iob_func`.
    unsafe { fclose(stream) }
}

/// `size_t fread(void *buffer, size_t size, size_t count, FILE *stream)`
pub extern "win64" fn fread_crt(
    buffer: *mut u8,
    size: usize,
    count: usize,
    stream: *mut File,
) -> usize {
    if buffer.is_null() || stream.is_null() {
        return 0;
    }
    // SAFETY: the caller provides `size * count` writable bytes.
    unsafe { fread(buffer, size, count, stream) }
}

/// `size_t fwrite(const void *buffer, size_t size, size_t count, FILE *stream)`
pub extern "win64" fn fwrite_crt(
    buffer: *const u8,
    size: usize,
    count: usize,
    stream: *mut File,
) -> usize {
    if buffer.is_null() || stream.is_null() {
        return 0;
    }
    // SAFETY: the caller provides `size * count` readable bytes.
    unsafe { fwrite(buffer, size, count, stream) }
}

/// `char *fgets(char *buffer, int size, FILE *stream)`
pub extern "win64" fn fgets_crt(buffer: *mut i8, size: i32, stream: *mut File) -> *mut i8 {
    if buffer.is_null() || stream.is_null() || size <= 0 {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller provides `size` writable bytes.
    unsafe { fgets(buffer, size, stream) }
}

/// `int fputs(const char *text, FILE *stream)`
pub extern "win64" fn fputs_crt(text: *const i8, stream: *mut File) -> i32 {
    if text.is_null() || stream.is_null() {
        return -1;
    }
    // SAFETY: `text` is NUL-terminated; `stream` is a valid FILE.
    unsafe { fputs(text, stream) }
}

/// `int fflush(FILE *stream)`
pub extern "win64" fn fflush_crt(stream: *mut File) -> i32 {
    // SAFETY: a null stream flushes every stream, as in C.
    unsafe { fflush(stream) }
}

/// `int feof(FILE *stream)`
pub extern "win64" fn feof_crt(stream: *mut File) -> i32 {
    if stream.is_null() {
        return 0;
    }
    // SAFETY: `stream` is a valid FILE.
    unsafe { feof(stream) }
}

/// `int ferror(FILE *stream)`
pub extern "win64" fn ferror_crt(stream: *mut File) -> i32 {
    if stream.is_null() {
        return 0;
    }
    // SAFETY: `stream` is a valid FILE.
    unsafe { ferror(stream) }
}

/// `int fseek(FILE *stream, long offset, int origin)`
pub extern "win64" fn fseek_crt(stream: *mut File, offset: i32, origin: i32) -> i32 {
    if stream.is_null() {
        return -1;
    }
    // MSVC's `long` is 32-bit even on Win64; widen only at the host libc
    // boundary, where Linux `long` is 64-bit.
    unsafe { fseek(stream, i64::from(offset), origin) }
}

/// `long ftell(FILE *stream)`
pub extern "win64" fn ftell_crt(stream: *mut File) -> i64 {
    if stream.is_null() {
        return -1;
    }
    // SAFETY: `stream` is a valid FILE.
    unsafe { ftell(stream) }
}

/// `int _fseeki64(FILE *stream, __int64 offset, int origin)`
pub extern "win64" fn fseeki64(stream: *mut File, offset: i64, origin: i32) -> i32 {
    if stream.is_null() {
        return -1;
    }
    // SAFETY: `stream` is a valid FILE.
    unsafe { fseeko(stream, offset, origin) }
}

/// `__int64 _ftelli64(FILE *stream)`
pub extern "win64" fn ftelli64(stream: *mut File) -> i64 {
    if stream.is_null() {
        return -1;
    }
    // SAFETY: `stream` is a valid FILE.
    unsafe { ftello(stream) }
}

/// `int setvbuf(FILE *stream, char *buffer, int mode, size_t size)`
pub extern "win64" fn setvbuf_crt(
    stream: *mut File,
    buffer: *mut i8,
    mode: i32,
    size: usize,
) -> i32 {
    if stream.is_null() {
        return -1;
    }
    // SAFETY: `stream` is a valid FILE; `buffer` may be null.
    unsafe { setvbuf(stream, buffer, mode, size) }
}

/// `int _fileno(FILE *stream)`
pub extern "win64" fn fileno_crt(stream: *mut File) -> i32 {
    if stream.is_null() {
        return -1;
    }
    // SAFETY: `stream` is a valid FILE.
    unsafe { fileno(stream) }
}

/// `int _write(int fd, const void *buffer, unsigned int count)`
pub extern "win64" fn write_crt(fd: i32, buffer: *const u8, count: u32) -> i32 {
    if buffer.is_null() {
        return -1;
    }
    // SAFETY: the caller provides `count` readable bytes.
    match unsafe { write(fd, buffer, count as usize) } {
        written if written < 0 => -1,
        written => written as i32,
    }
}

/// `int _commit(int fd)` — flush OS buffers for the descriptor.
pub extern "win64" fn commit(fd: i32) -> i32 {
    // SAFETY: `fd` is an open descriptor by contract.
    unsafe { fsync(fd) }
}

/// Previous `_setmaxstdio` limit (diagnostics/return value fidelity).
static MAX_STDIO: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(512);

/// `int _setmaxstdio(int maximum)` — returns the previous limit.
pub extern "win64" fn setmaxstdio(maximum: i32) -> i32 {
    MAX_STDIO.swap(maximum, std::sync::atomic::Ordering::SeqCst)
}

/// `int _setmode(int fd, int mode)` — text/binary is irrelevant on POSIX.
///
/// Returns the previous mode (always 0 here) to satisfy the documented contract.
pub extern "win64" fn setmode(_fd: i32, _mode: i32) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn c(text: &str) -> CString {
        CString::new(text).unwrap()
    }

    #[test]
    fn standard_streams_are_available() {
        assert!(!acrt_iob_func(0).is_null());
        assert!(!acrt_iob_func(1).is_null());
        assert!(!acrt_iob_func(2).is_null());
        assert!(acrt_iob_func(9).is_null());
    }

    #[test]
    fn mode_normalization_strips_windows_modifiers() {
        assert_eq!(normalize_mode(b"rb"), b"rb\0");
        assert_eq!(normalize_mode(b"r, ccs=UTF-8"), b"r\0");
        assert_eq!(normalize_mode(b"w+b"), b"w+b\0");
        assert_eq!(normalize_mode(b""), b"r\0");
    }

    #[test]
    fn write_and_read_roundtrip_through_a_file() {
        let path = std::env::temp_dir().join(format!(
            "netherite-stdio-{}-{}.bin",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        let text = path.to_string_lossy().into_owned();
        let path_c = c(&text);
        let write_mode = c("wb");
        let file = fopen_crt(path_c.as_ptr(), write_mode.as_ptr());
        assert!(!file.is_null());
        let payload = b"hello-stdio";
        assert_eq!(
            fwrite_crt(payload.as_ptr(), 1, payload.len(), file),
            payload.len()
        );
        assert_eq!(fclose_crt(file), 0);

        let read_mode = c("rb");
        let file = fopen_crt(path_c.as_ptr(), read_mode.as_ptr());
        assert!(!file.is_null());
        let mut buffer = vec![0u8; payload.len()];
        assert_eq!(
            fread_crt(buffer.as_mut_ptr(), 1, buffer.len(), file),
            payload.len()
        );
        assert_eq!(buffer, payload);
        assert_eq!(feof_crt(file), 0);
        assert_eq!(fflush_crt(file), 0);
        assert_eq!(fclose_crt(file), 0);
        let _ = std::fs::remove_file(&path);
    }
}
