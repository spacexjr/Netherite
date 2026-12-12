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

pub extern "win64" fn load_library_w(name: *const u16) -> usize {
    // App DLLs not loadable yet via this path; return null.
    0
}

pub extern "win64" fn get_proc_address(module: usize, name: *const std::ffi::c_char) -> usize {
    // For now, return null - the explicit-failure stub will handle this.
    eprintln!("[netherite] GetProcAddress: not yet implemented for app DLLs");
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
