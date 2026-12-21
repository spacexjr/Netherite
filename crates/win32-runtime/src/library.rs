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
    load_library_a_by_name(&s)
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
    let s = read_wide(name);
    eprintln!("[win32] LoadLibraryExW({:?})", s);
    match s {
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
    load_app_dll(s)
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
    // Search loaded app modules.
    let mods = LOADED_MODULES.lock().unwrap();
    for m in mods.iter() {
        if m.base == module || module == 0 {
            // by name
            for e in &m.exports {
                if e.name.as_deref() == Some(symbol.as_str()) {
                    return m.base + e.rva as usize;
                }
            }
            // by ordinal: symbol like "#123"
            if let Some(ord_str) = symbol.strip_prefix('#') {
                if let Ok(ord) = ord_str.parse::<u32>() {
                    for e in &m.exports {
                        if e.ordinal == ord as u32 {
                            return m.base + e.rva as usize;
                        }
                    }
                }
            }
        }
    }
    // If module handle not matched, search all modules by name.
    if module != 0 {
        for m in mods.iter() {
            for e in &m.exports {
                if e.name.as_deref() == Some(symbol.as_str()) {
                    return m.base + e.rva as usize;
                }
            }
        }
    }
    eprintln!("[netherite] GetProcAddress(0x{module:x}, {symbol}): not found");
    0
}

