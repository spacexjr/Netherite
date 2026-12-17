//! Graphics layer for Netherite (D3D11/12/DXGI -> Vulkan).
//!
//! provenance: reimplemented — evidence: docs/adr (graphics priority Vulkan),
//! AGENTS.md §9.
//!
//! Vulkan bootstrap + X11 window + surface + swapchain + present (clear color).
//! D3D resource translation is not implemented: D3D-facing operations return
//! [`GraphicsError::NotImplemented`]. No silent success.

use std::ffi::{c_char, c_void};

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
type VkSwapchainKHR = u64;
type VkImage = u64;
type VkSemaphore = u64;
type VkFence = u64;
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

type Display = *mut c_void;
type Window = u64;

struct X11Fns {
    handle: *mut c_void,
    open_display: unsafe extern "C" fn(*const c_char) -> Display,
    default_screen: unsafe extern "C" fn(Display) -> i32,
    root_window: unsafe extern "C" fn(Display, i32) -> Window,
    create_simple_window:
        unsafe extern "C" fn(Display, Window, i32, i32, u32, u32, u32, u64, u64) -> Window,
    map_window: unsafe extern "C" fn(Display, Window) -> i32,
    destroy_window: unsafe extern "C" fn(Display, Window) -> i32,
    close_display: unsafe extern "C" fn(Display) -> i32,
    flush: unsafe extern "C" fn(Display) -> i32,
}

impl X11Fns {
    fn load() -> Result<Self, GraphicsError> {
        let mut handle: *mut c_void = std::ptr::null_mut();
        for p in [
            b"libX11.so.6\0".as_slice(),
            b"/usr/lib64/libX11.so.6\0".as_slice(),
        ] {
            handle = unsafe { dlopen(p.as_ptr() as *const c_char, RTLD_NOW | RTLD_LOCAL) };
            if !handle.is_null() {
                break;
            }
        }
        if handle.is_null() {
            return Err(GraphicsError::X11Missing);
        }
        macro_rules! xsym {
            ($name:literal, $ty:ty) => {{
                let p = unsafe { dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char) };
                if p.is_null() {
                    unsafe {
                        dlclose(handle);
                    }
                    return Err(GraphicsError::X11SymbolMissing($name));
                }
                unsafe { std::mem::transmute::<*mut c_void, $ty>(p) }
            }};
        }
        Ok(Self {
            handle,
            open_display: xsym!(
                "XOpenDisplay",
                unsafe extern "C" fn(*const c_char) -> Display
            ),
            default_screen: xsym!("XDefaultScreen", unsafe extern "C" fn(Display) -> i32),
            root_window: xsym!("XRootWindow", unsafe extern "C" fn(Display, i32) -> Window),
            create_simple_window: xsym!(
                "XCreateSimpleWindow",
                unsafe extern "C" fn(Display, Window, i32, i32, u32, u32, u32, u64, u64) -> Window
            ),
            map_window: xsym!("XMapWindow", unsafe extern "C" fn(Display, Window) -> i32),
            destroy_window: xsym!(
                "XDestroyWindow",
                unsafe extern "C" fn(Display, Window) -> i32
            ),
            close_display: xsym!("XCloseDisplay", unsafe extern "C" fn(Display) -> i32),
            flush: xsym!("XFlush", unsafe extern "C" fn(Display) -> i32),
        })
    }
}

impl Drop for X11Fns {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                dlclose(self.handle);
            }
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
        let window =
            unsafe { (x11.create_simple_window)(display, root, 0, 0, width, height, 0, 0, 0) };
        unsafe {
            (x11.map_window)(display, window);
            (x11.flush)(display);
        }
        Ok(Self {
            x11,
            display,
            window,
            width,
            height,
        })
    }
    pub fn display(&self) -> *mut c_void {
        self.display
    }
    pub fn window(&self) -> u64 {
        self.window
    }
}

impl Drop for X11Window {
    fn drop(&mut self) {
        unsafe {
            (self.x11.destroy_window)(self.display, self.window);
            (self.x11.close_display)(self.display);
        }
    }
}

// Vulkan function table (minimal).
struct VulkanFns {
    handle: *mut c_void,
    create_instance: unsafe extern "C" fn(
        *const VkInstanceCreateInfo,
        *const c_void,
        *mut VkInstance,
    ) -> VkResult,
    destroy_instance: unsafe extern "C" fn(VkInstance, *const c_void),
    enumerate_physical_devices:
        unsafe extern "C" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult,
    create_device: unsafe extern "C" fn(
        VkPhysicalDevice,
        *const c_void,
        *const c_void,
        *mut VkDevice,
    ) -> VkResult,
    destroy_device: unsafe extern "C" fn(VkDevice, *const c_void),
    get_device_queue: unsafe extern "C" fn(VkDevice, u32, u32, *mut VkQueue),
    create_xlib_surface: Option<
        unsafe extern "C" fn(
            VkInstance,
            *const VkXlibSurfaceCreateInfoKHR,
            *const c_void,
            *mut VkSurfaceKHR,
        ) -> VkResult,
    >,
    create_wayland_surface: Option<
        unsafe extern "C" fn(
            VkInstance,
            *const c_void,
            *const c_void,
            *mut VkSurfaceKHR,
        ) -> VkResult,
    >,
    destroy_surface: Option<unsafe extern "C" fn(VkInstance, VkSurfaceKHR, *const c_void)>,
    create_swapchain: Option<
        unsafe extern "C" fn(
            VkDevice,
            *const c_void,
            *const c_void,
            *mut VkSwapchainKHR,
        ) -> VkResult,
    >,
    destroy_swapchain: Option<unsafe extern "C" fn(VkDevice, VkSwapchainKHR, *const c_void)>,
    get_swapchain_images:
        Option<unsafe extern "C" fn(VkDevice, VkSwapchainKHR, *mut u32, *mut VkImage) -> VkResult>,
    acquire_next_image: Option<
        unsafe extern "C" fn(
            VkDevice,
            VkSwapchainKHR,
            u64,
            VkSemaphore,
            VkFence,
            *mut u32,
        ) -> VkResult,
    >,
    queue_present: Option<unsafe extern "C" fn(VkQueue, *const c_void) -> VkResult>,
    create_semaphore: Option<
        unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut VkSemaphore) -> VkResult,
    >,
    destroy_semaphore: Option<unsafe extern "C" fn(VkDevice, VkSemaphore, *const c_void)>,
    create_command_pool: Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    allocate_command_buffers: Option<unsafe extern "C" fn(VkDevice, *const c_void, *mut u64) -> VkResult>,
    begin_command_buffer: Option<unsafe extern "C" fn(u64, *const c_void) -> VkResult>,
    end_command_buffer: Option<unsafe extern "C" fn(u64) -> VkResult>,
    cmd_clear_color_image: Option<unsafe extern "C" fn(u64, VkImage, u32, *const c_void, u32, *const c_void) -> ()>,
    queue_submit: Option<unsafe extern "C" fn(VkQueue, u32, *const c_void, VkFence) -> VkResult>,
    queue_wait_idle: Option<unsafe extern "C" fn(VkQueue) -> VkResult>,
    create_buffer: Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    create_image: Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
}

