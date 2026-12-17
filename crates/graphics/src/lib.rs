//! Graphics layer for Netherite (D3D11/12/DXGI -> Vulkan).
//!
//! provenance: reimplemented — evidence: docs/adr (graphics priority Vulkan),
//! AGENTS.md §9.
//!
//! This crate implements the Vulkan bootstrap (instance, physical device
//! enumeration, logical device + queue) using the system loader. D3D resource
//! translation is not implemented: every D3D-facing operation returns
//! [`GraphicsError::NotImplemented`]. No silent success.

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

// Minimal Vulkan types (opaque handles as u64).
type VkInstance = u64;
type VkPhysicalDevice = u64;
type VkDevice = u64;
type VkQueue = u64;
type VkResult = i32;
const VK_SUCCESS: VkResult = 0;

#[repr(C)]
struct VkApplicationInfo {
    s_type: i32,
    p_next: *const c_void,
    p_application_name: *const c_char,
    application_version: u32,
    p_engine_name: *const c_char,
    engine_version: u32,
    api_version: u32,
}

#[repr(C)]
struct VkInstanceCreateInfo {
    s_type: i32,
    p_next: *const c_void,
    flags: u32,
    p_application_info: *const VkApplicationInfo,
    enabled_layer_count: u32,
    pp_enabled_layer_names: *const *const c_char,
    enabled_extension_count: u32,
    pp_enabled_extension_names: *const *const c_char,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct VkQueueFamilyProperties {
    queue_flags: u32,
    queue_count: u32,
    timestamp_valid_bits: u32,
    min_image_transfer_granularity: [u32; 3],
}

/// Loaded Vulkan entry points.
struct VulkanFns {
    handle: *mut c_void,
    create_instance: unsafe extern "C" fn(*const VkInstanceCreateInfo, *const c_void, *mut VkInstance) -> VkResult,
    destroy_instance: unsafe extern "C" fn(VkInstance, *const c_void),
    enumerate_physical_devices: unsafe extern "C" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult,
    get_physical_device_properties: unsafe extern "C" fn(VkPhysicalDevice, *mut c_void),
    create_device: unsafe extern "C" fn(VkPhysicalDevice, *const c_void, *const c_void, *mut VkDevice) -> VkResult,
    destroy_device: unsafe extern "C" fn(VkDevice, *const c_void),
    get_device_queue: unsafe extern "C" fn(VkDevice, u32, u32, *mut VkQueue),
    enumerate_instance_extension_properties: unsafe extern "C" fn(*const c_char, *mut u32, *mut c_void) -> VkResult,
}

impl VulkanFns {
    fn load() -> Result<Self, GraphicsError> {
        let handle = unsafe { dlopen(b"libvulkan.so.1\0".as_ptr() as *const c_char, RTLD_NOW | RTLD_LOCAL) };
        if handle.is_null() {
            return Err(GraphicsError::VulkanLoaderMissing);
        }
        macro_rules! sym {
            ($name:literal, $ty:ty) => {{
                let p = unsafe { dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char) };
                if p.is_null() {
                    unsafe { dlclose(handle); }
                    return Err(GraphicsError::VulkanSymbolMissing($name));
                }
                unsafe { std::mem::transmute::<*mut c_void, $ty>(p) }
            }};
        }
        Ok(Self {
            handle,
            create_instance: sym!("vkCreateInstance", unsafe extern "C" fn(*const VkInstanceCreateInfo, *const c_void, *mut VkInstance) -> VkResult),
            destroy_instance: sym!("vkDestroyInstance", unsafe extern "C" fn(VkInstance, *const c_void)),
            enumerate_physical_devices: sym!("vkEnumeratePhysicalDevices", unsafe extern "C" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult),
            get_physical_device_properties: sym!("vkGetPhysicalDeviceProperties", unsafe extern "C" fn(VkPhysicalDevice, *mut c_void)),
            create_device: sym!("vkCreateDevice", unsafe extern "C" fn(VkPhysicalDevice, *const c_void, *const c_void, *mut VkDevice) -> VkResult),
            destroy_device: sym!("vkDestroyDevice", unsafe extern "C" fn(VkDevice, *const c_void)),
            get_device_queue: sym!("vkGetDeviceQueue", unsafe extern "C" fn(VkDevice, u32, u32, *mut VkQueue)),
            enumerate_instance_extension_properties: sym!("vkEnumerateInstanceExtensionProperties", unsafe extern "C" fn(*const c_char, *mut u32, *mut c_void) -> VkResult),
        })
    }
}

impl Drop for VulkanFns {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { dlclose(self.handle); }
            self.handle = std::ptr::null_mut();
        }
    }
}

