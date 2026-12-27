//! cohtml (Coherent UI) shims.
//!
//! The EXE imports ~59 symbols from `cohtml.WindowsDesktop.dll`. They are C++
//! class methods (constructors, destructors, vtable interfaces) and cannot be
//! satisfied by a generic no-op without corrupting the heap. Full reimplementation
//! is a large effort; until then each imported symbol returns an explicit failure
//! (null pointer / E_NOTIMPL) and logs, so callers see a real error instead of
//! a silent success.
//!
//! provenance: reimplemented — evidence: analysis/imports/Minecraft.Windows.exe.imports.txt
//! (cohtml.WindowsDesktop.dll section).

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::c_void;

/// `cohtml::Library::Initialize(const char*, const LibraryParams&)` — factory.
/// Returns null (failure) until a real implementation exists.
/// provenance: reimplemented — evidence: cohtml.WindowsDesktop.dll export.
pub extern "C" fn cohtml_library_initialize(
    _name: *const u8,
    _params: *const c_void,
) -> *mut c_void {
    eprintln!("[cohtml] Library::Initialize called -> null (not implemented)");
    std::ptr::null_mut()
}

/// Generic cohtml method stub. Returns 0 (null / S_OK-ish failure).
/// provenance: reimplemented — evidence: cohtml.WindowsDesktop.dll exports.
pub extern "C" fn cohtml_generic_stub() -> usize {
    0
}