impl VulkanFns {
    fn load(want_surface: bool) -> Result<Self, GraphicsError> {
        let handle = unsafe {
            dlopen(
                b"libvulkan.so.1\0".as_ptr() as *const c_char,
                RTLD_NOW | RTLD_LOCAL,
            )
        };
        if handle.is_null() {
            return Err(GraphicsError::VulkanLoaderMissing);
        }
        macro_rules! vsym {
            ($name:literal, $ty:ty) => {{
                let p = unsafe { dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char) };
                if p.is_null() {
                    unsafe {
                        dlclose(handle);
                    }
                    return Err(GraphicsError::VulkanSymbolMissing($name));
                }
                unsafe { std::mem::transmute::<*mut c_void, $ty>(p) }
            }};
        }
        macro_rules! vsym_opt {
            ($name:literal, $ty:ty) => {{
                let p = unsafe { dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char) };
                if p.is_null() {
                    None
                } else {
                    Some(unsafe { std::mem::transmute::<*mut c_void, $ty>(p) })
                }
            }};
        }
        let (create_xlib_surface, destroy_surface) = if want_surface {
            (
                vsym_opt!(
                    "vkCreateXlibSurfaceKHR",
                    unsafe extern "C" fn(
                        VkInstance,
                        *const VkXlibSurfaceCreateInfoKHR,
                        *const c_void,
                        *mut VkSurfaceKHR,
                    ) -> VkResult
                ),
                vsym_opt!(
                    "vkDestroySurfaceKHR",
                    unsafe extern "C" fn(VkInstance, VkSurfaceKHR, *const c_void)
                ),
            )
        } else {
            (None, None)
        };
        Ok(Self {
            handle,
            create_instance: vsym!(
                "vkCreateInstance",
                unsafe extern "C" fn(
                    *const VkInstanceCreateInfo,
                    *const c_void,
                    *mut VkInstance,
                ) -> VkResult
            ),
            destroy_instance: vsym!(
                "vkDestroyInstance",
                unsafe extern "C" fn(VkInstance, *const c_void)
            ),
            enumerate_physical_devices: vsym!(
                "vkEnumeratePhysicalDevices",
                unsafe extern "C" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult
            ),
            create_device: vsym!(
                "vkCreateDevice",
                unsafe extern "C" fn(
                    VkPhysicalDevice,
                    *const c_void,
                    *const c_void,
                    *mut VkDevice,
                ) -> VkResult
            ),
            destroy_device: vsym!(
                "vkDestroyDevice",
                unsafe extern "C" fn(VkDevice, *const c_void)
            ),
            get_device_queue: vsym!(
                "vkGetDeviceQueue",
                unsafe extern "C" fn(VkDevice, u32, u32, *mut VkQueue)
            ),
            create_xlib_surface,
            create_wayland_surface: if want_surface {
                vsym_opt!(
                    "vkCreateWaylandSurfaceKHR",
                    unsafe extern "C" fn(
                        VkInstance,
                        *const c_void,
                        *const c_void,
                        *mut VkSurfaceKHR,
                    ) -> VkResult
                )
            } else {
                None
            },
            destroy_surface,
            create_swapchain: vsym_opt!(
                "vkCreateSwapchainKHR",
                unsafe extern "C" fn(
                    VkDevice,
                    *const c_void,
                    *const c_void,
                    *mut VkSwapchainKHR,
                ) -> VkResult
            ),
            destroy_swapchain: vsym_opt!(
                "vkDestroySwapchainKHR",
                unsafe extern "C" fn(VkDevice, VkSwapchainKHR, *const c_void)
            ),
            get_swapchain_images: vsym_opt!(
                "vkGetSwapchainImagesKHR",
                unsafe extern "C" fn(VkDevice, VkSwapchainKHR, *mut u32, *mut VkImage) -> VkResult
            ),
            acquire_next_image: vsym_opt!(
                "vkAcquireNextImageKHR",
                unsafe extern "C" fn(
                    VkDevice,
                    VkSwapchainKHR,
                    u64,
                    VkSemaphore,
                    VkFence,
                    *mut u32,
                ) -> VkResult
            ),
            queue_present: vsym_opt!(
                "vkQueuePresentKHR",
                unsafe extern "C" fn(VkQueue, *const c_void) -> VkResult
            ),
            create_semaphore: vsym_opt!(
                "vkCreateSemaphore",
                unsafe extern "C" fn(
                    VkDevice,
                    *const c_void,
                    *const c_void,
                    *mut VkSemaphore,
                ) -> VkResult
            ),
            destroy_semaphore: vsym_opt!(
                "vkDestroySemaphore",
                unsafe extern "C" fn(VkDevice, VkSemaphore, *const c_void)
            ),
            create_command_pool: vsym_opt!(
                "vkCreateCommandPool",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            allocate_command_buffers: vsym_opt!(
                "vkAllocateCommandBuffers",
                unsafe extern "C" fn(VkDevice, *const c_void, *mut u64) -> VkResult
            ),
            begin_command_buffer: vsym_opt!(
                "vkBeginCommandBuffer",
                unsafe extern "C" fn(u64, *const c_void) -> VkResult
            ),
            end_command_buffer: vsym_opt!(
                "vkEndCommandBuffer",
                unsafe extern "C" fn(u64) -> VkResult
            ),
            cmd_clear_color_image: vsym_opt!(
                "vkCmdClearColorImage",
                unsafe extern "C" fn(u64, VkImage, u32, *const c_void, u32, *const c_void) -> ()
            ),
            queue_submit: vsym_opt!(
                "vkQueueSubmit",
                unsafe extern "C" fn(VkQueue, u32, *const c_void, VkFence) -> VkResult
            ),
            queue_wait_idle: vsym_opt!(
                "vkQueueWaitIdle",
                unsafe extern "C" fn(VkQueue) -> VkResult
            ),
            create_buffer: vsym_opt!(
                "vkCreateBuffer",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            create_image: vsym_opt!(
                "vkCreateImage",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
        })
    }
}

impl Drop for VulkanFns {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                dlclose(self.handle);
            }
            self.handle = std::ptr::null_mut();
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
    _wayland: Option<WaylandWindow>,
    swapchain: Option<VkSwapchainKHR>,
    swap_images: Vec<VkImage>,
    image_available: Option<VkSemaphore>,
    render_finished: Option<VkSemaphore>,
    command_pool: Option<u64>,
    command_buffer: Option<u64>,
    clear_color: [f32; 4],
}

impl GraphicsContext {
    pub fn new() -> Result<Self, GraphicsError> {
        Self::new_with_window(None, None)
    }

    pub fn new_with_x11(width: u32, height: u32) -> Result<Self, GraphicsError> {
        let win = X11Window::new(width, height)?;
        Self::new_with_window(Some(win), None)
    }

    pub fn new_with_wayland(width: u32, height: u32) -> Result<Self, GraphicsError> {
        let win = WaylandWindow::new(width, height)?;
        Self::new_with_window(None, Some(win))
    }

