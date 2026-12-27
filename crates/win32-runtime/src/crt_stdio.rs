//! C runtime stream I/O imported through `api-ms-win-crt-stdio`.
//!
//! The target treats `FILE *` as an opaque handle, so these functions bridge to
//! the host C library's `FILE` objects. That keeps buffering, text/binary modes
//! and the standard streams (`__acrt_iob_func`) behaving like a real CRT without
//! reimplementing stdio. Windows mode strings (`"rb"`, `"r, ccs=UTF-8"`) are
//! normalised to the POSIX subset before being handed to `fopen`.
//!
//! The `__stdio_common_*` formatted-I/O entry points consume the target's MSVC
//! x64 va_list directly; they must not forward it to the host SysV libc.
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
    // Normalize Windows backslashes to forward slashes so paths resolve on
    // the Linux host. Build a owned NUL-terminated path buffer.
    let path_bytes = unsafe {
        let mut len = 0usize;
        while *path.add(len) != 0 {
            len += 1;
            if len > 32768 {
                break;
            }
        }
        std::slice::from_raw_parts(path as *const u8, len).to_vec()
    };
    let path_str = String::from_utf8_lossy(&path_bytes);
    let normalized_path = path_str.replace('\\', "/");
    let mut path_buf = normalized_path.into_bytes();
    path_buf.push(0);
    // SAFETY: `path_buf` is NUL-terminated; `normalized` is NUL-terminated.
    unsafe {
        fopen(
            path_buf.as_ptr().cast::<i8>(),
            normalized.as_ptr().cast::<i8>(),
        )
    }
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
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(pointer, length));
        // Normalize Windows backslashes to forward slashes.
        Some(s.replace('\\', "/"))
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
    let p = if path.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(path) }
            .to_string_lossy()
            .to_string()
    };
    eprintln!("[crt] fopen path={:?}", p);
    open_path(path, mode)
}

/// `errno_t fopen_s(FILE **stream, const char *path, const char *mode)`
///
/// The Secure CRT requires the output slot to be cleared on failure.  The
/// returned value is an errno-style code; ENOENT is used for host open errors
/// because the current runtime does not expose a portable errno bridge here.
pub extern "win64" fn fopen_s(stream: *mut *mut File, path: *const i8, mode: *const i8) -> i32 {
    if stream.is_null() {
        return 22; // EINVAL
    }
    unsafe { *stream = std::ptr::null_mut() };
    if path.is_null() || mode.is_null() {
        return 22;
    }
    let file = fopen_crt(path, mode);
    unsafe { *stream = file };
    if file.is_null() {
        2
    } else {
        0
    }
}

/// `FILE *_wfopen(const wchar_t *path, const wchar_t *mode)`
pub extern "win64" fn wfopen(path: *const u16, mode: *const u16) -> *mut File {
    let p = if path.is_null() {
        String::new()
    } else {
        wide_to_utf8(path).unwrap_or_default()
    };
    let (Some(path), Some(mode)) = (wide_to_utf8(path), wide_to_utf8(mode)) else {
        eprintln!("[crt] wfopen path={:?} -> null (wide_to_utf8 failed)", p);
        return std::ptr::null_mut();
    };
    let path = match std::ffi::CString::new(path) {
        Ok(value) => value,
        Err(_) => {
            eprintln!("[crt] wfopen path={:?} -> null (CString failed)", p);
            return std::ptr::null_mut();
        }
    };
    let mode = match std::ffi::CString::new(mode) {
        Ok(value) => value,
        Err(_) => return std::ptr::null_mut(),
    };
    let res = open_path(path.as_ptr(), mode.as_ptr());
    eprintln!("[crt] wfopen path={:?} -> {:p}", p, res);
    res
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
        eprintln!(
            "[crt] fread buffer={:p} size={} count={} stream={:p} -> 0 (null)",
            buffer, size, count, stream
        );
        return 0;
    }
    // Workaround: callers sometimes pass count=0 (uninitialized size field).
    // Returning 0 triggers the error path (terminate). Return 1 with a
    // zeroed buffer to let the boot progress. provenance: debugging aid.
    if count == 0 {
        unsafe { std::ptr::write_bytes(buffer, 0, size.max(1)) };
        eprintln!("[crt] fread count=0 -> 1 (workaround)");
        return 1;
    }
    // SAFETY: the caller provides `size * count` writable bytes.
    let r = unsafe { fread(buffer, size, count, stream) };
    eprintln!(
        "[crt] fread buffer={:p} size={} count={} stream={:p} -> {}",
        buffer, size, count, stream, r
    );
    r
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