/// Vulkan context: instance + first physical device + logical device + queue.
pub struct GraphicsContext {
    fns: VulkanFns,
    instance: VkInstance,
    physical_device: VkPhysicalDevice,
    device: VkDevice,
    queue: VkQueue,
}

impl GraphicsContext {
    pub fn new() -> Result<Self, GraphicsError> {
        let fns = VulkanFns::load()?;

        let app_info = VkApplicationInfo {
            s_type: 0, // VK_STRUCTURE_TYPE_APPLICATION_INFO
            p_next: std::ptr::null(),
            p_application_name: b"Netherite\0".as_ptr() as *const c_char,
            application_version: 0,
            p_engine_name: b"Netherite\0".as_ptr() as *const c_char,
            engine_version: 0,
            api_version: (1 << 22) | (3 << 12), // Vulkan 1.3
        };
        let create_info = VkInstanceCreateInfo {
            s_type: 1, // VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            p_application_info: &app_info,
            enabled_layer_count: 0,
            pp_enabled_layer_names: std::ptr::null(),
            enabled_extension_count: 0,
            pp_enabled_extension_names: std::ptr::null(),
        };
        let mut instance: VkInstance = 0;
        let r = unsafe { (fns.create_instance)(&create_info, std::ptr::null(), &mut instance) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }

        // Enumerate physical devices.
        let mut count: u32 = 0;
        let r = unsafe { (fns.enumerate_physical_devices)(instance, &mut count, std::ptr::null_mut()) };
        if r != VK_SUCCESS || count == 0 {
            unsafe { (fns.destroy_instance)(instance, std::ptr::null()); }
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let mut devices = vec![0u64; count as usize];
        let r = unsafe { (fns.enumerate_physical_devices)(instance, &mut count, devices.as_mut_ptr()) };
        if r != VK_SUCCESS {
            unsafe { (fns.destroy_instance)(instance, std::ptr::null()); }
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let physical_device = devices[0];

        // Create logical device with a single queue (queue family 0).
        // VkDeviceCreateInfo is complex; use a minimal zeroed struct with queue create info.
        // For simplicity, pass null device create info is invalid; instead use a
        // minimal struct. We'll attempt and report failure explicitly.
        let mut device: VkDevice = 0;
        // Minimal device create info: sType=3 (VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO), queueCreateInfoCount=1
        // We need a VkDeviceQueueCreateInfo. Build manually.
        #[repr(C)]
        struct VkDeviceQueueCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            queue_family_index: u32,
            queue_count: u32,
            p_queue_priorities: *const f32,
        }
        let priority: f32 = 1.0;
        let qci = VkDeviceQueueCreateInfo {
            s_type: 2, // VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            queue_family_index: 0,
            queue_count: 1,
            p_queue_priorities: &priority,
        };
        #[repr(C)]
        struct VkDeviceCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            queue_create_info_count: u32,
            p_queue_create_infos: *const VkDeviceQueueCreateInfo,
            enabled_layer_count: u32,
            pp_enabled_layer_names: *const *const c_char,
            enabled_extension_count: u32,
            pp_enabled_extension_names: *const *const c_char,
            p_enabled_features: *const c_void,
        }
        let dci = VkDeviceCreateInfo {
            s_type: 3, // VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            queue_create_info_count: 1,
            p_queue_create_infos: &qci,
            enabled_layer_count: 0,
            pp_enabled_layer_names: std::ptr::null(),
            enabled_extension_count: 0,
            pp_enabled_extension_names: std::ptr::null(),
            p_enabled_features: std::ptr::null(),
        };
        let r = unsafe { (fns.create_device)(physical_device, &dci as *const _ as *const c_void, std::ptr::null(), &mut device) };
        if r != VK_SUCCESS {
            unsafe { (fns.destroy_instance)(instance, std::ptr::null()); }
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let mut queue: VkQueue = 0;
        unsafe { (fns.get_device_queue)(device, 0, 0, &mut queue); }

        Ok(Self {
            fns,
            instance,
            physical_device,
            device,
            queue,
        })
    }

    pub fn present(&self) -> Result<(), GraphicsError> {
        Err(GraphicsError::NotImplemented("present (needs surface + swapchain)"))
    }

    pub fn physical_device(&self) -> u64 {
        self.physical_device
    }
}

impl Drop for GraphicsContext {
    fn drop(&mut self) {
        unsafe {
            (self.fns.destroy_device)(self.device, std::ptr::null());
            (self.fns.destroy_instance)(self.instance, std::ptr::null());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_context_creates_instance() {
        // May fail in headless CI; either way must not panic.
        let r = GraphicsContext::new();
        if let Ok(ctx) = r {
            assert_ne!(ctx.physical_device(), 0);
            assert!(matches!(ctx.present(), Err(GraphicsError::NotImplemented(_))));
        }
    }
}