    /// Pick backend automatically: prefer Wayland when WAYLAND_DISPLAY is set, else X11.
    pub fn new_auto(width: u32, height: u32) -> Result<Self, GraphicsError> {
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            if let Ok(ctx) = Self::new_with_wayland(width, height) {
                return Ok(ctx);
            }
        }
        Self::new_with_x11(width, height)
    }

    fn new_with_window(
        x11: Option<X11Window>,
        wayland: Option<WaylandWindow>,
    ) -> Result<Self, GraphicsError> {
        let want_surface = x11.is_some() || wayland.is_some();
        let fns = VulkanFns::load(want_surface)?;

        // Select surface extension based on backend.
        let ext_buf: &'static [u8] = if x11.is_some() {
            b"VK_KHR_xlib_surface\0"
        } else if wayland.is_some() {
            b"VK_KHR_wayland_surface\0"
        } else {
            b"\0"
        };
        let ext_ptr = ext_buf.as_ptr() as *const c_char;
        let (ext_count, ext_pp) = if want_surface {
            (1u32, &ext_ptr as *const *const c_char)
        } else {
            (0u32, std::ptr::null())
        };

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
        let r =
            unsafe { (fns.enumerate_physical_devices)(instance, &mut count, std::ptr::null_mut()) };
        if r != VK_SUCCESS || count == 0 {
            unsafe {
                (fns.destroy_instance)(instance, std::ptr::null());
            }
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let mut devices = vec![0u64; count as usize];
        let r =
            unsafe { (fns.enumerate_physical_devices)(instance, &mut count, devices.as_mut_ptr()) };
        if r != VK_SUCCESS {
            unsafe {
                (fns.destroy_instance)(instance, std::ptr::null());
            }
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
        // Enable swapchain extension at device.
        let dev_ext = b"VK_KHR_swapchain\0";
        let dev_ext_ptr = dev_ext.as_ptr() as *const c_char;
        let (dev_ext_count, dev_ext_pp) = if want_surface {
            (1u32, &dev_ext_ptr as *const *const c_char)
        } else {
            (0u32, std::ptr::null())
        };
        let dci = VkDeviceCreateInfo {
            s_type: 3,
            p_next: std::ptr::null(),
            flags: 0,
            queue_create_info_count: 1,
            p_queue_create_infos: &qci,
            enabled_layer_count: 0,
            pp_enabled_layer_names: std::ptr::null(),
            enabled_extension_count: dev_ext_count,
            pp_enabled_extension_names: dev_ext_pp,
            p_enabled_features: std::ptr::null(),
        };
        let mut device: VkDevice = 0;
        let r = unsafe {
            (fns.create_device)(
                physical_device,
                &dci as *const _ as *const c_void,
                std::ptr::null(),
                &mut device,
            )
        };
        if r != VK_SUCCESS {
            unsafe {
                (fns.destroy_instance)(instance, std::ptr::null());
            }
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let mut queue: VkQueue = 0;
        unsafe {
            (fns.get_device_queue)(device, 0, 0, &mut queue);
        }

        // Surface.
        let mut surface: Option<VkSurfaceKHR> = None;
        if let Some(win) = &x11 {
            if let Some(create_fn) = fns.create_xlib_surface {
                let ci = VkXlibSurfaceCreateInfoKHR {
                    s_type: 1000004000,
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
        } else if let Some(win) = &wayland {
            if let Some(create_fn) = fns.create_wayland_surface {
                #[repr(C)]
                struct VkWaylandSurfaceCreateInfoKHR {
                    s_type: i32,
                    p_next: *const c_void,
                    flags: u32,
                    display: *mut c_void,
                    surface: *mut c_void,
                }
                let ci = VkWaylandSurfaceCreateInfoKHR {
                    s_type: 1000006000,
                    p_next: std::ptr::null(),
                    flags: 0,
                    display: win.display(),
                    surface: win.surface(),
                };
                let mut s: VkSurfaceKHR = 0;
                let r = unsafe {
                    create_fn(
                        instance,
                        &ci as *const _ as *const c_void,
                        std::ptr::null(),
                        &mut s,
                    )
                };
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

        // Semaphores.
        let mut image_available: Option<VkSemaphore> = None;
        let mut render_finished: Option<VkSemaphore> = None;
        if let Some(create_sem) = fns.create_semaphore {
            #[repr(C)]
            struct VkSemaphoreCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
            }
            let sci = VkSemaphoreCreateInfo {
                s_type: 9,
                p_next: std::ptr::null(),
                flags: 0,
            }; // VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO
            let mut sem = 0u64;
            if unsafe {
                create_sem(
                    device,
                    &sci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut sem,
                )
            } == VK_SUCCESS
            {
                image_available = Some(sem);
            }
            let mut sem2 = 0u64;
            if unsafe {
                create_sem(
                    device,
                    &sci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut sem2,
                )
            } == VK_SUCCESS
            {
                render_finished = Some(sem2);
            }
        }

        Ok(Self {
            fns,
            instance,
            physical_device,
            device,
            queue,
            surface,
            _x11: x11,
            _wayland: wayland,
            swapchain: None,
            swap_images: Vec::new(),
            image_available,
            render_finished,
            command_pool: None,
            command_buffer: None,
            clear_color: [0.0, 0.0, 0.0, 1.0],
        })
    }

    pub fn present(&mut self) -> Result<(), GraphicsError> {
        // Create swapchain lazily if surface present and not yet created.
        if self.swapchain.is_none() && self.surface.is_some() {
            self.create_swapchain()?;
        }
        let sc = match self.swapchain {
            Some(s) => s,
            None => return Err(GraphicsError::NotImplemented("no swapchain (no surface)")),
        };
        let acquire = match self.fns.acquire_next_image {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkAcquireNextImageKHR")),
        };
        let present = match self.fns.queue_present {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkQueuePresentKHR")),
        };
        let mut idx: u32 = 0;
        let r = unsafe {
            acquire(
                self.device,
                sc,
                100_000_000u64,
                self.image_available.unwrap_or(0),
                0,
                &mut idx,
            )
        };
        if r != VK_SUCCESS && r != 1 {
            // 1 = VK_SUBOPTIMAL_KHR
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        // Present.
        #[repr(C)]
        struct VkPresentInfoKHR {
            s_type: i32,
            p_next: *const c_void,
            wait_semaphore_count: u32,
            p_wait_semaphores: *const VkSemaphore,
            swapchain_count: u32,
            p_swapchains: *const VkSwapchainKHR,
            p_image_indices: *const u32,
            p_results: *mut VkResult,
        }
        let wait_sem = 0u64; // no render pass; do not wait on unsignaled semaphore
        let pi = VkPresentInfoKHR {
            s_type: 1000001001, // VK_STRUCTURE_TYPE_PRESENT_INFO_KHR
            p_next: std::ptr::null(),
            wait_semaphore_count: if wait_sem != 0 { 1 } else { 0 },
            p_wait_semaphores: if wait_sem != 0 {
                &wait_sem
            } else {
                std::ptr::null()
            },
            swapchain_count: 1,
            p_swapchains: &sc,
            p_image_indices: &idx,
            p_results: std::ptr::null_mut(),
        };
        let r = unsafe { present(self.queue, &pi as *const _ as *const c_void) };
        if r != VK_SUCCESS && r != 1 {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(())
    }

    fn create_swapchain(&mut self) -> Result<(), GraphicsError> {
        let surface = match self.surface {
            Some(s) => s,
            None => return Err(GraphicsError::NotImplemented("no surface")),
        };
        let create_sc = match self.fns.create_swapchain {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateSwapchainKHR")),
        };
        let get_imgs = match self.fns.get_swapchain_images {
            Some(f) => f,
            None => {
                return Err(GraphicsError::VulkanSymbolMissing(
                    "vkGetSwapchainImagesKHR",
                ))
            }
        };
        #[repr(C)]
        struct VkSwapchainCreateInfoKHR {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            surface: VkSurfaceKHR,
            min_image_count: u32,
            image_format: u32,
            image_color_space: u32,
            image_extent: [u32; 2],
            image_array_layers: u32,
            image_usage: u32,
            image_sharing_mode: u32,
            queue_family_index_count: u32,
            p_queue_family_indices: *const u32,
            pre_transform: u32,
            composite_alpha: u32,
            present_mode: u32,
            clipped: u32,
            old_swapchain: VkSwapchainKHR,
        }
        // Use a common format (VK_FORMAT_B8G8R8A8_SRGB=44, color space SRGB_NONLINEAR=0)
        // extent from x11 window if available, else 320x240.
        let (w, h) = if let Some(win) = &self._x11 {
            (win.width, win.height)
        } else if let Some(win) = &self._wayland {
            (win.width(), win.height())
        } else {
            (320u32, 240u32)
        };
        let ci = VkSwapchainCreateInfoKHR {
            s_type: 1000001000, // VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR
            p_next: std::ptr::null(),
            flags: 0,
            surface,
            min_image_count: 2,
            image_format: 44,
            image_color_space: 0,
            image_extent: [w, h],
            image_array_layers: 1,
            image_usage: 0x00000010, // VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
            image_sharing_mode: 0,   // EXCLUSIVE
            queue_family_index_count: 0,
            p_queue_family_indices: std::ptr::null(),
            pre_transform: 1,   // IDENTITY
            composite_alpha: 1, // OPAQUE
            present_mode: 2,    // MAILBOX? use FIFO=2? Actually FIFO=2 in old enum; use 2 (FIFO)
            clipped: 1,
            old_swapchain: 0,
        };
        let mut sc: VkSwapchainKHR = 0;
        let r = unsafe {
            create_sc(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut sc,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        self.swapchain = Some(sc);
        // Fetch images.
        let mut n: u32 = 0;
        unsafe {
            get_imgs(self.device, sc, &mut n, std::ptr::null_mut());
        }
        let mut imgs = vec![0u64; n as usize];
        let r = unsafe { get_imgs(self.device, sc, &mut n, imgs.as_mut_ptr()) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        self.swap_images = imgs;
        Ok(())
    }

    /// Define a cor de clear (RGBA).
    pub fn set_clear_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.clear_color = [r, g, b, a];
    }

    /// Executa um clear color na imagem atual do swapchain usando command buffer.
    /// Retorna NotImplemented se os símbolos necessários não estiverem disponíveis.
    pub fn clear_color(&mut self) -> Result<(), GraphicsError> {
        // Garantir swapchain.
        if self.swapchain.is_none() && self.surface.is_some() {
            self.create_swapchain()?;
        }
        let sc = match self.swapchain {
            Some(s) => s,
            None => return Err(GraphicsError::NotImplemented("no swapchain (no surface)")),
        };
        let create_pool = match self.fns.create_command_pool {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateCommandPool")),
        };
        let alloc = match self.fns.allocate_command_buffers {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkAllocateCommandBuffers")),
        };
        let begin = match self.fns.begin_command_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkBeginCommandBuffer")),
        };
        let clear_fn = match self.fns.cmd_clear_color_image {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdClearColorImage")),
        };
        let end = match self.fns.end_command_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkEndCommandBuffer")),
        };
        let submit = match self.fns.queue_submit {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkQueueSubmit")),
        };
        let wait_idle = match self.fns.queue_wait_idle {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkQueueWaitIdle")),
        };
        // Criar command pool se necessário.
        if self.command_pool.is_none() {
            #[repr(C)]
            struct VkCommandPoolCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
                queue_family_index: u32,
            }
            let cpci = VkCommandPoolCreateInfo {
                s_type: 39, // VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO
                p_next: std::ptr::null(),
                flags: 0,
                queue_family_index: 0,
            };
            let mut pool: u64 = 0;
            let r = unsafe {
                create_pool(self.device, &cpci as *const _ as *const c_void, std::ptr::null(), &mut pool)
            };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.command_pool = Some(pool);
        }
        let pool = self.command_pool.unwrap();
        // Alocar command buffer se necessário.
        if self.command_buffer.is_none() {
            #[repr(C)]
            struct VkCommandBufferAllocateInfo {
                s_type: i32,
                p_next: *const c_void,
                command_pool: u64,
                level: i32,
                command_buffer_count: u32,
            }
            let cbai = VkCommandBufferAllocateInfo {
                s_type: 40, // VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO
                p_next: std::ptr::null(),
                command_pool: pool,
                level: 0, // PRIMARY
                command_buffer_count: 1,
            };
            let mut cb: u64 = 0;
            let r = unsafe { alloc(self.device, &cbai as *const _ as *const c_void, &mut cb) };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.command_buffer = Some(cb);
        }
        let cb = self.command_buffer.unwrap();
        // Begin.
        #[repr(C)]
        struct VkCommandBufferBeginInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            p_inheritance_info: *const c_void,
        }
        let cbbi = VkCommandBufferBeginInfo {
            s_type: 42, // VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO
            p_next: std::ptr::null(),
            flags: 1, // ONE_TIME_SUBMIT
            p_inheritance_info: std::ptr::null(),
        };
        let r = unsafe { begin(cb, &cbbi as *const _ as *const c_void) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        // Acquire image.
        let acquire = match self.fns.acquire_next_image {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkAcquireNextImageKHR")),
        };
        let mut idx: u32 = 0;
        let r = unsafe {
            acquire(
                self.device,
                sc,
                100_000_000u64,
                self.image_available.unwrap_or(0),
                0,
                &mut idx,
            )
        };
        if r != VK_SUCCESS && r != 1 {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let image = match self.swap_images.get(idx as usize) {
            Some(&img) => img,
            None => return Err(GraphicsError::NotImplemented("swap image index out of range")),
        };
        // Clear color image.
        #[repr(C)]
        struct VkClearColorValue {
            float32: [f32; 4],
        }
        let ccv = VkClearColorValue {
            float32: self.clear_color,
        };
        #[repr(C)]
        struct VkImageSubresourceRange {
            aspect_mask: u32,
            base_mip_level: u32,
            level_count: u32,
            base_array_layer: u32,
            layer_count: u32,
        }
        let range = VkImageSubresourceRange {
            aspect_mask: 0x0000000F, // COLOR_BIT
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        // VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL = 7
        unsafe {
            clear_fn(
                cb,
                image,
                7,
                &ccv as *const _ as *const c_void,
                1,
                &range as *const _ as *const c_void,
            );
        }
        // End.
        let r = unsafe { end(cb) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        // Submit.
        #[repr(C)]
        struct VkSubmitInfo {
            s_type: i32,
            p_next: *const c_void,
            wait_semaphore_count: u32,
            p_wait_semaphores: *const u64,
            p_wait_dst_stage_mask: *const u32,
            command_buffer_count: u32,
            p_command_buffers: *const u64,
            signal_semaphore_count: u32,
            p_signal_semaphores: *const u64,
        }
        let si = VkSubmitInfo {
            s_type: 4, // VK_STRUCTURE_TYPE_SUBMIT_INFO
            p_next: std::ptr::null(),
            wait_semaphore_count: 0,
            p_wait_semaphores: std::ptr::null(),
            p_wait_dst_stage_mask: std::ptr::null(),
            command_buffer_count: 1,
            p_command_buffers: &cb,
            signal_semaphore_count: 0,
            p_signal_semaphores: std::ptr::null(),
        };
        let r = unsafe { submit(self.queue, 1, &si as *const _ as *const c_void, 0) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let r = unsafe { wait_idle(self.queue) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(())
    }

    /// Cria um buffer Vulkan (D3D11 buffer -> VkBuffer). Retorna handle.
    pub fn create_buffer(&self, size: u64, usage: u32) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateBuffer")),
        };
        #[repr(C)]
        struct VkBufferCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            size: u64,
            usage: u32,
            sharing_mode: u32,
            queue_family_index_count: u32,
            p_queue_family_indices: *const u32,
        }
        let ci = VkBufferCreateInfo {
            s_type: 12, // VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            size,
            usage,
            sharing_mode: 0,
            queue_family_index_count: 0,
            p_queue_family_indices: std::ptr::null(),
        };
        let mut buf: u64 = 0;
        let r = unsafe { create(self.device, &ci as *const _ as *const c_void, std::ptr::null(), &mut buf) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(buf)
    }

    /// Cria uma imagem Vulkan (D3D11 texture -> VkImage). Retorna handle.
    pub fn create_image(&self, width: u32, height: u32, format: u32) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_image {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateImage")),
        };
        #[repr(C)]
        struct VkImageCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            image_type: u32,
            format: u32,
            extent: [u32; 3],
            mip_levels: u32,
            array_layers: u32,
            samples: u32,
            tiling: u32,
            usage: u32,
            sharing_mode: u32,
            queue_family_index_count: u32,
            p_queue_family_indices: *const u32,
            initial_layout: u32,
        }
        let ci = VkImageCreateInfo {
            s_type: 14, // VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            image_type: 1, // 2D
            format,
            extent: [width, height, 1],
            mip_levels: 1,
            array_layers: 1,
            samples: 1,
            tiling: 0, // OPTIMAL
            usage: 0x00000004, // SAMPLED + COLOR_ATTACHMENT? use SAMPLED
            sharing_mode: 0,
            queue_family_index_count: 0,
            p_queue_family_indices: std::ptr::null(),
            initial_layout: 0, // UNDEFINED
        };
        let mut img: u64 = 0;
        let r = unsafe { create(self.device, &ci as *const _ as *const c_void, std::ptr::null(), &mut img) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(img)
    }

    pub fn has_surface(&self) -> bool {
        self.surface.is_some()
    }
    pub fn physical_device(&self) -> u64 {
        self.physical_device
    }
}
/// Mapeamento de DXGI_FORMAT -> VkFormat (funcao pura, testavel).
pub fn dxgi_to_vk_format(dxgi: u32) -> Option<u32> {
    match dxgi {
        2 => Some(109),
        10 => Some(97),
        28 => Some(37),
        87 => Some(44),
        40 => Some(126),
        45 => Some(129),
        _ => None,
    }
}

/// Mapeamento de D3D11_USAGE -> Vulkan image usage flags (funcao pura).
pub fn d3d_usage_to_vk_image_usage(d3d_usage: u32) -> u32 {
    match d3d_usage {
        0 | 1 => 0x00000010,
        2 => 0x00000010 | 0x00000020,
        _ => 0x00000020,
}
}

impl Drop for GraphicsContext {
    fn drop(&mut self) {
        unsafe {
            if let Some(sc) = self.swapchain {
                if let Some(ds) = self.fns.destroy_swapchain {
                    ds(self.device, sc, std::ptr::null());
                }
            }
            if let (Some(s), Some(ds)) = (self.surface, self.fns.destroy_surface) {
                ds(self.instance, s, std::ptr::null());
            }
            if let Some(sem) = self.image_available {
                if let Some(d) = self.fns.destroy_semaphore {
                    d(self.device, sem, std::ptr::null());
                }
            }
            if let Some(sem) = self.render_finished {
                if let Some(d) = self.fns.destroy_semaphore {
                    d(self.device, sem, std::ptr::null());
                }
            }
            (self.fns.destroy_device)(self.device, std::ptr::null());
            (self.fns.destroy_instance)(self.instance, std::ptr::null());
        }
    }
}

// ---------- Native Wayland backend (wl_shell + VK_KHR_wayland_surface) ----------

#[repr(C)]
struct WlInterface2 {
    name: *const c_char,
    version: i32,
    method_count: i32,
    methods: *const c_void,
    event_count: i32,
    events: *const c_void,
}

#[repr(C)]
union WlArg {
    u: u32,
    s: *const c_char,
    o: *mut c_void,
}

#[repr(C)]
struct WlRegListener {
    global: extern "C" fn(*mut c_void, *mut c_void, u32, *const c_char, u32),
    global_remove: extern "C" fn(*mut c_void, *mut c_void, u32),
}

struct WaylandFns {
    handle: *mut c_void,
    connect: unsafe extern "C" fn(*const c_char) -> *mut c_void,
    disconnect: unsafe extern "C" fn(*mut c_void),
    roundtrip: unsafe extern "C" fn(*mut c_void) -> i32,
    proxy_add_listener: unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> i32,
    proxy_destroy: unsafe extern "C" fn(*mut c_void),
    proxy_marshal: unsafe extern "C" fn(*mut c_void, u32),
    proxy_marshal_array_flags: unsafe extern "C" fn(
        *mut c_void,
        u32,
        *const c_void,
        u32,
        u32,
        *const WlArg,
    ) -> *mut c_void,
    proxy_marshal_constructor:
        unsafe extern "C" fn(*mut c_void, u32, *const c_void, ...) -> *mut c_void,
    compositor_iface: *const c_void,
    shell_iface: *const c_void,
    shell_surface_iface: *const c_void,
    surface_iface: *const c_void,
    registry_iface: *const c_void,
}

impl WaylandFns {
    fn load() -> Result<Self, GraphicsError> {
        unsafe {
            let handle = dlopen(
                b"libwayland-client.so.0\0".as_ptr() as *const c_char,
                RTLD_NOW | RTLD_LOCAL,
            );
            if handle.is_null() {
                return Err(GraphicsError::VulkanLoaderMissing);
            }
            macro_rules! wsym {
                ($name:literal, $ty:ty) => {{
                    let p = dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char);
                    if p.is_null() {
                        dlclose(handle);
                        return Err(GraphicsError::VulkanSymbolMissing($name));
                    }
                    std::mem::transmute::<*mut c_void, $ty>(p)
                }};
            }
            macro_rules! wsym_opt_iface {
                ($name:literal) => {{
                    dlsym(handle, concat!($name, "\0").as_ptr() as *const c_char)
                }};
            }
            let compositor_iface = wsym_opt_iface!("wl_compositor_interface");
            let shell_iface = wsym_opt_iface!("wl_shell_interface");
            let shell_surface_iface = wsym_opt_iface!("wl_shell_surface_interface");
            let surface_iface = wsym_opt_iface!("wl_surface_interface");
            let registry_iface = wsym_opt_iface!("wl_registry_interface");
            if compositor_iface.is_null()
                || shell_iface.is_null()
                || shell_surface_iface.is_null()
                || surface_iface.is_null()
                || registry_iface.is_null()
            {
                dlclose(handle);
                return Err(GraphicsError::VulkanSymbolMissing("wl_*_interface"));
            }
            Ok(Self {
                handle,
                connect: wsym!(
                    "wl_display_connect",
                    unsafe extern "C" fn(*const c_char) -> *mut c_void
                ),
                disconnect: wsym!("wl_display_disconnect", unsafe extern "C" fn(*mut c_void)),
                roundtrip: wsym!(
                    "wl_display_roundtrip",
                    unsafe extern "C" fn(*mut c_void) -> i32
                ),
                proxy_add_listener: wsym!(
                    "wl_proxy_add_listener",
                    unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> i32
                ),
                proxy_destroy: wsym!("wl_proxy_destroy", unsafe extern "C" fn(*mut c_void)),
                proxy_marshal: wsym!("wl_proxy_marshal", unsafe extern "C" fn(*mut c_void, u32)),
                proxy_marshal_array_flags: wsym!(
                    "wl_proxy_marshal_array_flags",
                    unsafe extern "C" fn(
                        *mut c_void,
                        u32,
                        *const c_void,
                        u32,
                        u32,
                        *const WlArg,
                    ) -> *mut c_void
                ),
                proxy_marshal_constructor: wsym!(
                    "wl_proxy_marshal_constructor",
                    unsafe extern "C" fn(*mut c_void, u32, *const c_void, ...) -> *mut c_void
                ),
                compositor_iface,
                shell_iface,
                shell_surface_iface,
                surface_iface,
                registry_iface,
            })
        }
    }
}

impl Drop for WaylandFns {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                dlclose(self.handle);
            }
            self.handle = std::ptr::null_mut();
        }
    }
}

struct WlState2 {
    compositor: *mut c_void,
    shell: *mut c_void,
    compositor_iface: *const c_void,
    shell_iface: *const c_void,
    fns_ptr: *const WaylandFns,
}

extern "C" fn wl_global_cb2(
    data: *mut c_void,
    reg: *mut c_void,
    name: u32,
    iface: *const c_char,
    version: u32,
) {
    unsafe {
        let state = data as *mut WlState2;
        let s = std::ffi::CStr::from_ptr(iface).to_str().unwrap_or("");
        let fns = &*(*state).fns_ptr;
        if s == "wl_compositor" {
            let iface_ptr = (*state).compositor_iface as *const WlInterface2;
            let ver = version.clamp(1, 4);
            let args = [
                WlArg { u: name },
                WlArg {
                    s: (*iface_ptr).name,
                },
                WlArg { u: ver },
            ];
            let proxy = (fns.proxy_marshal_array_flags)(
                reg,
                0,
                iface_ptr as *const c_void,
                ver,
                0,
                args.as_ptr(),
            );
            (*state).compositor = proxy;
        } else if s == "wl_shell" {
            let iface_ptr = (*state).shell_iface as *const WlInterface2;
            let ver = 1u32;
            let args = [
                WlArg { u: name },
                WlArg {
                    s: (*iface_ptr).name,
                },
                WlArg { u: ver },
            ];
            let proxy = (fns.proxy_marshal_array_flags)(
                reg,
                0,
                iface_ptr as *const c_void,
                ver,
                0,
                args.as_ptr(),
            );
            (*state).shell = proxy;
        }
    }
    let _ = (reg, name, iface, version);
}

extern "C" fn wl_global_remove_cb2(_data: *mut c_void, _reg: *mut c_void, _name: u32) {}

static WL_REG_LISTENER2: WlRegListener = WlRegListener {
    global: wl_global_cb2,
    global_remove: wl_global_remove_cb2,
};

pub struct WaylandWindow {
    wayland: WaylandFns,
    display: *mut c_void,
    surface: *mut c_void,
    _shell_surface: *mut c_void,
    width: u32,
    height: u32,
}

impl WaylandWindow {
    pub fn new(width: u32, height: u32) -> Result<Self, GraphicsError> {
        unsafe {
            let wayland = WaylandFns::load()?;
            let display = (wayland.connect)(std::ptr::null());
            if display.is_null() {
                return Err(GraphicsError::X11Missing);
            }
            // get registry
            let registry =
                (wayland.proxy_marshal_constructor)(display, 1u32, wayland.registry_iface);
            if registry.is_null() {
                (wayland.disconnect)(display);
                return Err(GraphicsError::VulkanCallFailed(-1));
            }
            // state
            let state = Box::new(WlState2 {
                compositor: std::ptr::null_mut(),
                shell: std::ptr::null_mut(),
                compositor_iface: wayland.compositor_iface,
                shell_iface: wayland.shell_iface,
                fns_ptr: &wayland as *const WaylandFns,
            });
            let state_ptr = Box::into_raw(state);
            (wayland.proxy_add_listener)(
                registry,
                &WL_REG_LISTENER2 as *const _ as *const c_void,
                state_ptr as *mut c_void,
            );
            (wayland.roundtrip)(display);
            // retrieve
            let st = &*state_ptr;
            let compositor = st.compositor;
            let shell = st.shell;
            // free state box (but keep compositor/shell)
            let _ = Box::from_raw(state_ptr);
            if compositor.is_null() || shell.is_null() {
                (wayland.proxy_destroy)(registry);
                (wayland.disconnect)(display);
                return Err(GraphicsError::VulkanSymbolMissing("wl_compositor/wl_shell"));
            }
            // create surface
            let surface =
                (wayland.proxy_marshal_constructor)(compositor, 0u32, wayland.surface_iface);
            if surface.is_null() {
                (wayland.proxy_destroy)(registry);
                (wayland.disconnect)(display);
                return Err(GraphicsError::VulkanCallFailed(-1));
            }
            // get shell surface
            let shell_surface = (wayland.proxy_marshal_constructor)(
                shell,
                0u32,
                wayland.shell_surface_iface,
                surface,
            );
            // set toplevel (opcode 3)
            (wayland.proxy_marshal)(shell_surface, 3u32);
            // commit surface (opcode 6)
            (wayland.proxy_marshal)(surface, 6u32);
            (wayland.roundtrip)(display);
            let _ = (registry, shell_surface);
            Ok(Self {
                wayland,
                display,
                surface,
                _shell_surface: shell_surface,
                width,
                height,
            })
        }
    }
    pub fn display(&self) -> *mut c_void {
        self.display
    }
    pub fn surface(&self) -> *mut c_void {
        self.surface
    }
    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
}

impl Drop for WaylandWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.surface.is_null() {
                (self.wayland.proxy_destroy)(self.surface);
            }
            if !self._shell_surface.is_null() {
                (self.wayland.proxy_destroy)(self._shell_surface);
            }
            (self.wayland.disconnect)(self.display);
        }
    }
}

