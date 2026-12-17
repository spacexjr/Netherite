//! Graphics layer for Netherite (D3D11/12/DXGI -> Vulkan).
//!
//! provenance: reimplemented — evidence: docs/adr (graphics priority Vulkan),
//! AGENTS.md §9.
//!
//! This crate is a scaffold: it probes the Vulkan loader (`libvulkan.so.1`)
//! at runtime and reports availability, but does not yet translate D3D calls.
//! Every rendering operation returns [`GraphicsError::NotImplemented`] until
//! the corresponding D3D resource is mapped. No silent success.

use std::ffi::{c_char, c_void, CStr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphicsError {
    VulkanLoaderMissing,
    VulkanSymbolMissing(&'static str),
    VulkanCallFailed(i32),
    NotImplemented(&'static str),
}

impl std::fmt::Display for GraphicsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GraphicsError::VulkanLoaderMissing => write!(f, "libvulkan.so.1 not found"),
            GraphicsError::VulkanSymbolMissing(s) => write!(f, "missing Vulkan symbol: {}", s),
            GraphicsError::VulkanCallFailed(c) => write!(f, "Vulkan call failed: {}", c),
            GraphicsError::NotImplemented(s) => write!(f, "not implemented: {}", s),
        }
    }
}

impl std::error::Error for GraphicsError {}

extern "C" {
    fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> i32;
}

const RTLD_NOW: i32 = 2;
const RTLD_LOCAL: i32 = 0;

/// Opaque handle to a loaded Vulkan loader.
pub struct VulkanLoader {
    handle: *mut c_void,
}

impl VulkanLoader {
    /// Try to load `libvulkan.so.1` and resolve `vkCreateInstance`.
    pub fn load() -> Result<Self, GraphicsError> {
        let handle = unsafe { dlopen(b"libvulkan.so.1\0".as_ptr() as *const c_char, RTLD_NOW | RTLD_LOCAL) };
        if handle.is_null() {
            return Err(GraphicsError::VulkanLoaderMissing);
        }
        let sym = unsafe { dlsym(handle, b"vkCreateInstance\0".as_ptr() as *const c_char) };
        if sym.is_null() {
            unsafe { dlclose(handle); }
            return Err(GraphicsError::VulkanSymbolMissing("vkCreateInstance"));
        }
        Ok(Self { handle })
    }

    /// Report whether the loader is available (does not create an instance).
    pub fn available(&self) -> bool {
        !self.handle.is_null()
    }
}

impl Drop for VulkanLoader {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { dlclose(self.handle); }
            self.handle = std::ptr::null_mut();
        }
    }
}

/// High-level graphics context. Rendering is not yet implemented.
pub struct GraphicsContext {
    _loader: VulkanLoader,
}

impl GraphicsContext {
    pub fn new() -> Result<Self, GraphicsError> {
        let loader = VulkanLoader::load()?;
        Ok(Self { _loader: loader })
    }

    pub fn present(&self) -> Result<(), GraphicsError> {
        Err(GraphicsError::NotImplemented("present"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vulkan_loader_probe_does_not_panic() {
        // Either succeeds or fails explicitly; never panics.
        let _ = VulkanLoader::load();
    }

    #[test]
    fn graphics_context_reports_not_implemented() {
        if let Ok(ctx) = GraphicsContext::new() {
            assert!(matches!(ctx.present(), Err(GraphicsError::NotImplemented(_))));
        }
    }
}