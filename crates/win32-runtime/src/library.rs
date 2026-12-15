//! Minimal LoadLibrary/GetProcAddress registry.
//! System DLLs return a stable handle; app DLLs return null (explicit-failure stub).

use std::ffi::CStr;
use std::sync::Mutex;

static NATIVE_MODULES: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());

fn is_native_library(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("kernel32")
        || n.starts_with("kernelbase")
        || n.starts_with("ntdll")
        || n.starts_with("api-ms-win-core-")
        || n.starts_with("api-ms-win-crt-")
        || n.starts_with("ucrtbase")
        || n.starts_with("msvcrt")
        || n.starts_with("mallocredirect")
        || n.starts_with("xgameruntime")
        || n.starts_with("microsoft.windowsappruntime")
        || n.starts_with("msvcp140")
        || n.starts_with("vcruntime140")
}

pub fn read_ansi(p: *const std::ffi::c_char) -> Option<String> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
    }
}

pub extern "win64" fn load_library_a(name: *const std::ffi::c_char) -> usize {
    let s = if name.is_null() {
        "<null>".into()
    } else {
        unsafe { CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned()
    };
    if is_native_library(&s) {
        let mut m = NATIVE_MODULES.lock().unwrap();
        if let Some((h, _)) = m.iter().find(|(_, x)| x.eq_ignore_ascii_case(&s)) {
            return *h;
        }
        let h = Box::into_raw(Box::new(0u8)) as usize;
        m.push((h, s));
        h
    } else {
        eprintln!("[netherite] LoadLibrary({}): app DLL not loaded yet", s);
        0
    }
}

fn read_wide(p: *const u16) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let mut len = 0usize;
    unsafe {
        while *p.add(len) != 0 {
            len += 1;
        }
        Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)))
    }
}

pub extern "win64" fn load_library_w(name: *const u16) -> usize {
    match read_wide(name) {
        Some(s) => load_library_a_by_name(&s),
        None => 0,
    }
}

/// `HMODULE LoadLibraryExW(LPCWSTR, HANDLE, DWORD)`
///
/// Routes through the same registry as `LoadLibraryA`/`W`. App DLLs are not
/// loadable yet; the requested name is logged so the next blocker is visible.
pub extern "win64" fn load_library_ex_w(name: *const u16, _file: usize, _flags: u32) -> usize {
    match read_wide(name) {
        Some(s) => load_library_a_by_name(&s),
        None => 0,
    }
}

/// `HMODULE LoadLibraryExA(LPCSTR, HANDLE, DWORD)`
pub extern "win64" fn load_library_ex_a(
    name: *const std::ffi::c_char,
    _file: usize,
    _flags: u32,
) -> usize {
    match read_ansi(name) {
        Some(s) => load_library_a_by_name(&s),
        None => 0,
    }
}

fn load_library_a_by_name(s: &str) -> usize {
    if is_native_library(s) {
        let mut m = NATIVE_MODULES.lock().unwrap();
        if let Some((h, _)) = m.iter().find(|(_, x)| x.eq_ignore_ascii_case(s)) {
            return *h;
        }
        let h = Box::into_raw(Box::new(0u8)) as usize;
        m.push((h, s.to_string()));
        h
    } else {
        eprintln!("[netherite] LoadLibraryExW({s}): app DLL not loaded yet");
        0
    }
}

/// Base address of the mapped main executable. `HMODULE` is the module base on
/// Windows, so this must be the real mapped image address, not a synthetic
/// constant.
static MAIN_MODULE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Record the main executable's mapped base. Called by the launcher after the
/// image has been mapped.
pub fn set_main_module(base: usize) {
    MAIN_MODULE.store(base, std::sync::atomic::Ordering::SeqCst);
}

fn main_module_handle() -> usize {
    MAIN_MODULE.load(std::sync::atomic::Ordering::SeqCst)
}

/// `HMODULE GetModuleHandleW(LPCWSTR lpModuleName)`
pub extern "win64" fn get_module_handle_w(name: *const u16) -> usize {
    match read_wide(name) {
        // Null/empty means "the main executable".
        Some(s) if !s.is_empty() => lookup_module(&s),
        _ => main_module_handle(),
    }
}

/// `HMODULE GetModuleHandleA(LPCSTR lpModuleName)`
pub extern "win64" fn get_module_handle_a(name: *const std::ffi::c_char) -> usize {
    match read_ansi(name) {
        Some(s) if !s.is_empty() => lookup_module(&s),
        _ => main_module_handle(),
    }
}

/// `BOOL GetModuleHandleExW(DWORD dwFlags, LPCWSTR lpModuleName, HMODULE* phModule)`
pub extern "win64" fn get_module_handle_ex_w(
    _flags: u32,
    name: *const u16,
    out: *mut usize,
) -> i32 {
    let handle = get_module_handle_w(name);
    if out.is_null() {
        return 0;
    }
    // SAFETY: the caller passes a writable `HMODULE*` per the Win32 contract.
    unsafe {
        *out = handle;
    }
    if handle == 0 {
        0
    } else {
        1
    }
}

fn lookup_module(name: &str) -> usize {
    let m = NATIVE_MODULES.lock().unwrap();
    m.iter()
        .find(|(_, n)| n.eq_ignore_ascii_case(name))
        .map(|(h, _)| *h)
        .unwrap_or(0)
}

pub extern "win64" fn get_proc_address(module: usize, name: *const std::ffi::c_char) -> usize {
    let symbol = read_ansi(name).unwrap_or_else(|| "<null>".to_string());
    // Prefer a real implementation when we have one, regardless of module.
    if let Some(addr) = crate::NativeImports::new().resolve("", &symbol) {
        return addr as usize;
    }
    // Native modules registered by LoadLibrary: resolve via implementation_address.
    if let Some(addr) = crate::implementation_address(&symbol) {
        return addr as usize;
    }
    eprintln!("[netherite] GetProcAddress(0x{module:x}, {symbol}): not implemented for app DLLs");
    0
}

pub extern "win64" fn free_library(module: usize) -> i32 {
    let mut m = NATIVE_MODULES.lock().unwrap();
    if let Some(i) = m.iter().position(|(c, _)| *c == module) {
        m.remove(i);
        1
    } else {
        0
    }
}