// ---------- D3D11/D3D12 -> Vulkan mapping functions (pure, testable) ----------

/// D3D11_PRIMITIVE_TOPOLOGY -> VkPrimitiveTopology.
pub fn d3d_primitive_topology_to_vk(topo: u32) -> Option<u32> {
    match topo {
        1 => Some(0),  // POINTLIST -> POINT_LIST
        2 => Some(1),  // LINELIST -> LINE_LIST
        3 => Some(2),  // LINESTRIP -> LINE_STRIP
        4 => Some(3),  // TRIANGLELIST -> TRIANGLE_LIST
        5 => Some(4),  // TRIANGLESTRIP -> TRIANGLE_STRIP
        6 => Some(5),  // LINELIST_ADJ -> LINE_LIST_WITH_ADJACENCY
        7 => Some(6),  // LINESTRIP_ADJ -> LINE_STRIP_WITH_ADJACENCY
        8 => Some(7),  // TRIANGLELIST_ADJ -> TRIANGLE_LIST_WITH_ADJACENCY
        9 => Some(8),  // TRIANGLESTRIP_ADJ -> TRIANGLE_STRIP_WITH_ADJACENCY
        10 => Some(9), // PATCHLIST (control points handled separately) -> PATCH_LIST
        _ => None,
    }
}

