//! Module registry backing `LoadLibraryA`/`GetProcAddress`.
//!
//! `kernelbase.dll`, `kernel32.dll`, `ntdll.dll` and the api-sets are Windows
//! system libraries. Their real implementation here is `win32-runtime`, so a
//! load returns a stable handle tagged as native and `GetProcAddress` resolves
//! the symbol in the implementation table. Unknown symbols return null, which
//! is Win32's documented "not found" result, never a fake success.
//!
//! Application DLLs that live in the game folder are not loaded yet: the
//! loader returns null and logs the name so the next step is explicit.
//!
//! provenance: reimplemented — evidence: Win32 load-library semantics and the
//! `kernelbase.dll` request from the CRT TLS callback.

use std::ffi::CStr;
use std::sync::Mutex;

/// Live native module handles: `(handle, lower-case name)`.
static NATIVE_MODULES: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());

/// Whether a name is answered by `win32-runtime` instead of a file.
pub fn is_native_library(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("kernel32")
        || name.starts_with("kernelbase")
        || name.starts_with("ntdll")
        || name.starts_with("api-ms-win-core-")
        || name.starts_with("api-ms-win-crt-")
        || name.starts_with("ucrtbase")
        || name.starts_with("msvcrt")
        || name.starts_with("mallocredirect")
        || name.starts_with("msvcp140")
        || name.starts_with("vcruntime140")
}

fn handle_name(handle: usize) -> Option<String> {
    NATIVE_MODULES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .find(|(candidate, _)| *candidate == handle)
        .map(|(_, name)| name.clone())
}

/// `LoadLibraryA`/`LoadLibraryW` implementation.
pub fn load(name: &str) -> usize {
    if !is_native_library(name) {
        eprintln!(
            "[netherite] LoadLibrary(\"{name}\"): application DLL loader not implemented yet"
        );
        return 0;
    }
    let mut modules = NATIVE_MODULES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((handle, _)) = modules
        .iter()
        .find(|(_, module)| module.eq_ignore_ascii_case(name))
    {
        return *handle;
    }
    // A leaked byte gives a stable, non-null handle that cannot collide with a
    // mapped PE base. The allocation is intentional and process-lifetime.
    let handle = Box::into_raw(Box::new(0u8)) as usize;
    modules.push((handle, name.to_ascii_lowercase()));
    handle
}

/// `GetProcAddress` implementation. Returns 0 when the symbol is unknown.
pub fn get_proc_address(handle: usize, symbol: &str) -> usize {
    let Some(module_name) = handle_name(handle) else {
        return 0;
    };
    match crate::implementation_address(symbol) {
        Some(address) => address as usize,
        None => {
            eprintln!(
                "[netherite] UNIMPLEMENTED export {module_name}!{symbol} requested by GetProcAddress"
            );
            0
        }
    }
}

/// Read a C string passed by the PE (null-safe).
// `from_ptr` is only reached after the null check and the caller owns the
// Windows-provided string; the function itself has no Rust-side preconditions.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn read_ansi(pointer: *const std::ffi::c_char) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    // SAFETY: the caller passes a NUL-terminated ANSI string.
    Some(
        unsafe { CStr::from_ptr(pointer) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// `FreeLibrary` for native modules: drop the handle from the registry.
///
/// The backing runtime is permanent, but the handle stops resolving after
/// `FreeLibrary`, matching the documented lifetime of an `HMODULE`.
pub fn free(handle: usize) -> i32 {
    let mut modules = NATIVE_MODULES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(position) = modules
        .iter()
        .position(|(candidate, _)| *candidate == handle)
    {
        modules.remove(position);
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_libraries_are_recognised() {
        assert!(is_native_library("kernelbase.dll"));
        assert!(is_native_library("KERNEL32.dll"));
        assert!(is_native_library("api-ms-win-core-sysinfo-l1-1-0.dll"));
        assert!(!is_native_library("fmod.dll"));
        assert!(!is_native_library("Minecraft.Windows.exe"));
    }

    #[test]
    fn load_returns_a_stable_handle_and_get_proc_finds_symbols() {
        let first = load("kernelbase.dll");
        assert_ne!(first, 0);
        assert_eq!(load("KERNELBASE.DLL"), first);
        assert_ne!(get_proc_address(first, "GetTickCount"), 0);
        assert_eq!(get_proc_address(first, "DefinitelyNotAnExport"), 0);
    }

    #[test]
    fn unknown_application_dll_returns_null() {
        assert_eq!(load("fmod.dll"), 0);
    }
}