pub extern "win64" fn free_library(module: usize) -> i32 {
    // Native modules
    {
        let mut m = NATIVE_MODULES.lock().unwrap();
        if let Some(i) = m.iter().position(|(c, _)| *c == module) {
            m.remove(i);
            return 1;
        }
    }
    // Loaded app modules
    let mut mods = LOADED_MODULES.lock().unwrap();
    if let Some(i) = mods.iter().position(|m| m.base == module) {
        // Call DllMain detach
        let m = &mods[i];
        if let Some(img) = &m.image {
            // entry point
        }
        mods.remove(i);
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// App DLL loader (PE mapping via pe-loader).
// ---------------------------------------------------------------------------

use std::path::{Path, PathBuf};

static GAME_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn set_game_dir(dir: PathBuf) {
    *GAME_DIR.lock().unwrap() = Some(dir);
}

fn game_dir() -> Option<PathBuf> {
    GAME_DIR.lock().unwrap().clone()
}

struct SendImage(pe_loader::MappedImage);
unsafe impl Send for SendImage {}
unsafe impl Sync for SendImage {}

struct LoadedModule {
    name: String,
    base: usize,
    exports: Vec<pe_analyzer::ExportSymbol>,
    image: Option<SendImage>,
}

static LOADED_MODULES: Mutex<Vec<LoadedModule>> = Mutex::new(Vec::new());

fn find_dll(name: &str) -> Option<PathBuf> {
    // Absolute path?
    let p = Path::new(name);
    if p.is_absolute() && p.is_file() {
        return Some(p.to_path_buf());
    }
    // Search game dir.
    if let Some(dir) = game_dir() {
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    // Search exe dir / cwd.
    for base in [
        std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_path_buf)),
        std::env::current_dir().ok(),
    ] {
        if let Some(b) = base {
            let cand = b.join(name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    // System paths.
    for sp in ["/usr/lib64", "/usr/lib", "/lib64", "/lib"] {
        let cand = Path::new(sp).join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

pub fn load_app_dll(name: &str) -> usize {
    // Prefer a real on-disk PE when one exists, even for libraries that are
    // otherwise treated as native (e.g. xgameruntime, windowsappruntime), so
    // the genuine DLL from the game dir is mapped instead of a synthetic
    // handle. Fall back to a synthetic handle only when no file is found or
    // the file cannot be mapped.
    if let Some(path) = find_dll(name) {
        // Continue into the PE-mapping path below.
        let _ = path;
    } else if is_native_library(name) {
        let mut m = NATIVE_MODULES.lock().unwrap();
        if let Some((h, _)) = m.iter().find(|(_, x)| x.eq_ignore_ascii_case(name)) {
            return *h;
        }
        let h = Box::into_raw(Box::new(0u8)) as usize;
        m.push((h, name.to_string()));
        return h;
    } else {
        eprintln!(
            "[netherite] LoadLibrary({}): not found as file, synthetic handle",
            name
        );
        let mut m = NATIVE_MODULES.lock().unwrap();
        if let Some((h, _)) = m.iter().find(|(_, x)| x.eq_ignore_ascii_case(name)) {
            return *h;
        }
        let h = Box::into_raw(Box::new(0u8)) as usize;
        m.push((h, name.to_string()));
        return h;
    }
    let path = match find_dll(name) {
        Some(p) => p,
        None => {
            // Not found as a file: treat as a (possibly system) native DLL
            // with a synthetic handle, mirroring LoadLibraryA for native libs.
            eprintln!(
                "[netherite] LoadLibrary({}): not found as file, synthetic handle",
                name
            );
            let mut m = NATIVE_MODULES.lock().unwrap();
            if let Some((h, _)) = m.iter().find(|(_, x)| x.eq_ignore_ascii_case(name)) {
                return *h;
            }
            let h = Box::into_raw(Box::new(0u8)) as usize;
            m.push((h, name.to_string()));
            return h;
        }
    };
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("[netherite] LoadLibrary({}): read error: {}", name, e);
            return 0;
        }
    };
    let info = match pe_analyzer::parse_bytes(path.clone(), &bytes) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("[netherite] LoadLibrary({}): parse error: {}", name, e);
            return 0;
        }
    };
    // Map the image, resolving imports recursively.
    let resolver = |lib: &str, func: &pe_analyzer::ImportedFunction| -> Option<u64> {
        // Resolve native imports via NativeImports.
        if let Some(sym) = func.name.as_deref() {
            if let Some(addr) = crate::NativeImports::new().resolve(lib, sym) {
                return Some(addr);
            }
            if let Some(addr) = crate::implementation_address(sym) {
                return Some(addr as u64);
            }
        }
        // App DLL dependency.
        if !is_native_library(lib) {
            let h = load_app_dll(lib);
            if h != 0 {
                if let Some(sym) = func.name.as_deref() {
                    let mods = LOADED_MODULES.lock().unwrap();
                    for m in mods.iter() {
                        if m.base == h {
                            for e in &m.exports {
                                if e.name.as_deref() == Some(sym) {
                                    return Some((m.base + e.rva as usize) as u64);
                                }
                            }
                        }
                    }
                }
                if let Some(ord) = func.ordinal {
                    let mods = LOADED_MODULES.lock().unwrap();
                    for m in mods.iter() {
                        if m.base == h {
                            for e in &m.exports {
                                if e.ordinal == ord as u32 {
                                    return Some((m.base + e.rva as usize) as u64);
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    };
    let mapped = match pe_loader::MappedImage::map(&info, &bytes, resolver) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("[netherite] LoadLibrary({}): map error: {}", name, e);
            return 0;
        }
    };
    let base = mapped.base() as usize;
    let exports = info.exports.clone();
    // Register.
    {
        let mut mods = LOADED_MODULES.lock().unwrap();
        mods.push(LoadedModule {
            name: name.to_string(),
            base,
            exports,
            image: Some(SendImage(mapped)),
        });
    }
    // Call DllMain if DLL.
    let is_dll = info.characteristics & 0x2000 != 0;
    if is_dll && info.entry_point_rva != 0 {
        // DllMain invocation disabled for now: many game DLLs require a fully
        // initialized runtime and crash on DLL_PROCESS_ATTACH. Mapping alone is
        // sufficient for import resolution; DllMain can be re-enabled later.
        eprintln!(
            "[netherite] LoadLibrary({}): skipping DllMain at 0x{:x}",
            name,
            base + info.entry_point_rva as usize
        );
    }
    eprintln!("[netherite] LoadLibrary({}): mapped at 0x{:x}", name, base);
    base
}