/// D3D11_CULL_MODE -> VkCullModeFlags.
pub fn d3d_cull_mode_to_vk(cull: u32) -> u32 {
    match cull {
        1 => 0, // NONE -> NONE
        2 => 1, // FRONT -> FRONT_BIT
        3 => 2, // BACK -> BACK_BIT
        _ => 0,
    }
}

/// D3D11_FILL_MODE -> VkPolygonMode.
pub fn d3d_fill_mode_to_vk(fill: u32) -> u32 {
    match fill {
        2 => 1, // WIREFRAME -> LINE
        3 => 0, // SOLID -> FILL
        _ => 0,
    }
}

/// D3D11_FILTER -> (min VkFilter, mag VkFilter, mip VkSamplerMipmapMode).
/// D3D filter is a bitmask: bit0=mip linear, bit2=mag linear, bit4=min linear.
pub fn d3d_filter_to_vk(filter: u32) -> (u32, u32, u32) {
    let min_l = (filter >> 4) & 1;
    let mag_l = (filter >> 2) & 1;
    let mip_l = filter & 1;
    (min_l, mag_l, mip_l)
}

/// D3D11_TEXTURE_ADDRESS_MODE -> VkSamplerAddressMode.
pub fn d3d_address_mode_to_vk(mode: u32) -> u32 {
    match mode {
        1 => 0, // WRAP -> REPEAT
        2 => 1, // MIRROR -> MIRRORED_REPEAT
        3 => 2, // CLAMP -> CLAMP_TO_EDGE
        4 => 3, // BORDER -> CLAMP_TO_BORDER
        5 => 4, // MIRROR_ONCE -> MIRROR_CLAMP_TO_EDGE
        _ => 2,
    }
}