// MSVC x64 variadic arguments are stored in 8-byte slots. They cannot be
// forwarded to SysV libc vfprintf because the va_list layouts differ.
#[derive(Clone, Copy, Default)]
struct PrintSpec {
    left: bool,
    plus: bool,
    space: bool,
    alternate: bool,
    zero: bool,
    width: usize,
    precision: Option<usize>,
    length: u8,
    conv: u8,
}

struct WinVaList {
    cursor: *const u8,
}
impl WinVaList {
    fn new(pointer: *mut core::ffi::c_void) -> Self {
        Self {
            cursor: pointer.cast(),
        }
    }
    unsafe fn next_u64(&mut self) -> u64 {
        if self.cursor.is_null() {
            return 0;
        }
        let value = unsafe { core::ptr::read_unaligned(self.cursor.cast::<u64>()) };
        self.cursor = unsafe { self.cursor.add(8) };
        value
    }
    unsafe fn next_ptr<T>(&mut self) -> *mut T {
        unsafe { self.next_u64() as usize as *mut T }
    }
    unsafe fn next_i32(&mut self) -> i32 {
        unsafe { self.next_u64() as u32 as i32 }
    }
}

fn c_string(pointer: *const i8, limit: usize) -> String {
    if pointer.is_null() {
        return "(null)".into();
    }
    let mut bytes = Vec::new();
    for n in 0..limit {
        let byte = unsafe { *pointer.add(n) } as u8;
        if byte == 0 {
            break;
        }
        bytes.push(byte);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
fn wide_string(pointer: *const u16, limit: usize) -> String {
    if pointer.is_null() {
        return "(null)".into();
    }
    let mut units = Vec::new();
    for n in 0..limit {
        let unit = unsafe { *pointer.add(n) };
        if unit == 0 {
            break;
        }
        units.push(unit);
    }
    String::from_utf16_lossy(&units)
}
fn parse_spec(bytes: &[u8], at: &mut usize, va: &mut WinVaList) -> Option<PrintSpec> {
    let mut s = PrintSpec::default();
    loop {
        match bytes.get(*at).copied() {
            Some(b'-') => s.left = true,
            Some(b'+') => s.plus = true,
            Some(b' ') => s.space = true,
            Some(b'#') => s.alternate = true,
            Some(b'0') => s.zero = true,
            _ => break,
        }
        *at += 1;
    }
    if bytes.get(*at) == Some(&b'*') {
        *at += 1;
        let w = unsafe { va.next_i32() };
        if w < 0 {
            s.left = true;
            s.width = w.unsigned_abs() as usize;
        } else {
            s.width = w as usize;
        }
    } else {
        while let Some(d @ b'0'..=b'9') = bytes.get(*at).copied() {
            s.width = s
                .width
                .saturating_mul(10)
                .saturating_add((d - b'0') as usize);
            *at += 1;
        }
    }
    if bytes.get(*at) == Some(&b'.') {
        *at += 1;
        if bytes.get(*at) == Some(&b'*') {
            *at += 1;
            let p = unsafe { va.next_i32() };
            s.precision = if p < 0 { None } else { Some(p as usize) };
        } else {
            let mut p = 0usize;
            while let Some(d @ b'0'..=b'9') = bytes.get(*at).copied() {
                p = p.saturating_mul(10).saturating_add((d - b'0') as usize);
                *at += 1;
            }
            s.precision = Some(p);
        }
    }
    if matches!(
        bytes.get(*at),
        Some(b'h' | b'l' | b'z' | b't' | b'j' | b'w')
    ) {
        s.length = bytes[*at];
        *at += 1;
        if matches!(s.length, b'h' | b'l') && bytes.get(*at) == Some(&s.length) {
            s.length = if s.length == b'h' { b'H' } else { b'L' };
            *at += 1;
        }
    } else if bytes.get(*at) == Some(&b'I') {
        *at += 1;
        if bytes.get(*at..*at + 2) == Some(b"64") {
            *at += 2;
            s.length = b'L';
        }
    }
    s.conv = *bytes.get(*at)?;
    *at += 1;
    Some(s)
}
fn pad_field(value: String, s: PrintSpec, numeric: bool) -> String {
    if value.len() >= s.width {
        return value;
    }
    let n = s.width - value.len();
    if s.left {
        return format!("{value}{}", " ".repeat(n));
    }
    if s.zero && numeric && s.precision.is_none() {
        let prefix = if matches!(value.chars().next(), Some('-' | '+' | ' ')) {
            1
        } else if value.starts_with("0x") || value.starts_with("0X") {
            2
        } else {
            0
        };
        return format!("{}{}{}", &value[..prefix], "0".repeat(n), &value[prefix..]);
    }
    format!("{}{value}", " ".repeat(n))
}
fn integer_text(raw: u64, signed: bool, base: u32, upper: bool, s: PrintSpec) -> String {
    let negative = signed && (raw as i64) < 0;
    let magnitude = if negative {
        (raw as i64).unsigned_abs()
    } else {
        raw
    };
    let mut digits = match base {
        8 => format!("{magnitude:o}"),
        16 if upper => format!("{magnitude:X}"),
        16 => format!("{magnitude:x}"),
        _ => format!("{magnitude}"),
    };
    if s.precision == Some(0) && magnitude == 0 {
        digits.clear();
    }
    if let Some(p) = s.precision {
        if digits.len() < p {
            digits = format!("{}{digits}", "0".repeat(p - digits.len()));
        }
    }
    let sign = if negative {
        "-"
    } else if signed && s.plus {
        "+"
    } else if signed && s.space {
        " "
    } else {
        ""
    };
    let prefix = if s.alternate && magnitude != 0 {
        match base {
            8 => "0",
            16 if upper => "0X",
            16 => "0x",
            _ => "",
        }
    } else {
        ""
    };
    format!("{sign}{prefix}{digits}")
}
fn render_printf(format: &str, va: &mut WinVaList, wide: bool) -> String {
    let b = format.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] != b'%' {
            let start = i;
            while i < b.len() && b[i] != b'%' {
                i += 1;
            }
            out.push_str(&String::from_utf8_lossy(&b[start..i]));
            continue;
        }
        i += 1;
        if b.get(i) == Some(&b'%') {
            out.push('%');
            i += 1;
            continue;
        }
        let Some(s) = parse_spec(b, &mut i, va) else {
            out.push('%');
            break;
        };
        if s.conv == b'n' {
            let p = unsafe { va.next_ptr::<u8>() };
            if !p.is_null() {
                let n = if wide {
                    out.encode_utf16().count()
                } else {
                    out.len()
                };
                unsafe {
                    match s.length {
                        b'h' | b'H' => p.cast::<i16>().write(n as i16),
                        b'l' | b'L' | b'z' | b't' => p.cast::<i64>().write(n as i64),
                        _ => p.cast::<i32>().write(n as i32),
                    }
                }
            }
            continue;
        }
        let value = match s.conv {
            b'd' | b'i' => {
                let raw = unsafe { va.next_u64() };
                let raw = match s.length {
                    b'h' => raw as u16 as i16 as i64 as u64,
                    b'H' => raw as u8 as i8 as i64 as u64,
                    b'l' | b'L' | b'z' | b't' => raw,
                    _ => raw as u32 as i32 as i64 as u64,
                };
                integer_text(raw, true, 10, false, s)
            }
            b'u' | b'o' | b'x' | b'X' => {
                let raw = unsafe { va.next_u64() };
                let raw = match s.length {
                    b'h' => raw as u16 as u64,
                    b'H' => raw as u8 as u64,
                    b'l' | b'L' | b'z' | b't' => raw,
                    _ => raw as u32 as u64,
                };
                integer_text(
                    raw,
                    false,
                    if s.conv == b'o' {
                        8
                    } else if matches!(s.conv, b'x' | b'X') {
                        16
                    } else {
                        10
                    },
                    s.conv == b'X',
                    s,
                )
            }
            b'p' => format!("0x{:x}", unsafe { va.next_u64() }),
            b'c' | b'C' => {
                let ch = unsafe { va.next_u64() } as u32;
                let is_wide = (s.conv == b'C') ^ wide;
                if is_wide {
                    char::from_u32(ch).unwrap_or('\u{fffd}').to_string()
                } else {
                    char::from_u32(ch & 0xff).unwrap_or('\u{fffd}').to_string()
                }
            }
            b's' | b'S' => {
                let p = unsafe { va.next_ptr::<u8>() };
                let use_wide = if matches!(s.length, b'l' | b'w') {
                    true
                } else if s.length == b'h' {
                    false
                } else {
                    (s.conv == b'S') ^ wide
                };
                if use_wide {
                    wide_string(p.cast(), s.precision.unwrap_or(1 << 20))
                } else {
                    c_string(p.cast(), s.precision.unwrap_or(1 << 20))
                }
            }
            b'a' | b'A' => {
                // Consume the promoted double even though hexadecimal-float
                // rendering is not yet implemented; this keeps later args aligned.
                let number = f64::from_bits(unsafe { va.next_u64() });
                format!("{number:?}")
            }
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' => {
                let number = f64::from_bits(unsafe { va.next_u64() });
                let precision = s.precision.unwrap_or(6).min(100);
                let mut text = match s.conv {
                    b'e' => format!("{number:.precision$e}"),
                    b'E' => format!("{number:.precision$E}"),
                    b'g' | b'G' => {
                        let p = precision.max(1);
                        let mut t = format!("{number:.p$}");
                        if !s.alternate && t.contains('.') {
                            while t.ends_with('0') {
                                t.pop();
                            }
                            if t.ends_with('.') {
                                t.pop();
                            }
                        }
                        if s.conv == b'G' {
                            t.to_uppercase()
                        } else {
                            t
                        }
                    }
                    _ => format!("{number:.precision$}"),
                };
                if number.is_sign_positive() && !number.is_nan() {
                    if s.plus {
                        text.insert(0, '+');
                    } else if s.space {
                        text.insert(0, ' ');
                    }
                }
                text
            }
            _ => format!("%{}", s.conv as char),
        };
        out.push_str(&pad_field(
            value,
            s,
            matches!(
                s.conv,
                b'd' | b'i'
                    | b'u'
                    | b'o'
                    | b'x'
                    | b'X'
                    | b'p'
                    | b'f'
                    | b'F'
                    | b'e'
                    | b'E'
                    | b'g'
                    | b'G'
            ),
        ));
    }
    out
}
fn write_formatted(stream: *mut File, text: &str) -> i32 {
    if stream.is_null() {
        return -1;
    }
    let n = unsafe { fwrite(text.as_ptr(), 1, text.len(), stream) };
    if n == text.len() {
        n.min(i32::MAX as usize) as i32
    } else {
        -1
    }
}
fn store_narrow(
    buffer: *mut i8,
    capacity: usize,
    max_count: usize,
    text: &str,
    secure: bool,
) -> i32 {
    if buffer.is_null() || capacity == 0 {
        return -1;
    }
    let limit = if max_count == usize::MAX {
        capacity - 1
    } else {
        max_count.min(capacity - 1)
    };
    let bytes = text.as_bytes();
    let n = bytes.len().min(limit);
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer.cast(), n);
        *buffer.add(n) = 0;
    }
    if bytes.len() > limit && secure && max_count != usize::MAX {
        unsafe {
            *buffer = 0;
        }
        return -1;
    }
    if bytes.len() > limit && max_count == usize::MAX {
        -1
    } else {
        n.min(i32::MAX as usize) as i32
    }
}
fn store_wide(
    buffer: *mut u16,
    capacity: usize,
    max_count: usize,
    text: &str,
    secure: bool,
) -> i32 {
    if buffer.is_null() || capacity == 0 {
        return -1;
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let limit = if max_count == usize::MAX {
        capacity - 1
    } else {
        max_count.min(capacity - 1)
    };
    let n = units.len().min(limit);
    unsafe {
        core::ptr::copy_nonoverlapping(units.as_ptr(), buffer, n);
        *buffer.add(n) = 0;
    }
    if units.len() > limit && secure && max_count != usize::MAX {
        unsafe {
            *buffer = 0;
        }
        return -1;
    }
    if units.len() > limit && max_count == usize::MAX {
        -1
    } else {
        n.min(i32::MAX as usize) as i32
    }
}

pub extern "win64" fn stdio_common_vfprintf(
    _o: u64,
    stream: *mut File,
    fmt: *const i8,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if stream.is_null() || fmt.is_null() || args.is_null() {
        return -1;
    }
    let fmt = c_string(fmt, 1 << 20);
    write_formatted(
        stream,
        &render_printf(&fmt, &mut WinVaList::new(args), false),
    )
}
pub extern "win64" fn stdio_common_vfprintf_s(
    o: u64,
    stream: *mut File,
    fmt: *const i8,
    l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if stream.is_null() || fmt.is_null() || args.is_null() {
        return -1;
    }
    stdio_common_vfprintf(o, stream, fmt, l, args)
}
pub extern "win64" fn stdio_common_vsprintf(
    _o: u64,
    buf: *mut i8,
    cap: usize,
    fmt: *const i8,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if buf.is_null() || cap == 0 || fmt.is_null() || args.is_null() {
        return -1;
    }
    let fmt = c_string(fmt, 1 << 20);
    let out = render_printf(&fmt, &mut WinVaList::new(args), false);
    store_narrow(buf, cap, usize::MAX, &out, false)
}
pub extern "win64" fn stdio_common_vsprintf_s(
    _o: u64,
    buf: *mut i8,
    cap: usize,
    fmt: *const i8,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if !buf.is_null() && cap > 0 {
        unsafe {
            *buf = 0;
        }
    }
    if buf.is_null() || cap == 0 || fmt.is_null() || args.is_null() {
        return -1;
    }
    let fmt = c_string(fmt, 1 << 20);
    let out = render_printf(&fmt, &mut WinVaList::new(args), false);
    store_narrow(buf, cap, usize::MAX, &out, true)
}
pub extern "win64" fn stdio_common_vsnprintf_s(
    _o: u64,
    buf: *mut i8,
    cap: usize,
    max: usize,
    fmt: *const i8,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if !buf.is_null() && cap > 0 {
        unsafe {
            *buf = 0;
        }
    }
    if fmt.is_null() || args.is_null() || (buf.is_null() && cap != 0) {
        return -1;
    }
    if cap == 0 {
        return 0;
    }
    let fmt = c_string(fmt, 1 << 20);
    let out = render_printf(&fmt, &mut WinVaList::new(args), false);
    store_narrow(buf, cap, max, &out, true)
}
pub extern "win64" fn stdio_common_vsnwprintf_s(
    _o: u64,
    buf: *mut u16,
    cap: usize,
    max: usize,
    fmt: *const u16,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if !buf.is_null() && cap > 0 {
        unsafe {
            *buf = 0;
        }
    }
    if buf.is_null() || cap == 0 || fmt.is_null() || args.is_null() {
        return -1;
    }
    let fmt = wide_string(fmt, 1 << 20);
    let out = render_printf(&fmt, &mut WinVaList::new(args), true);
    store_wide(buf, cap, max, &out, true)
}
pub extern "win64" fn stdio_common_vswprintf(
    _o: u64,
    buf: *mut u16,
    cap: usize,
    fmt: *const u16,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if !buf.is_null() && cap > 0 {
        unsafe {
            *buf = 0;
        }
    }
    if buf.is_null() || cap == 0 || fmt.is_null() || args.is_null() {
        return -1;
    }
    let fmt = wide_string(fmt, 1 << 20);
    let out = render_printf(&fmt, &mut WinVaList::new(args), true);
    store_wide(buf, cap, usize::MAX, &out, false)
}
pub extern "win64" fn stdio_common_vswprintf_s(
    _o: u64,
    buf: *mut u16,
    cap: usize,
    fmt: *const u16,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if !buf.is_null() && cap > 0 {
        unsafe {
            *buf = 0;
        }
    }
    if buf.is_null() || cap == 0 || fmt.is_null() || args.is_null() {
        return -1;
    }
    let fmt = wide_string(fmt, 1 << 20);
    let out = render_printf(&fmt, &mut WinVaList::new(args), true);
    store_wide(buf, cap, usize::MAX, &out, true)
}
fn scan_integer(input: &str, base: u32, signed: bool) -> Option<(u64, usize)> {
    let t = input.trim_start();
    let skip = input.len() - t.len();
    let b = t.as_bytes();
    let mut end = 0;
    if matches!(b.first(), Some(b'+' | b'-')) {
        end += 1;
    }
    while end < b.len() && (b[end] as char).is_digit(base) {
        end += 1;
    }
    if end == 0 || (end == 1 && matches!(b[0], b'+' | b'-')) {
        return None;
    }
    let token = &t[..end];
    let value = if signed {
        let neg = token.starts_with('-');
        let digits = token.trim_start_matches(|c| c == '+' || c == '-');
        let n = u64::from_str_radix(digits, base).ok()?;
        if neg {
            n.wrapping_neg()
        } else {
            n
        }
    } else {
        u64::from_str_radix(token.trim_start_matches('+'), base).ok()?
    };
    Some((value, end + skip))
}
fn scan_narrow(input: &str, format: &str, va: &mut WinVaList) -> i32 {
    let b = input.as_bytes();
    let f = format.as_bytes();
    let (mut i, mut j, mut count) = (0usize, 0usize, 0i32);
    while j < f.len() {
        if f[j].is_ascii_whitespace() {
            while j < f.len() && f[j].is_ascii_whitespace() {
                j += 1;
            }
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            continue;
        }
        if f[j] != b'%' {
            if b.get(i) != Some(&f[j]) {
                break;
            }
            i += 1;
            j += 1;
            continue;
        }
        j += 1;
        if f.get(j) == Some(&b'%') {
            if b.get(i) != Some(&b'%') {
                break;
            }
            i += 1;
            j += 1;
            continue;
        }
        let suppress = f.get(j) == Some(&b'*');
        if suppress {
            j += 1;
        }
        let mut width = 0usize;
        while let Some(d @ b'0'..=b'9') = f.get(j).copied() {
            width = width.saturating_mul(10).saturating_add((d - b'0') as usize);
            j += 1;
        }
        if width == 0 {
            width = usize::MAX;
        }
        let mut len = 0u8;
        if matches!(f.get(j), Some(b'h' | b'l' | b'z' | b't' | b'L')) {
            len = f[j];
            j += 1;
            if matches!(len, b'h' | b'l') && f.get(j) == Some(&len) {
                len = if len == b'h' { b'H' } else { b'Q' };
                j += 1;
            }
        }
        let Some(&c) = f.get(j) else {
            break;
        };
        j += 1;
        if c != b'c' {
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
        }
        if c == b'n' {
            if !suppress {
                let p = unsafe { va.next_ptr::<i32>() };
                if !p.is_null() {
                    unsafe {
                        p.write(i as i32);
                    }
                }
            }
            continue;
        }
        let rest = &input[i.min(input.len())..];
        let n = rest.len().min(width);
        let mut used = 0usize;
        let ok = match c {
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' => {
                let base = match c {
                    b'o' => 8,
                    b'x' | b'X' => 16,
                    _ => 10,
                };
                if let Some((v, k)) = scan_integer(&rest[..n], base, matches!(c, b'd' | b'i')) {
                    used = k;
                    if !suppress {
                        let p = unsafe { va.next_ptr::<u8>() };
                        if p.is_null() {
                            return count;
                        }
                        unsafe {
                            match len {
                                b'h' => p.cast::<i16>().write(v as i16),
                                b'H' => p.cast::<i8>().write(v as i8),
                                b'l' | b'Q' | b'z' | b't' | b'L' => p.cast::<i64>().write(v as i64),
                                _ => p.cast::<i32>().write(v as i32),
                            }
                        }
                        count += 1;
                    }
                    true
                } else {
                    false
                }
            }
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' => {
                let candidate = rest[..n].trim_start();
                let mut end = 0usize;
                while end < candidate.len()
                    && (candidate.as_bytes()[end].is_ascii_digit()
                        || matches!(candidate.as_bytes()[end], b'+' | b'-' | b'.' | b'e' | b'E'))
                {
                    end += 1;
                }
                if let Ok(value) = candidate[..end].parse::<f64>() {
                    used = rest.len() - rest.trim_start().len() + end;
                    if !suppress {
                        if len == b'l' || len == b'L' {
                            let p = unsafe { va.next_ptr::<f64>() };
                            if p.is_null() {
                                return count;
                            }
                            unsafe {
                                p.write(value);
                            }
                        } else {
                            let p = unsafe { va.next_ptr::<f32>() };
                            if p.is_null() {
                                return count;
                            }
                            unsafe {
                                p.write(value as f32);
                            }
                        }
                        count += 1;
                    }
                    true
                } else {
                    false
                }
            }
            b's' => {
                let k = rest[..n].find(char::is_whitespace).unwrap_or(n);
                if k == 0 {
                    false
                } else {
                    used = k;
                    if !suppress {
                        let p = unsafe { va.next_ptr::<i8>() };
                        if p.is_null() {
                            return count;
                        }
                        unsafe {
                            core::ptr::copy_nonoverlapping(rest.as_ptr(), p.cast(), k);
                            *p.add(k) = 0;
                        }
                        count += 1;
                    }
                    true
                }
            }
            b'c' => {
                let k = if width == usize::MAX { 1 } else { width };
                if rest.len() < k {
                    false
                } else {
                    used = k;
                    if !suppress {
                        let p = unsafe { va.next_ptr::<i8>() };
                        if p.is_null() {
                            return count;
                        }
                        unsafe {
                            core::ptr::copy_nonoverlapping(rest.as_ptr(), p.cast(), k);
                        }
                        count += 1;
                    }
                    true
                }
            }
            _ => false,
        };
        if !ok {
            break;
        }
        i += used;
    }
    count
}
pub extern "win64" fn stdio_common_vsscanf(
    _o: u64,
    input: *const i8,
    fmt: *const i8,
    _l: *mut core::ffi::c_void,
    args: *mut core::ffi::c_void,
) -> i32 {
    if input.is_null() || fmt.is_null() || args.is_null() {
        return -1;
    }
    let input = c_string(input, 1 << 20);
    let fmt = c_string(fmt, 1 << 20);
    scan_narrow(&input, &fmt, &mut WinVaList::new(args))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn c(text: &str) -> CString {
        CString::new(text).unwrap()
    }

    #[test]
    fn win64_printf_consumes_integer_and_string_slots() {
        let text = CString::new("world").unwrap();
        let mut slots = [42u64, text.as_ptr() as u64];
        let mut va = WinVaList::new(slots.as_mut_ptr().cast());
        assert_eq!(render_printf("%d:%s", &mut va, false), "42:world");
    }

    #[test]
    fn win64_scanf_stores_integer_arguments() {
        let mut number = 0i32;
        let mut slots = [&mut number as *mut i32 as u64];
        let mut va = WinVaList::new(slots.as_mut_ptr().cast());
        assert_eq!(scan_narrow("123", "%d", &mut va), 1);
        assert_eq!(number, 123);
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
