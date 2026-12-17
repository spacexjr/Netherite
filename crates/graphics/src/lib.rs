//! Graphics layer for Netherite (D3D11/12/DXGI -> Vulkan).
//!
//! provenance: reimplemented — evidence: docs/adr (graphics priority Vulkan),
//! AGENTS.md §9.
//!
//! Vulkan bootstrap (instance, physical device, logical device, queue) plus
//! an optional X11 window + VK_KHR_xlib_surface. D3D resource translation is
//! not implemented: D3D-facing operations return
//! [`GraphicsError::NotImplemented`]. No silent success.

use std::ffi::{c_char, c_void, CStr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphicsError {
    VulkanLoaderMissing,
    VulkanSymbolMissing(&'static str),
    VulkanCallFailed(i32),
    X11Missing,
    X11SymbolMissing(&'static str),
    NotImplemented(&'static str),
}

impl std::fmt::Display for GraphicsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GraphicsError::VulkanLoaderMissing => write!(f, "libvulkan.so.1 not found"),
            GraphicsError::VulkanSymbolMissing(s) => write!(f, "missing Vulkan symbol: {}", s),
            GraphicsError::VulkanCallFailed(c) => write!(f, "Vulkan call failed: {}", c),
            GraphicsError::X11Missing => write!(f, "libX11.so.6 not found"),
            GraphicsError::X11SymbolMissing(s) => write!(f, "missing X11 symbol: {}", s),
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

type VkInstance = u64;
type VkPhysicalDevice = u64;
type VkDevice = u64;
type VkQueue = u64;
type VkSurfaceKHR = u64;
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
struct VkXlibSurfaceCreateInfoKHR {
    s_type: i32,
    p_next: *const c_void,
    flags: u32,
    dpy: *mut c_void,
    window: u64,
}

// X11 opaque types.
type Display = *mut c_void;
type Window = u64;

struct X11Fns {
    handle: *mut c_void,
    open_display: unsafe extern "C" fn(*const c_char) -> Display,
    default_screen: unsafe extern "C" fn(Display) -> i32,
    root_window: unsafe extern "C" fn(Display, i32) -> Window,
    create_simple_window: unsafe extern "C" fn(Display, Window, i32, i32, u32, u32, u32, u64, u64) -> Window,
    map_window: unsafe extern "C" fn(Display, Window) -> i32,
    destroy_window: unsafe extern "C" fn(Display, Window) -> i32,
    close_display: unsafe extern "C" fn(Display) -> i32,
    flush: unsafe extern "C" fn(Display) -> i32,
}

impl X11Fns {
    fn load() -> Result<Self, GraphicsError> {
        // Try system path first, then a known flatpak runtime path.
        let paths: [&[u8]; 2] = [b"libX11.so.6\0", b"/usr/lib64/libX11.so.6\0"];
        let mut handle: *mut c_void = std::ptr::null_mut();
        for p in &paths {
            handle = unsafe { dlopen(p.as_ptr() as *const c_char, RTLD_NOW | RTLD_LOCAL) };
            if !handle.is_null() { break; }
        }
        if handle.is_null() {
            return Err(GraphicsError::X11Missing);
        }
        macro_rules! xsym {
            ($name:literal, $ty:ty) => {{
                let p = unsafe { dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char) };
                if p.is_null() {
                    unsafe { dlclose(handle); }
                    return Err(GraphicsError::X11SymbolMissing($name));
                }
                unsafe { std::mem::transmute::<*mut c_void, $ty>(p) }
            }};
        }
        Ok(Self {
            handle,
            open_display: xsym!("XOpenDisplay", unsafe extern "C" fn(*const c_char) -> Display),
            default_screen: xsym!("XDefaultScreen", unsafe extern "C" fn(Display) -> i32),
            root_window: xsym!("XRootWindow", unsafe extern "C" fn(Display, i32) -> Window),
            create_simple_window: xsym!("XCreateSimpleWindow", unsafe extern "C" fn(Display, Window, i32, i32, u32, u32, u32, u64, u64) -> Window),
            map_window: xsym!("XMapWindow", unsafe extern "C" fn(Display, Window) -> i32),
            destroy_window: xsym!("XDestroyWindow", unsafe extern "C" fn(Display, Window) -> i32),
            close_display: xsym!("XCloseDisplay", unsafe extern "C" fn(Display) -> i32),
            flush: xsym!("XFlush", unsafe extern "C" fn(Display) -> i32),
        })
    }
}

impl Drop for X11Fns {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { dlclose(self.handle); }
            self.handle = std::ptr::null_mut();
        }
    }
}

struct VulkanFns {
    handle: *mut c_void,
    create_instance: unsafe extern "C" fn(*const VkInstanceCreateInfo, *const c_void, *mut VkInstance) -> VkResult,
    destroy_instance: unsafe extern "C" fn(VkInstance, *const c_void),
    enumerate_physical_devices: unsafe extern "C" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult,
    create_device: unsafe extern "C" fn(VkPhysicalDevice, *const c_void, *const c_void, *mut VkDevice) -> VkResult,
    destroy_device: unsafe extern "C" fn(VkDevice, *const c_void),
    get_device_queue: unsafe extern "C" fn(VkDevice, u32, u32, *mut VkQueue),
    create_xlib_surface: Option<unsafe extern "C" fn(VkInstance, *const VkXlibSurfaceCreateInfoKHR, *const c_void, *mut VkSurfaceKHR) -> VkResult>,
    destroy_surface: Option<unsafe extern "C" fn(VkInstance, VkSurfaceKHR, *const c_void)>,
}

impl VulkanFns {
    fn load(want_xlib_surface: bool) -> Result<Self, GraphicsError> {
        let handle = unsafe { dlopen(b"libvulkan.so.1\0".as_ptr() as *const c_char, RTLD_NOW | RTLD_LOCAL) };
        if handle.is_null() {
            return Err(GraphicsError::VulkanLoaderMissing);
        }
        macro_rules! vsym {
            ($name:literal, $ty:ty) => {{
                let p = unsafe { dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char) };
                if p.is_null() {
                    unsafe { dlclose(handle); }
                    return Err(GraphicsError::VulkanSymbolMissing($name));
                }
                unsafe { std::mem::transmute::<*mut c_void, $ty>(p) }
            }};
        }
        let create_xlib_surface = if want_xlib_surface {
            let p = unsafe { dlsym(handle, b"vkCreateXlibSurfaceKHR\0".as_ptr() as *const c_char) };
            if p.is_null() { None } else { Some(unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(VkInstance, *const VkXlibSurfaceCreateInfoKHR, *const c_void, *mut VkSurfaceKHR) -> VkResult>(p) }) }
        } else { None };
        let destroy_surface = if want_xlib_surface {
            let p = unsafe { dlsym(handle, b"vkDestroySurfaceKHR\0".as_ptr() as *const c_char) };
            if p.is_null() { None } else { Some(unsafe { std::mem::transmute::<*mut c_void, unsafe extern "C" fn(VkInstance, VkSurfaceKHR, *const c_void)>(p) }) }
        } else { None };
        Ok(Self {
            handle,
            create_instance: vsym!("vkCreateInstance", unsafe extern "C" fn(*const VkInstanceCreateInfo, *const c_void, *mut VkInstance) -> VkResult),
            destroy_instance: vsym!("vkDestroyInstance", unsafe extern "C" fn(VkInstance, *const c_void)),
            enumerate_physical_devices: vsym!("vkEnumeratePhysicalDevices", unsafe extern "C" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult),
            create_device: vsym!("vkCreateDevice", unsafe extern "C" fn(VkPhysicalDevice, *const c_void, *const c_void, *mut VkDevice) -> VkResult),
            destroy_device: vsym!("vkDestroyDevice", unsafe extern "C" fn(VkDevice, *const c_void)),
            get_device_queue: vsym!("vkGetDeviceQueue", unsafe extern "C" fn(VkDevice, u32, u32, *mut VkQueue)),
            create_xlib_surface,
            destroy_surface,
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

pub struct X11Window {
    x11: X11Fns,
    display: Display,
    window: Window,
    width: u32,
    height: u32,
}

impl X11Window {
    pub fn new(width: u32, height: u32) -> Result<Self, GraphicsError> {
        let x11 = X11Fns::load()?;
        let display = unsafe { (x11.open_display)(std::ptr::null()) };
        if display.is_null() {
            return Err(GraphicsError::X11Missing);
        }
        let screen = unsafe { (x11.default_screen)(display) };
        let root = unsafe { (x11.root_window)(display, screen) };
        let window = unsafe { (x11.create_simple_window)(display, root, 0, 0, width, height, 0, 0, 0) };
        unsafe { (x11.map_window)(display, window); (x11.flush)(display); }
        Ok(Self { x11, display, window, width, height })
    }

    pub fn display(&self) -> *mut c_void { self.display }
    pub fn window(&self) -> u64 { self.window }
    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
}

impl Drop for X11Window {
    fn drop(&mut self) {
        unsafe {
            (self.x11.destroy_window)(self.display, self.window);
            (self.x11.close_display)(self.display);
        }
    }
}

pub struct GraphicsContext {
    fns: VulkanFns,
    instance: VkInstance,
    physical_device: VkPhysicalDevice,
    device: VkDevice,
    queue: VkQueue,
    surface: Option<VkSurfaceKHR>,
    _x11: Option<X11Window>,
}

impl GraphicsContext {
    /// Headless context (no window/surface).
    pub fn new() -> Result<Self, GraphicsError> {
        Self::new_with_window(None)
    }

    /// Context with an X11 window and Vulkan surface.
    pub fn new_with_x11(width: u32, height: u32) -> Result<Self, GraphicsError> {
        let win = X11Window::new(width, height)?;
        Self::new_with_window(Some(win))
    }

    fn new_with_window(x11: Option<X11Window>) -> Result<Self, GraphicsError> {
        let want_surface = x11.is_some();
        let fns = VulkanFns::load(want_surface)?;

        // Instance extensions.
        let ext_name = b"VK_KHR_xlib_surface\0";
        let ext_ptr = ext_name.as_ptr() as *const c_char;
        let (ext_count, ext_pp) = if want_surface { (1u32, &ext_ptr as *const *const c_char) } else { (0u32, std::ptr::null()) };

        let app_info = VkApplicationInfo {
            s_type: 0,
            p_next: std::ptr::null(),
            p_application_name: b"Netherite\0".as_ptr() as *const c_char,
            application_version: 0,
            p_engine_name: b"Netherite\0".as_ptr() as *const c_char,
            engine_version: 0,
            api_version: (1 << 22) | (3 << 12),
        };
        let create_info = VkInstanceCreateInfo {
            s_type: 1,
            p_next: std::ptr::null(),
            flags: 0,
            p_application_info: &app_info,
            enabled_layer_count: 0,
            pp_enabled_layer_names: std::ptr::null(),
            enabled_extension_count: ext_count,
            pp_enabled_extension_names: ext_pp,
        };
        let mut instance: VkInstance = 0;
        let r = unsafe { (fns.create_instance)(&create_info, std::ptr::null(), &mut instance) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }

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
            s_type: 2,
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
            s_type: 3,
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
        let mut device: VkDevice = 0;
        let r = unsafe { (fns.create_device)(physical_device, &dci as *const _ as *const c_void, std::ptr::null(), &mut device) };
        if r != VK_SUCCESS {
            unsafe { (fns.destroy_instance)(instance, std::ptr::null()); }
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let mut queue: VkQueue = 0;
        unsafe { (fns.get_device_queue)(device, 0, 0, &mut queue); }

        // Surface.
        let mut surface: Option<VkSurfaceKHR> = None;
        if let Some(win) = &x11 {
            if let Some(create_fn) = fns.create_xlib_surface {
                let ci = VkXlibSurfaceCreateInfoKHR {
                    s_type: 1000004000, // VK_STRUCTURE_TYPE_XLIB_SURFACE_CREATE_INFO_KHR
                    p_next: std::ptr::null(),
                    flags: 0,
                    dpy: win.display(),
                    window: win.window(),
                };
                let mut s: VkSurfaceKHR = 0;
                let r = unsafe { create_fn(instance, &ci, std::ptr::null(), &mut s) };
                if r != VK_SUCCESS {
                    unsafe {
                        (fns.destroy_device)(device, std::ptr::null());
                        (fns.destroy_instance)(instance, std::ptr::null());
                    }
                    return Err(GraphicsError::VulkanCallFailed(r));
                }
                surface = Some(s);
            }
        }

        Ok(Self { fns, instance, physical_device, device, queue, surface, _x11: x11 })
    }

    pub fn present(&self) -> Result<(), GraphicsError> {
        Err(GraphicsError::NotImplemented("present (needs swapchain)"))
    }

    pub fn has_surface(&self) -> bool {
        self.surface.is_some()
    }

    pub fn physical_device(&self) -> u64 {
        self.physical_device
    }
}

impl Drop for GraphicsContext {
    fn drop(&mut self) {
        unsafe {
            if let (Some(s), Some(ds)) = (self.surface, self.fns.destroy_surface) {
                ds(self.instance, s, std::ptr::null());
            }
            (self.fns.destroy_device)(self.device, std::ptr::null());
            (self.fns.destroy_instance)(self.instance, std::ptr::null());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_context_headless() {
        let r = GraphicsContext::new();
        if let Ok(ctx) = r {
            assert!(!ctx.has_surface());
            assert!(matches!(ctx.present(), Err(GraphicsError::NotImplemented(_))));
        }
    }

    #[test]
    fn graphics_context_x11_if_available() {
        // Only meaningful if X11 + Vulkan are available.
        if let Ok(ctx) = GraphicsContext::new_with_x11(320, 240) {
            assert!(ctx.has_surface());
        }
    }
}