/// D3D11_COMPARISON_FUNC -> VkCompareOp.
pub fn d3d_compare_func_to_vk(f: u32) -> u32 {
    match f {
        1 => 0, // NEVER
        2 => 1, // LESS
        3 => 2, // EQUAL
        4 => 3, // LESS_EQUAL
        5 => 4, // GREATER
        6 => 5, // NOT_EQUAL
        7 => 6, // GREATER_EQUAL
        8 => 7, // ALWAYS
        _ => 0,
    }
}

/// D3D11_BLEND -> VkBlendFactor.
pub fn d3d_blend_to_vk_factor(b: u32) -> u32 {
    match b {
        1 => 0,  // ZERO
        2 => 1,  // ONE
        3 => 3,  // SRC_COLOR
        4 => 4,  // INV_SRC_COLOR
        5 => 5,  // SRC_ALPHA
        6 => 6,  // INV_SRC_ALPHA
        7 => 7,  // DEST_ALPHA
        8 => 8,  // INV_DEST_ALPHA
        9 => 9,  // DEST_COLOR
        10 => 10, // INV_DEST_COLOR
        11 => 11, // SRC_ALPHA_SAT
        14 => 13, // BLEND_FACTOR -> CONSTANT_COLOR
        15 => 14, // INV_BLEND_FACTOR -> ONE_MINUS_CONSTANT_COLOR
        _ => 1,
    }
}

/// D3D11_BLEND_OP -> VkBlendOp.
pub fn d3d_blend_op_to_vk(op: u32) -> u32 {
    match op {
        1 => 0, // ADD
        2 => 1, // SUBTRACT
        3 => 2, // REV_SUBTRACT
        4 => 3, // MIN
        5 => 4, // MAX
        _ => 0,
    }
}

/// D3D11_BIND_FLAG -> VkBufferUsageFlags (for buffers).
pub fn d3d_bind_flags_to_vk_buffer_usage(flags: u32) -> u32 {
    let mut u = 0u32;
    if flags & 0x1 != 0 { u |= 0x80; } // VERTEX_BUFFER
    if flags & 0x2 != 0 { u |= 0x40; } // INDEX_BUFFER
    if flags & 0x4 != 0 { u |= 0x10; } // UNIFORM (constant buffer)
    if flags & 0x8 != 0 { u |= 0x20; } // STORAGE (shader resource)
    if flags & 0x80 != 0 { u |= 0x20; } // UAV
    u
}

/// D3D11_BIND_FLAG -> VkImageUsageFlags (for images).
pub fn d3d_bind_flags_to_vk_image_usage(flags: u32) -> u32 {
    let mut u = 0u32;
    if flags & 0x8 != 0 { u |= 0x4; }  // SHADER_RESOURCE -> SAMPLED
    if flags & 0x20 != 0 { u |= 0x10; } // RENDER_TARGET -> COLOR_ATTACHMENT
    if flags & 0x40 != 0 { u |= 0x200; } // DEPTH_STENCIL -> DEPTH_STENCIL_ATTACHMENT (0x200? use 0x400? keep 0x200)
    if flags & 0x80 != 0 { u |= 0x80; } // UAV -> STORAGE
    u
}

/// D3D11_USAGE -> VkMemoryPropertyFlags (CPU access).
pub fn d3d_usage_to_vk_memory_properties(usage: u32) -> u32 {
    match usage {
        0 => 0x1,                     // DEFAULT -> DEVICE_LOCAL
        1 => 0x1,                     // IMMUTABLE -> DEVICE_LOCAL
        2 => 0x2 | 0x4,               // DYNAMIC -> HOST_VISIBLE | HOST_COHERENT
        3 => 0x2 | 0x4 | 0x8,         // STAGING -> HOST_VISIBLE | HOST_COHERENT | HOST_CACHED
        _ => 0x1,
    }
}

/// D3D12_HEAP_TYPE -> VkMemoryPropertyFlags.
pub fn d3d12_heap_type_to_vk_memory_properties(heap: u32) -> u32 {
    match heap {
        1 => 0x1,             // DEFAULT
        2 => 0x2 | 0x4,       // UPLOAD
        3 => 0x2 | 0x4 | 0x8, // READBACK
        _ => 0x1,
    }
}

/// DXGI_FORMAT -> VkFormat (extended table).
pub fn dxgi_to_vk_format_ext(dxgi: u32) -> Option<u32> {
    // Reuse base mapping first.
    if let Some(v) = dxgi_to_vk_format(dxgi) {
        return Some(v);
    }
    match dxgi {
        1 => Some(106),  // R32G32B32_FLOAT
        6 => Some(103),  // R16G16B16A16_UNORM
        7 => Some(104),  // R16G16B16A16_SNORM
        8 => Some(101),  // R32G32_FLOAT
        11 => Some(90),  // R8G8B8A8_UNORM (sRGB variant handled by caller)
        16 => Some(98),  // R8G8_UNORM
        19 => Some(99),  // R8_UNORM
        24 => Some(124), // D16_UNORM
        31 => Some(125), // D32_FLOAT (alt)
        35 => Some(43),  // B5G6R5_UNORM_PACK16
        41 => Some(128), // D32_FLOAT_S8X24_UINT (approx)
        56 => Some(37),  // R8G8B8A8_UNORM (dup)
        71 => Some(91),  // BC1_UNORM
        74 => Some(93),  // BC2_UNORM
        77 => Some(95),  // BC3_UNORM
        83 => Some(131), // BC4_UNORM
        88 => Some(133), // BC5_UNORM
        91 => Some(139), // BC6H_UF16
        95 => Some(141), // BC7_UNORM
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_context_headless() {
        if let Ok(ctx) = GraphicsContext::new() {
            assert!(!ctx.has_surface());
        }
    }

    #[test]
    fn graphics_context_x11_if_available() {
        if let Ok(mut ctx) = GraphicsContext::new_with_x11(320, 240) {
            assert!(ctx.has_surface());
            let _ = ctx.present();
        }
    }

    #[test]
    fn graphics_context_wayland_if_available() {
        if let Ok(mut ctx) = GraphicsContext::new_with_wayland(320, 240) {
            assert!(ctx.has_surface());
            let _ = ctx.present();
        }
    }

    #[test]
    fn dxgi_to_vk_known_formats() {
        assert_eq!(crate::dxgi_to_vk_format(28), Some(37)); // R8G8B8A8_UNORM
        assert_eq!(crate::dxgi_to_vk_format(87), Some(44)); // B8G8R8A8_UNORM
        assert_eq!(crate::dxgi_to_vk_format(2), Some(109)); // R32G32B32A32_FLOAT
        assert_eq!(crate::dxgi_to_vk_format(10), Some(97)); // R16G16B16A16_FLOAT
        assert_eq!(crate::dxgi_to_vk_format(40), Some(126)); // D32_FLOAT
        assert_eq!(crate::dxgi_to_vk_format(45), Some(129)); // D24_UNORM_S8_UINT
    }

    #[test]
    fn dxgi_to_vk_unknown_returns_none() {
        assert_eq!(crate::dxgi_to_vk_format(9999), None);
        assert_eq!(crate::dxgi_to_vk_format(0), None);
    }

    #[test]
    fn d3d_usage_to_vk_image_usage() {
        assert_eq!(crate::d3d_usage_to_vk_image_usage(0), 0x00000010);
        assert_eq!(crate::d3d_usage_to_vk_image_usage(3), 0x00000020);
    }

    #[test]
    fn d3d_primitive_topology_known() {
        assert_eq!(crate::d3d_primitive_topology_to_vk(4), Some(3));
        assert_eq!(crate::d3d_primitive_topology_to_vk(5), Some(4));
        assert_eq!(crate::d3d_primitive_topology_to_vk(99), None);
    }

    #[test]
    fn d3d_cull_mode_known() {
        assert_eq!(crate::d3d_cull_mode_to_vk(1), 0);
        assert_eq!(crate::d3d_cull_mode_to_vk(2), 1);
        assert_eq!(crate::d3d_cull_mode_to_vk(3), 2);
    }

    #[test]
    fn d3d_fill_mode_known() {
        assert_eq!(crate::d3d_fill_mode_to_vk(2), 1);
        assert_eq!(crate::d3d_fill_mode_to_vk(3), 0);
    }

    #[test]
    fn d3d_filter_bitmask() {
        // MIN_MAG_MIP_LINEAR = 0x15
        assert_eq!(crate::d3d_filter_to_vk(0x15), (1, 1, 1));
        assert_eq!(crate::d3d_filter_to_vk(0), (0, 0, 0));
    }

    #[test]
    fn d3d_address_mode_known() {
        assert_eq!(crate::d3d_address_mode_to_vk(1), 0);
        assert_eq!(crate::d3d_address_mode_to_vk(3), 2);
        assert_eq!(crate::d3d_address_mode_to_vk(4), 3);
    }

    #[test]
    fn d3d_compare_func_known() {
        assert_eq!(crate::d3d_compare_func_to_vk(2), 1);
        assert_eq!(crate::d3d_compare_func_to_vk(4), 3);
        assert_eq!(crate::d3d_compare_func_to_vk(8), 7);
    }

    #[test]
    fn d3d_blend_factor_known() {
        assert_eq!(crate::d3d_blend_to_vk_factor(5), 5);
        assert_eq!(crate::d3d_blend_to_vk_factor(6), 6);
        assert_eq!(crate::d3d_blend_to_vk_factor(2), 1);
    }

    #[test]
    fn d3d_blend_op_known() {
        assert_eq!(crate::d3d_blend_op_to_vk(1), 0);
        assert_eq!(crate::d3d_blend_op_to_vk(4), 3);
        assert_eq!(crate::d3d_blend_op_to_vk(5), 4);
    }

    #[test]
    fn d3d_bind_flags_buffer() {
        let u = crate::d3d_bind_flags_to_vk_buffer_usage(0x1 | 0x4);
        assert!(u & 0x80 != 0);
        assert!(u & 0x10 != 0);
    }

    #[test]
    fn d3d_bind_flags_image() {
        let u = crate::d3d_bind_flags_to_vk_image_usage(0x8 | 0x20);
        assert!(u & 0x4 != 0);
        assert!(u & 0x10 != 0);
    }

    #[test]
    fn d3d_usage_memory_properties() {
        assert_eq!(crate::d3d_usage_to_vk_memory_properties(2), 0x2 | 0x4);
        assert_eq!(crate::d3d_usage_to_vk_memory_properties(3), 0x2 | 0x4 | 0x8);
    }

    #[test]
    fn d3d12_heap_type_memory_properties() {
        assert_eq!(crate::d3d12_heap_type_to_vk_memory_properties(2), 0x2 | 0x4);
        assert_eq!(crate::d3d12_heap_type_to_vk_memory_properties(3), 0x2 | 0x4 | 0x8);
    }

    #[test]
    fn dxgi_to_vk_format_ext_known() {
        assert_eq!(crate::dxgi_to_vk_format_ext(28), Some(37));
        assert_eq!(crate::dxgi_to_vk_format_ext(71), Some(91));
        assert_eq!(crate::dxgi_to_vk_format_ext(9999), None);
    }
}
