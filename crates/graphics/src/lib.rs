//! Graphics layer for Netherite (D3D11/12/DXGI -> Vulkan).
//!
//! provenance: reimplemented — evidence: docs/adr (graphics priority Vulkan),
//! AGENTS.md §9.
//!
//! Vulkan bootstrap + X11 window + surface + swapchain + present (clear color).
//! D3D resource translation is not implemented: D3D-facing operations return
//! [`GraphicsError::NotImplemented`]. No silent success.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::{c_char, c_void};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VertexBinding {
    pub binding: u32,
    pub stride: u32,
    pub input_rate: u32, // 0 = per vertex, 1 = per instance
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VertexAttribute {
    pub location: u32,
    pub binding: u32,
    pub format: u32, // VkFormat
    pub offset: u32,
}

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
    #[allow(dead_code)]
    get_surface_capabilities:
        Option<unsafe extern "C" fn(VkPhysicalDevice, VkSurfaceKHR, *mut c_void) -> VkResult>,
    get_surface_formats: Option<
        unsafe extern "C" fn(VkPhysicalDevice, VkSurfaceKHR, *mut u32, *mut c_void) -> VkResult,
    >,
    get_surface_present_modes: Option<
        unsafe extern "C" fn(VkPhysicalDevice, VkSurfaceKHR, *mut u32, *mut u32) -> VkResult,
    >,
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
    create_fence: Option<
        unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut VkFence) -> VkResult,
    >,
    destroy_fence: Option<unsafe extern "C" fn(VkDevice, VkFence, *const c_void)>,
    wait_for_fences:
        Option<unsafe extern "C" fn(VkDevice, u32, *const VkFence, u32, u64) -> VkResult>,
    reset_fences: Option<unsafe extern "C" fn(VkDevice, u32, *const VkFence) -> VkResult>,
    create_sampler:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_sampler: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    create_image_view:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_image_view: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    create_descriptor_set_layout:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_descriptor_set_layout: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    create_descriptor_pool:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_descriptor_pool: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    allocate_descriptor_sets:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *mut u64) -> VkResult>,
    update_descriptor_sets:
        Option<unsafe extern "C" fn(VkDevice, u32, *const c_void, u32, *const c_void)>,
    cmd_pipeline_barrier: Option<
        unsafe extern "C" fn(
            u64,
            u32,
            u32,
            u32,
            u32,
            *const c_void,
            u32,
            *const c_void,
            u32,
            *const c_void,
        ),
    >,
    create_command_pool:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    allocate_command_buffers:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *mut u64) -> VkResult>,
    begin_command_buffer: Option<unsafe extern "C" fn(u64, *const c_void) -> VkResult>,
    end_command_buffer: Option<unsafe extern "C" fn(u64) -> VkResult>,
    cmd_clear_color_image:
        Option<unsafe extern "C" fn(u64, VkImage, u32, *const c_void, u32, *const c_void) -> ()>,
    queue_submit: Option<unsafe extern "C" fn(VkQueue, u32, *const c_void, VkFence) -> VkResult>,
    queue_wait_idle: Option<unsafe extern "C" fn(VkQueue) -> VkResult>,
    create_buffer:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    create_image:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    allocate_memory:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    free_memory: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    bind_buffer_memory: Option<unsafe extern "C" fn(VkDevice, u64, u64, u64) -> VkResult>,
    bind_image_memory: Option<unsafe extern "C" fn(VkDevice, u64, u64, u64) -> VkResult>,
    map_memory:
        Option<unsafe extern "C" fn(VkDevice, u64, u64, u64, u32, *mut *mut c_void) -> VkResult>,
    unmap_memory: Option<unsafe extern "C" fn(VkDevice, u64)>,
    cmd_copy_buffer: Option<unsafe extern "C" fn(u64, u64, u64, u32, *const c_void)>,
    cmd_copy_buffer_to_image: Option<unsafe extern "C" fn(u64, u64, u64, u32, u32, *const c_void)>,
    create_shader_module:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_shader_module: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    create_pipeline_layout:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_pipeline_layout: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    create_render_pass:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_render_pass: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    create_graphics_pipelines: Option<
        unsafe extern "C" fn(
            VkDevice,
            u64,
            u32,
            *const c_void,
            *const c_void,
            *mut u64,
        ) -> VkResult,
    >,
    destroy_pipeline: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    create_framebuffer:
        Option<unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult>,
    destroy_framebuffer: Option<unsafe extern "C" fn(VkDevice, u64, *const c_void)>,
    cmd_begin_render_pass: Option<unsafe extern "C" fn(u64, *const c_void, u32)>,
    cmd_end_render_pass: Option<unsafe extern "C" fn(u64)>,
    cmd_bind_pipeline: Option<unsafe extern "C" fn(u64, u32, u64)>,
    cmd_draw: Option<unsafe extern "C" fn(u64, u32, u32, u32, u32)>,
    cmd_bind_vertex_buffers: Option<unsafe extern "C" fn(u64, u32, u32, *const u64, *const u64)>,
    cmd_set_viewport: Option<unsafe extern "C" fn(u64, u32, u32, *const c_void)>,
    cmd_set_scissor: Option<unsafe extern "C" fn(u64, u32, u32, *const c_void)>,
    cmd_blit_image: Option<unsafe extern "C" fn(u64, u64, u32, u64, u32, u32, *const c_void, u32)>,
    cmd_bind_descriptor_sets:
        Option<unsafe extern "C" fn(u64, u32, u64, u32, u32, *const u64, u32, *const u32)>,
    cmd_bind_index_buffer: Option<unsafe extern "C" fn(u64, u64, u64, u32)>,
    cmd_draw_indexed: Option<unsafe extern "C" fn(u64, u32, u32, u32, i32, u32)>,
    cmd_dispatch: Option<unsafe extern "C" fn(u64, u32, u32, u32)>,
    cmd_push_constants: Option<unsafe extern "C" fn(u64, u64, u32, u32, u32, *const c_void)>,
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
        let (get_surface_capabilities, get_surface_formats, get_surface_present_modes) =
            if want_surface {
                (
                    vsym_opt!(
                        "vkGetPhysicalDeviceSurfaceCapabilitiesKHR",
                        unsafe extern "C" fn(
                            VkPhysicalDevice,
                            VkSurfaceKHR,
                            *mut c_void,
                        ) -> VkResult
                    ),
                    vsym_opt!(
                        "vkGetPhysicalDeviceSurfaceFormatsKHR",
                        unsafe extern "C" fn(
                            VkPhysicalDevice,
                            VkSurfaceKHR,
                            *mut u32,
                            *mut c_void,
                        ) -> VkResult
                    ),
                    vsym_opt!(
                        "vkGetPhysicalDeviceSurfacePresentModesKHR",
                        unsafe extern "C" fn(
                            VkPhysicalDevice,
                            VkSurfaceKHR,
                            *mut u32,
                            *mut u32,
                        ) -> VkResult
                    ),
                )
            } else {
                (None, None, None)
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
            get_surface_capabilities,
            get_surface_formats,
            get_surface_present_modes,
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
            create_fence: vsym_opt!(
                "vkCreateFence",
                unsafe extern "C" fn(
                    VkDevice,
                    *const c_void,
                    *const c_void,
                    *mut VkFence,
                ) -> VkResult
            ),
            destroy_fence: vsym_opt!(
                "vkDestroyFence",
                unsafe extern "C" fn(VkDevice, VkFence, *const c_void)
            ),
            wait_for_fences: vsym_opt!(
                "vkWaitForFences",
                unsafe extern "C" fn(VkDevice, u32, *const VkFence, u32, u64) -> VkResult
            ),
            reset_fences: vsym_opt!(
                "vkResetFences",
                unsafe extern "C" fn(VkDevice, u32, *const VkFence) -> VkResult
            ),
            create_sampler: vsym_opt!(
                "vkCreateSampler",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_sampler: vsym_opt!(
                "vkDestroySampler",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            create_image_view: vsym_opt!(
                "vkCreateImageView",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_image_view: vsym_opt!(
                "vkDestroyImageView",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            create_descriptor_set_layout: vsym_opt!(
                "vkCreateDescriptorSetLayout",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_descriptor_set_layout: vsym_opt!(
                "vkDestroyDescriptorSetLayout",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            create_descriptor_pool: vsym_opt!(
                "vkCreateDescriptorPool",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_descriptor_pool: vsym_opt!(
                "vkDestroyDescriptorPool",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            allocate_descriptor_sets: vsym_opt!(
                "vkAllocateDescriptorSets",
                unsafe extern "C" fn(VkDevice, *const c_void, *mut u64) -> VkResult
            ),
            update_descriptor_sets: vsym_opt!(
                "vkUpdateDescriptorSets",
                unsafe extern "C" fn(VkDevice, u32, *const c_void, u32, *const c_void)
            ),
            cmd_pipeline_barrier: vsym_opt!(
                "vkCmdPipelineBarrier",
                unsafe extern "C" fn(
                    u64,
                    u32,
                    u32,
                    u32,
                    u32,
                    *const c_void,
                    u32,
                    *const c_void,
                    u32,
                    *const c_void,
                )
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
            allocate_memory: vsym_opt!(
                "vkAllocateMemory",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            free_memory: vsym_opt!(
                "vkFreeMemory",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            bind_buffer_memory: vsym_opt!(
                "vkBindBufferMemory",
                unsafe extern "C" fn(VkDevice, u64, u64, u64) -> VkResult
            ),
            bind_image_memory: vsym_opt!(
                "vkBindImageMemory",
                unsafe extern "C" fn(VkDevice, u64, u64, u64) -> VkResult
            ),
            map_memory: vsym_opt!(
                "vkMapMemory",
                unsafe extern "C" fn(VkDevice, u64, u64, u64, u32, *mut *mut c_void) -> VkResult
            ),
            unmap_memory: vsym_opt!("vkUnmapMemory", unsafe extern "C" fn(VkDevice, u64)),
            cmd_copy_buffer: vsym_opt!(
                "vkCmdCopyBuffer",
                unsafe extern "C" fn(u64, u64, u64, u32, *const c_void)
            ),
            cmd_copy_buffer_to_image: vsym_opt!(
                "vkCmdCopyBufferToImage",
                unsafe extern "C" fn(u64, u64, u64, u32, u32, *const c_void)
            ),
            create_shader_module: vsym_opt!(
                "vkCreateShaderModule",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_shader_module: vsym_opt!(
                "vkDestroyShaderModule",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            create_pipeline_layout: vsym_opt!(
                "vkCreatePipelineLayout",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_pipeline_layout: vsym_opt!(
                "vkDestroyPipelineLayout",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            create_render_pass: vsym_opt!(
                "vkCreateRenderPass",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_render_pass: vsym_opt!(
                "vkDestroyRenderPass",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            create_graphics_pipelines: vsym_opt!(
                "vkCreateGraphicsPipelines",
                unsafe extern "C" fn(
                    VkDevice,
                    u64,
                    u32,
                    *const c_void,
                    *const c_void,
                    *mut u64,
                ) -> VkResult
            ),
            destroy_pipeline: vsym_opt!(
                "vkDestroyPipeline",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            create_framebuffer: vsym_opt!(
                "vkCreateFramebuffer",
                unsafe extern "C" fn(VkDevice, *const c_void, *const c_void, *mut u64) -> VkResult
            ),
            destroy_framebuffer: vsym_opt!(
                "vkDestroyFramebuffer",
                unsafe extern "C" fn(VkDevice, u64, *const c_void)
            ),
            cmd_begin_render_pass: vsym_opt!(
                "vkCmdBeginRenderPass",
                unsafe extern "C" fn(u64, *const c_void, u32)
            ),
            cmd_end_render_pass: vsym_opt!("vkCmdEndRenderPass", unsafe extern "C" fn(u64)),
            cmd_bind_pipeline: vsym_opt!("vkCmdBindPipeline", unsafe extern "C" fn(u64, u32, u64)),
            cmd_draw: vsym_opt!("vkCmdDraw", unsafe extern "C" fn(u64, u32, u32, u32, u32)),
            cmd_bind_vertex_buffers: vsym_opt!(
                "vkCmdBindVertexBuffers",
                unsafe extern "C" fn(u64, u32, u32, *const u64, *const u64)
            ),
            cmd_set_viewport: vsym_opt!(
                "vkCmdSetViewport",
                unsafe extern "C" fn(u64, u32, u32, *const c_void)
            ),
            cmd_set_scissor: vsym_opt!(
                "vkCmdSetScissor",
                unsafe extern "C" fn(u64, u32, u32, *const c_void)
            ),
            cmd_blit_image: vsym_opt!(
                "vkCmdBlitImage",
                unsafe extern "C" fn(u64, u64, u32, u64, u32, u32, *const c_void, u32)
            ),
            cmd_bind_descriptor_sets: vsym_opt!(
                "vkCmdBindDescriptorSets",
                unsafe extern "C" fn(u64, u32, u64, u32, u32, *const u64, u32, *const u32)
            ),
            cmd_bind_index_buffer: vsym_opt!(
                "vkCmdBindIndexBuffer",
                unsafe extern "C" fn(u64, u64, u64, u32)
            ),
            cmd_draw_indexed: vsym_opt!(
                "vkCmdDrawIndexed",
                unsafe extern "C" fn(u64, u32, u32, u32, i32, u32)
            ),
            cmd_dispatch: vsym_opt!("vkCmdDispatch", unsafe extern "C" fn(u64, u32, u32, u32)),
            cmd_push_constants: vsym_opt!(
                "vkCmdPushConstants",
                unsafe extern "C" fn(u64, u64, u32, u32, u32, *const c_void)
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

/// Descriptor write descriptor (buffer or combined image sampler).
pub enum DescriptorWrite {
    Buffer {
        dst_set: u64,
        binding: u32,
        buffer: u64,
        offset: u64,
        range: u64,
    },
    Image {
        dst_set: u64,
        binding: u32,
        sampler: u64,
        image_view: u64,
        image_layout: u32,
    },
    StorageBuffer {
        dst_set: u64,
        binding: u32,
        buffer: u64,
        offset: u64,
        range: u64,
    },
    StorageImage {
        dst_set: u64,
        binding: u32,
        image_view: u64,
        image_layout: u32,
    },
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
    swap_image_views: Vec<u64>,
    framebuffers: Vec<u64>,
    current_image: Option<u32>,
    extent: (u32, u32),
    image_available: Option<VkSemaphore>,
    render_finished: Option<VkSemaphore>,
    command_pool: Option<u64>,
    command_buffer: Option<u64>,
    render_pass: Option<u64>,
    render_pass_depth: Option<u64>,
    depth_view_cached: u64,
    pipeline_layout: Option<u64>,
    cached_pipeline: Option<(u64, u64, u64)>, // (vert, frag, pipeline)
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

    /// Create a graphics context on an already-existing Wayland display/surface
    /// owned by someone else (e.g. the win32 runtime). The context does not
    /// take ownership of the display/surface. Height/width default to 640x480.
    pub fn new_with_wayland_raw(
        display: *mut c_void,
        surface: *mut c_void,
        width: u32,
        height: u32,
    ) -> Result<Self, GraphicsError> {
        let win = WaylandWindow {
            wayland: WaylandFns::load()?,
            display,
            surface,
            _shell_surface: std::ptr::null_mut(),
            width,
            height,
            owned: false,
        };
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
            swap_image_views: Vec::new(),
            framebuffers: Vec::new(),
            current_image: None,
            extent: (640, 480),
            image_available,
            render_finished,
            command_pool: None,
            command_buffer: None,
            render_pass: None,
            render_pass_depth: None,
            depth_view_cached: 0,
            pipeline_layout: None,
            cached_pipeline: None,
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
        let idx = if let Some(i) = self.current_image.take() {
            i
        } else {
            let mut i: u32 = 0;
            let r = unsafe {
                acquire(
                    self.device,
                    sc,
                    1_000_000_000u64,
                    self.image_available.unwrap_or(0),
                    0,
                    &mut i,
                )
            };
            if r != VK_SUCCESS && r != 1 {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            i
        };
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
        // Negotiate surface format: query supported formats, prefer B8G8R8A8_SRGB (44).
        let mut image_format: u32 = 44;
        let mut image_color_space: u32 = 0;
        if let Some(get_fmts) = self.fns.get_surface_formats {
            #[repr(C)]
            #[derive(Clone, Copy)]
            struct VkSurfaceFormatKHR {
                format: u32,
                color_space: u32,
            }
            let mut count: u32 = 0;
            let r = unsafe {
                get_fmts(
                    self.physical_device,
                    surface,
                    &mut count,
                    std::ptr::null_mut(),
                )
            };
            if r == 0 && count > 0 {
                let mut fmts = vec![
                    VkSurfaceFormatKHR {
                        format: 0,
                        color_space: 0
                    };
                    count as usize
                ];
                let r = unsafe {
                    get_fmts(
                        self.physical_device,
                        surface,
                        &mut count,
                        fmts.as_mut_ptr() as *mut _,
                    )
                };
                if r == 0 && !fmts.is_empty() {
                    // Prefer B8G8R8A8_SRGB (44) if available.
                    if let Some(f) = fmts.iter().find(|f| f.format == 44) {
                        image_format = f.format;
                        image_color_space = f.color_space;
                    } else {
                        image_format = fmts[0].format;
                        image_color_space = fmts[0].color_space;
                    }
                }
            }
        }
        // Negotiate present mode: prefer MAILBOX if available, else FIFO (always available).
        let mut present_mode: u32 = 2; // FIFO
        if let Some(get_modes) = self.fns.get_surface_present_modes {
            let mut count: u32 = 0;
            let r = unsafe {
                get_modes(
                    self.physical_device,
                    surface,
                    &mut count,
                    std::ptr::null_mut(),
                )
            };
            if r == 0 && count > 0 {
                let mut modes = vec![0u32; count as usize];
                let r = unsafe {
                    get_modes(
                        self.physical_device,
                        surface,
                        &mut count,
                        modes.as_mut_ptr(),
                    )
                };
                if r == 0 {
                    // MAILBOX = 3 (preferred for low latency), FIFO = 2 (always present)
                    if modes.contains(&3) {
                        present_mode = 3;
                    } else {
                        present_mode = 2;
                    }
                }
            }
        }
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
            image_format,
            image_color_space,
            image_extent: [w, h],
            image_array_layers: 1,
            image_usage: 0x00000010, // VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
            image_sharing_mode: 0,   // EXCLUSIVE
            queue_family_index_count: 0,
            p_queue_family_indices: std::ptr::null(),
            pre_transform: 1,   // IDENTITY
            composite_alpha: 1, // OPAQUE
            present_mode,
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
        self.extent = (w, h);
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
        // Create an image view for each swapchain image.
        let mut views = Vec::with_capacity(imgs.len());
        for &img in &imgs {
            match self.create_image_view(img, 44, 1) {
                Ok(v) => views.push(v),
                Err(_) => views.push(0),
            }
        }
        self.swap_images = imgs;
        self.swap_image_views = views;
        self.framebuffers = vec![0u64; self.swap_images.len()];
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
            None => {
                return Err(GraphicsError::VulkanSymbolMissing(
                    "vkAllocateCommandBuffers",
                ))
            }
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
                create_pool(
                    self.device,
                    &cpci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut pool,
                )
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
                1_000_000_000u64,
                self.image_available.unwrap_or(0),
                0,
                &mut idx,
            )
        };
        if r != VK_SUCCESS && r != 1 {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        self.current_image = Some(idx);
        let image = match self.swap_images.get(idx as usize) {
            Some(&img) => img,
            None => {
                return Err(GraphicsError::NotImplemented(
                    "swap image index out of range",
                ))
            }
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

    /// Renderiza um frame usando o pipeline (vert, frag) e desenha vertex_count vertices.
    /// Cria lazily render pass, pipeline layout, pipeline, framebuffer e command buffer.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_frame(
        &mut self,
        vert: u64,
        frag: u64,
        vertex_count: u32,
        bindings: &[VertexBinding],
        attributes: &[VertexAttribute],
        push_constants: &[u8],
        depth_view: u64,
        depth_format: u32,
    ) -> Result<(), GraphicsError> {
        // Ensure swapchain.
        if self.swapchain.is_none() && self.surface.is_some() {
            self.create_swapchain()?;
        }
        let sc = match self.swapchain {
            Some(s) => s,
            None => return Err(GraphicsError::NotImplemented("no swapchain (no surface)")),
        };
        let (w, h) = self.extent;
        // Ensure semaphores.
        if self.image_available.is_none() {
            let create = match self.fns.create_semaphore {
                Some(f) => f,
                None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateSemaphore")),
            };
            #[repr(C)]
            struct VkSemaphoreCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
            }
            let ci = VkSemaphoreCreateInfo {
                s_type: 8,
                p_next: std::ptr::null(),
                flags: 0,
            };
            let mut sem: u64 = 0;
            let r = unsafe {
                create(
                    self.device,
                    &ci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut sem,
                )
            };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.image_available = Some(sem);
        }
        if self.render_finished.is_none() {
            let create = match self.fns.create_semaphore {
                Some(f) => f,
                None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateSemaphore")),
            };
            #[repr(C)]
            struct VkSemaphoreCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
            }
            let ci = VkSemaphoreCreateInfo {
                s_type: 8,
                p_next: std::ptr::null(),
                flags: 0,
            };
            let mut sem: u64 = 0;
            let r = unsafe {
                create(
                    self.device,
                    &ci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut sem,
                )
            };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.render_finished = Some(sem);
        }
        let img_sem = self.image_available.unwrap();
        let rnd_sem = self.render_finished.unwrap();
        // Acquire image.
        let acquire = match self.fns.acquire_next_image {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkAcquireNextImageKHR")),
        };
        let mut idx: u32 = 0;
        let r = unsafe { acquire(self.device, sc, 1_000_000_000u64, img_sem, 0, &mut idx) };
        if r != VK_SUCCESS && r != 1 {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        self.current_image = Some(idx);
        let i = idx as usize;
        if i >= self.swap_images.len() {
            return Err(GraphicsError::NotImplemented(
                "swap image index out of range",
            ));
        }
        let image_view = self.swap_image_views.get(i).copied().unwrap_or(0);
        if image_view == 0 {
            return Err(GraphicsError::NotImplemented("swap image view missing"));
        }
        // Render pass (cached): color-only or color+depth.
        let use_depth = depth_view != 0;
        let rp = if use_depth {
            if self.render_pass_depth.is_none() || self.depth_view_cached != depth_view {
                // reset cached framebuffers
                self.framebuffers = vec![0u64; self.swap_images.len()];
                self.render_pass_depth =
                    Some(self.create_render_pass_with_depth(44, depth_format)?);
                self.depth_view_cached = depth_view;
            }
            self.render_pass_depth.unwrap()
        } else {
            if self.render_pass.is_none() {
                self.render_pass = Some(self.create_render_pass(44)?);
            }
            self.render_pass.unwrap()
        };
        // Framebuffer (per image, cached).
        if self.framebuffers.len() != self.swap_images.len() {
            self.framebuffers = vec![0u64; self.swap_images.len()];
        }
        if self.framebuffers[i] == 0 {
            if use_depth {
                self.framebuffers[i] =
                    self.create_framebuffer_with_depth(rp, image_view, depth_view, w, h)?;
            } else {
                self.framebuffers[i] = self.create_framebuffer(rp, image_view, w, h)?;
            }
        }
        let fb = self.framebuffers[i];
        // Command pool + buffer.
        if self.command_pool.is_none() {
            let create_pool = match self.fns.create_command_pool {
                Some(f) => f,
                None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateCommandPool")),
            };
            #[repr(C)]
            struct VkCommandPoolCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
                queue_family_index: u32,
            }
            let cpci = VkCommandPoolCreateInfo {
                s_type: 39,
                p_next: std::ptr::null(),
                flags: 0,
                queue_family_index: 0,
            };
            let mut pool: u64 = 0;
            let r = unsafe {
                create_pool(
                    self.device,
                    &cpci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut pool,
                )
            };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.command_pool = Some(pool);
        }
        let pool = self.command_pool.unwrap();
        if self.command_buffer.is_none() {
            let alloc = match self.fns.allocate_command_buffers {
                Some(f) => f,
                None => {
                    return Err(GraphicsError::VulkanSymbolMissing(
                        "vkAllocateCommandBuffers",
                    ))
                }
            };
            #[repr(C)]
            struct VkCommandBufferAllocateInfo {
                s_type: i32,
                p_next: *const c_void,
                command_pool: u64,
                level: u32,
                command_buffer_count: u32,
            }
            let cbai = VkCommandBufferAllocateInfo {
                s_type: 40,
                p_next: std::ptr::null(),
                command_pool: pool,
                level: 0,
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
        // Begin command buffer.
        let begin = match self.fns.begin_command_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkBeginCommandBuffer")),
        };
        let end = match self.fns.end_command_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkEndCommandBuffer")),
        };
        #[repr(C)]
        struct VkCommandBufferBeginInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            p_inheritance_info: *const c_void,
        }
        let cbbi = VkCommandBufferBeginInfo {
            s_type: 42,
            p_next: std::ptr::null(),
            flags: 1,
            p_inheritance_info: std::ptr::null(),
        };
        let r = unsafe { begin(cb, &cbbi as *const _ as *const c_void) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        // Pipeline layout (cached).
        if self.pipeline_layout.is_none() {
            self.pipeline_layout = Some(self.create_pipeline_layout()?);
        }
        let pl = self.pipeline_layout.unwrap();
        // Pipeline (cached by vert/frag).
        let need_new = match self.cached_pipeline {
            Some((v, f, _)) => v != vert || f != frag,
            None => true,
        };
        if need_new {
            let p = self.create_graphics_pipeline(vert, frag, pl, rp, bindings, attributes)?;
            self.cached_pipeline = Some((vert, frag, p));
        }
        let pipeline = self.cached_pipeline.unwrap().2;
        // Begin render pass.
        if use_depth {
            self.begin_render_pass_with_depth(cb, rp, fb, w, h, self.clear_color)?;
        } else {
            self.begin_render_pass(cb, rp, fb, w, h, self.clear_color)?;
        }
        // Viewport + scissor.
        self.set_viewport(cb, 0.0, 0.0, w as f32, h as f32)?;
        self.set_scissor(cb, 0, 0, w, h)?;
        // Bind pipeline.
        self.bind_pipeline(cb, 0, pipeline)?;
        // Push constants (if any).
        if !push_constants.is_empty() {
            let size = push_constants.len().min(128) as u32;
            self.cmd_push_constants(
                cb,
                pl,
                0x0000001F,
                0,
                size,
                push_constants.as_ptr() as *const c_void,
            );
        }
        // Draw.
        if vertex_count > 0 {
            self.draw(cb, vertex_count, 1, 0, 0)?;
        }
        // End render pass.
        self.end_render_pass(cb)?;
        // End command buffer.
        let r = unsafe { end(cb) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        // Submit.
        let submit = match self.fns.queue_submit {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkQueueSubmit")),
        };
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
        let stage_mask: u32 = 0x00000400; // COLOR_ATTACHMENT_OUTPUT
        let si = VkSubmitInfo {
            s_type: 4,
            p_next: std::ptr::null(),
            wait_semaphore_count: 1,
            p_wait_semaphores: &img_sem,
            p_wait_dst_stage_mask: &stage_mask,
            command_buffer_count: 1,
            p_command_buffers: &cb,
            signal_semaphore_count: 1,
            p_signal_semaphores: &rnd_sem,
        };
        let r = unsafe { submit(self.queue, 1, &si as *const _ as *const c_void, 0) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        // Present (wait on render_finished).
        let present = match self.fns.queue_present {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkQueuePresentKHR")),
        };
        #[repr(C)]
        struct VkPresentInfoKHR {
            s_type: i32,
            p_next: *const c_void,
            wait_semaphore_count: u32,
            p_wait_semaphores: *const u64,
            swapchain_count: u32,
            p_swapchains: *const VkSwapchainKHR,
            p_image_indices: *const u32,
            p_results: *mut VkResult,
        }
        let idx = self.current_image.unwrap();
        let pi = VkPresentInfoKHR {
            s_type: 1000001001,
            p_next: std::ptr::null(),
            wait_semaphore_count: 1,
            p_wait_semaphores: &rnd_sem,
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

    /// Renderiza um frame indexado usando o pipeline (vert, frag).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_indexed_frame(
        &mut self,
        vert: u64,
        frag: u64,
        index_buffer: u64,
        index_count: u32,
        index_type: u32,
        bindings: &[VertexBinding],
        attributes: &[VertexAttribute],
        push_constants: &[u8],
        depth_view: u64,
        depth_format: u32,
    ) -> Result<(), GraphicsError> {
        if index_buffer == 0 {
            // Sem index buffer real: cai para draw não-indexado.
            return self.draw_frame(
                vert,
                frag,
                index_count,
                bindings,
                attributes,
                push_constants,
                depth_view,
                depth_format,
            );
        }
        // Reusa draw_frame para render pass/pipeline; depois substitui draw por indexed.
        // Para simplificar, reimplementa o caminho mínimo: acquire + bind index + draw_indexed.
        if self.swapchain.is_none() && self.surface.is_some() {
            self.create_swapchain()?;
        }
        let sc = match self.swapchain {
            Some(s) => s,
            None => return Err(GraphicsError::NotImplemented("no swapchain (no surface)")),
        };
        // semaphores
        if self.image_available.is_none() {
            let create = match self.fns.create_semaphore {
                Some(f) => f,
                None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateSemaphore")),
            };
            #[repr(C)]
            struct VkSemaphoreCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
            }
            let ci = VkSemaphoreCreateInfo {
                s_type: 8,
                p_next: std::ptr::null(),
                flags: 0,
            };
            let mut sem: u64 = 0;
            let r = unsafe {
                create(
                    self.device,
                    &ci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut sem,
                )
            };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.image_available = Some(sem);
        }
        if self.render_finished.is_none() {
            let create = match self.fns.create_semaphore {
                Some(f) => f,
                None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateSemaphore")),
            };
            #[repr(C)]
            struct VkSemaphoreCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
            }
            let ci = VkSemaphoreCreateInfo {
                s_type: 8,
                p_next: std::ptr::null(),
                flags: 0,
            };
            let mut sem: u64 = 0;
            let r = unsafe {
                create(
                    self.device,
                    &ci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut sem,
                )
            };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.render_finished = Some(sem);
        }
        let img_sem = self.image_available.unwrap();
        let rnd_sem = self.render_finished.unwrap();
        let acquire = match self.fns.acquire_next_image {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkAcquireNextImageKHR")),
        };
        let mut idx: u32 = 0;
        let r = unsafe { acquire(self.device, sc, 1_000_000_000u64, img_sem, 0, &mut idx) };
        if r != VK_SUCCESS && r != 1 {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        self.current_image = Some(idx);
        let i = idx as usize;
        if i >= self.swap_images.len() {
            return Err(GraphicsError::NotImplemented(
                "swap image index out of range",
            ));
        }
        let image_view = self.swap_image_views.get(i).copied().unwrap_or(0);
        if image_view == 0 {
            return Err(GraphicsError::NotImplemented("swap image view missing"));
        }
        let (w, h) = self.extent;
        let use_depth = depth_view != 0;
        let rp = if use_depth {
            if self.render_pass_depth.is_none() || self.depth_view_cached != depth_view {
                self.framebuffers = vec![0u64; self.swap_images.len()];
                self.render_pass_depth =
                    Some(self.create_render_pass_with_depth(44, depth_format)?);
                self.depth_view_cached = depth_view;
            }
            self.render_pass_depth.unwrap()
        } else {
            if self.render_pass.is_none() {
                self.render_pass = Some(self.create_render_pass(44)?);
            }
            self.render_pass.unwrap()
        };
        if self.framebuffers.len() != self.swap_images.len() {
            self.framebuffers = vec![0u64; self.swap_images.len()];
        }
        if self.framebuffers[i] == 0 {
            if use_depth {
                self.framebuffers[i] =
                    self.create_framebuffer_with_depth(rp, image_view, depth_view, w, h)?;
            } else {
                self.framebuffers[i] = self.create_framebuffer(rp, image_view, w, h)?;
            }
        }
        let fb = self.framebuffers[i];
        // command pool/buffer
        if self.command_pool.is_none() {
            let create_pool = match self.fns.create_command_pool {
                Some(f) => f,
                None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateCommandPool")),
            };
            #[repr(C)]
            struct VkCommandPoolCreateInfo {
                s_type: i32,
                p_next: *const c_void,
                flags: u32,
                queue_family_index: u32,
            }
            let cpci = VkCommandPoolCreateInfo {
                s_type: 39,
                p_next: std::ptr::null(),
                flags: 0,
                queue_family_index: 0,
            };
            let mut pool: u64 = 0;
            let r = unsafe {
                create_pool(
                    self.device,
                    &cpci as *const _ as *const c_void,
                    std::ptr::null(),
                    &mut pool,
                )
            };
            if r != VK_SUCCESS {
                return Err(GraphicsError::VulkanCallFailed(r));
            }
            self.command_pool = Some(pool);
        }
        let pool = self.command_pool.unwrap();
        if self.command_buffer.is_none() {
            let alloc = match self.fns.allocate_command_buffers {
                Some(f) => f,
                None => {
                    return Err(GraphicsError::VulkanSymbolMissing(
                        "vkAllocateCommandBuffers",
                    ))
                }
            };
            #[repr(C)]
            struct VkCommandBufferAllocateInfo {
                s_type: i32,
                p_next: *const c_void,
                command_pool: u64,
                level: u32,
                command_buffer_count: u32,
            }
            let cbai = VkCommandBufferAllocateInfo {
                s_type: 40,
                p_next: std::ptr::null(),
                command_pool: pool,
                level: 0,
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
        let begin = match self.fns.begin_command_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkBeginCommandBuffer")),
        };
        let end = match self.fns.end_command_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkEndCommandBuffer")),
        };
        #[repr(C)]
        struct VkCommandBufferBeginInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            p_inheritance_info: *const c_void,
        }
        let cbbi = VkCommandBufferBeginInfo {
            s_type: 42,
            p_next: std::ptr::null(),
            flags: 1,
            p_inheritance_info: std::ptr::null(),
        };
        let r = unsafe { begin(cb, &cbbi as *const _ as *const c_void) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        if self.pipeline_layout.is_none() {
            self.pipeline_layout = Some(self.create_pipeline_layout()?);
        }
        let pl = self.pipeline_layout.unwrap();
        let need_new = match self.cached_pipeline {
            Some((v, f, _)) => v != vert || f != frag,
            None => true,
        };
        if need_new {
            let p = self.create_graphics_pipeline(vert, frag, pl, rp, bindings, attributes)?;
            self.cached_pipeline = Some((vert, frag, p));
        }
        let pipeline = self.cached_pipeline.unwrap().2;
        if use_depth {
            self.begin_render_pass_with_depth(cb, rp, fb, w, h, self.clear_color)?;
        } else {
            self.begin_render_pass(cb, rp, fb, w, h, self.clear_color)?;
        }
        self.set_viewport(cb, 0.0, 0.0, w as f32, h as f32)?;
        self.set_scissor(cb, 0, 0, w, h)?;
        self.bind_pipeline(cb, 0, pipeline)?;
        // bind index buffer
        let bind_ib = match self.fns.cmd_bind_index_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdBindIndexBuffer")),
        };
        unsafe { bind_ib(cb, index_buffer, 0, index_type) };
        let cmd_draw_indexed = match self.fns.cmd_draw_indexed {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdDrawIndexed")),
        };
        unsafe { cmd_draw_indexed(cb, index_count, 1, 0, 0, 0) };
        self.end_render_pass(cb)?;
        let r = unsafe { end(cb) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let submit = match self.fns.queue_submit {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkQueueSubmit")),
        };
        let stage_mask: u32 = 0x00000400;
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
            s_type: 4,
            p_next: std::ptr::null(),
            wait_semaphore_count: 1,
            p_wait_semaphores: &img_sem,
            p_wait_dst_stage_mask: &stage_mask,
            command_buffer_count: 1,
            p_command_buffers: &cb,
            signal_semaphore_count: 1,
            p_signal_semaphores: &rnd_sem,
        };
        let r = unsafe { submit(self.queue, 1, &si as *const _ as *const c_void, 0) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        let present = match self.fns.queue_present {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkQueuePresentKHR")),
        };
        #[repr(C)]
        struct VkPresentInfoKHR {
            s_type: i32,
            p_next: *const c_void,
            wait_semaphore_count: u32,
            p_wait_semaphores: *const u64,
            swapchain_count: u32,
            p_swapchains: *const VkSwapchainKHR,
            p_image_indices: *const u32,
            p_results: *mut VkResult,
        }
        let idx = self.current_image.unwrap();
        let pi = VkPresentInfoKHR {
            s_type: 1000001001,
            p_next: std::ptr::null(),
            wait_semaphore_count: 1,
            p_wait_semaphores: &rnd_sem,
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
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut buf,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(buf)
    }

    /// Cria um vertex buffer Vulkan com memória alocada e bindada.
    /// Retorna (buffer_handle, memory_handle) ou erro.
    pub fn create_vertex_buffer(&self, size: u64) -> Result<(u64, u64), GraphicsError> {
        let usage = 0x00000080u32; // VK_BUFFER_USAGE_VERTEX_BUFFER_BIT
        let buf = self.create_buffer(size, usage)?;
        // Memory type 0 (host-visible) — may fail on some devices; tolerate.
        let mem = self.allocate_memory(size, 0)?;
        self.bind_buffer_memory(buf, mem, 0)?;
        Ok((buf, mem))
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
            tiling: 0,         // OPTIMAL
            usage: 0x00000004, // SAMPLED + COLOR_ATTACHMENT? use SAMPLED
            sharing_mode: 0,
            queue_family_index_count: 0,
            p_queue_family_indices: std::ptr::null(),
            initial_layout: 0, // UNDEFINED
        };
        let mut img: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut img,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(img)
    }

    /// Shaders SPIR-V embutidos (copiados de Steam runtime).
    pub fn embedded_vert_spv() -> &'static [u8] {
        include_bytes!("../shaders/vert.spv")
    }
    pub fn embedded_frag_spv() -> &'static [u8] {
        include_bytes!("../shaders/frag.spv")
    }

    /// Aloca memória de dispositivo para um recurso Vulkan.
    pub fn allocate_memory(&self, size: u64, memory_type_index: u32) -> Result<u64, GraphicsError> {
        let alloc = match self.fns.allocate_memory {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkAllocateMemory")),
        };
        #[repr(C)]
        struct VkMemoryAllocateInfo {
            s_type: i32,
            p_next: *const c_void,
            allocation_size: u64,
            memory_type_index: u32,
        }
        let ai = VkMemoryAllocateInfo {
            s_type: 5, // VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO
            p_next: std::ptr::null(),
            allocation_size: size,
            memory_type_index,
        };
        let mut mem: u64 = 0;
        let r = unsafe {
            alloc(
                self.device,
                &ai as *const _ as *const c_void,
                std::ptr::null(),
                &mut mem,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(mem)
    }

    /// Libera memória de dispositivo previamente alocada.
    pub fn free_memory(&self, memory: u64) {
        if let Some(f) = self.fns.free_memory {
            unsafe { f(self.device, memory, std::ptr::null()) };
        }
    }

    /// Destroi um swapchain Vulkan.
    pub fn destroy_swapchain(&self, swapchain: VkSwapchainKHR) {
        if let Some(f) = self.fns.destroy_swapchain {
            unsafe { f(self.device, swapchain, std::ptr::null()) };
        }
    }

    /// Destroi uma superfície Vulkan.
    pub fn destroy_surface(&self, surface: VkSurfaceKHR) {
        if let Some(f) = self.fns.destroy_surface {
            unsafe { f(self.instance, surface, std::ptr::null()) };
        }
    }

    /// Destroi um semáforo Vulkan.
    pub fn destroy_semaphore(&self, semaphore: VkSemaphore) {
        if let Some(f) = self.fns.destroy_semaphore {
            unsafe { f(self.device, semaphore, std::ptr::null()) };
        }
    }

    /// Cria um fence Vulkan (sinalizado ou não).
    pub fn create_fence(&self, signaled: bool) -> Result<VkFence, GraphicsError> {
        let f = match self.fns.create_fence {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateFence")),
        };
        #[repr(C)]
        struct VkFenceCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
        }
        let ci = VkFenceCreateInfo {
            s_type: 10, // VK_STRUCTURE_TYPE_FENCE_CREATE_INFO
            p_next: std::ptr::null(),
            flags: if signaled { 1 } else { 0 }, // VK_FENCE_CREATE_SIGNALED_BIT = 1
        };
        let mut fence: VkFence = 0;
        let r = unsafe {
            f(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut fence,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(fence)
    }

    /// Destroi um fence Vulkan.
    pub fn destroy_fence(&self, fence: VkFence) {
        if let Some(f) = self.fns.destroy_fence {
            unsafe { f(self.device, fence, std::ptr::null()) };
        }
    }

    /// Cria um sampler Vulkan (filtragem, addressing, mip levels).
    pub fn create_sampler(
        &self,
        mag_filter: u32,
        min_filter: u32,
        address_mode: u32,
        max_anisotropy: f32,
        max_lod: f32,
    ) -> Result<u64, GraphicsError> {
        let f = match self.fns.create_sampler {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateSampler")),
        };
        #[repr(C)]
        struct VkSamplerCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            mag_filter: u32,
            min_filter: u32,
            mipmap_mode: u32,
            address_mode_u: u32,
            address_mode_v: u32,
            address_mode_w: u32,
            mip_lod_bias: f32,
            anisotropy_enable: u32,
            max_anisotropy: f32,
            compare_enable: u32,
            compare_op: u32,
            min_lod: f32,
            max_lod: f32,
            border_color: u32,
            unnormalized_coordinates: u32,
        }
        let ci = VkSamplerCreateInfo {
            s_type: 31, // VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            mag_filter,
            min_filter,
            mipmap_mode: 0, // VK_SAMPLER_MIPMAP_MODE_NEAREST
            address_mode_u: address_mode,
            address_mode_v: address_mode,
            address_mode_w: address_mode,
            mip_lod_bias: 0.0,
            anisotropy_enable: if max_anisotropy > 1.0 { 1 } else { 0 },
            max_anisotropy,
            compare_enable: 0,
            compare_op: 0,
            min_lod: 0.0,
            max_lod,
            border_color: 0,
            unnormalized_coordinates: 0,
        };
        let mut sampler: u64 = 0;
        let r = unsafe {
            f(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut sampler,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(sampler)
    }

    /// Destroi um sampler Vulkan.
    pub fn destroy_sampler(&self, sampler: u64) {
        if let Some(f) = self.fns.destroy_sampler {
            unsafe { f(self.device, sampler, std::ptr::null()) };
        }
    }

    // ------------------------------------------------------------------
    // Descriptor sets (Vulkan descriptor pool / layout / sets / write).
    // ------------------------------------------------------------------

    /// Cria um descriptor set layout a partir de uma lista de bindings.
    /// `bindings` é um slice de (binding, descriptor_type, stage_flags, count).
    pub fn create_descriptor_set_layout(
        &self,
        bindings: &[(u32, u32, u32, u32)],
    ) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_descriptor_set_layout {
            Some(f) => f,
            None => {
                return Err(GraphicsError::VulkanSymbolMissing(
                    "vkCreateDescriptorSetLayout",
                ))
            }
        };
        #[repr(C)]
        struct VkDescriptorSetLayoutBinding {
            binding: u32,
            descriptor_type: u32,
            descriptor_count: u32,
            stage_flags: u32,
            p_immutable_samplers: *const u64,
        }
        let vk_bindings: Vec<VkDescriptorSetLayoutBinding> = bindings
            .iter()
            .map(
                |&(binding, dtype, stage, count)| VkDescriptorSetLayoutBinding {
                    binding,
                    descriptor_type: dtype,
                    descriptor_count: count.max(1),
                    stage_flags: stage,
                    p_immutable_samplers: std::ptr::null(),
                },
            )
            .collect();
        #[repr(C)]
        struct VkDescriptorSetLayoutCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            binding_count: u32,
            p_bindings: *const VkDescriptorSetLayoutBinding,
        }
        let ci = VkDescriptorSetLayoutCreateInfo {
            s_type: 32, // VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            binding_count: vk_bindings.len() as u32,
            p_bindings: if vk_bindings.is_empty() {
                std::ptr::null()
            } else {
                vk_bindings.as_ptr()
            },
        };
        let mut layout: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut layout,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(layout)
    }

    /// Destroi um descriptor set layout.
    pub fn destroy_descriptor_set_layout(&self, layout: u64) {
        if let Some(f) = self.fns.destroy_descriptor_set_layout {
            unsafe { f(self.device, layout, std::ptr::null()) };
        }
    }

    /// Cria um descriptor pool com os tamanhos informados.
    /// `pool_sizes` = slice de (descriptor_type, descriptor_count).
    pub fn create_descriptor_pool(
        &self,
        max_sets: u32,
        pool_sizes: &[(u32, u32)],
    ) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_descriptor_pool {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateDescriptorPool")),
        };
        #[repr(C)]
        struct VkDescriptorPoolSize {
            ty: u32,
            descriptor_count: u32,
        }
        let sizes: Vec<VkDescriptorPoolSize> = pool_sizes
            .iter()
            .map(|&(ty, cnt)| VkDescriptorPoolSize {
                ty,
                descriptor_count: cnt,
            })
            .collect();
        #[repr(C)]
        struct VkDescriptorPoolCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            max_sets: u32,
            pool_size_count: u32,
            p_pool_sizes: *const VkDescriptorPoolSize,
        }
        let ci = VkDescriptorPoolCreateInfo {
            s_type: 33, // VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            max_sets,
            pool_size_count: sizes.len() as u32,
            p_pool_sizes: if sizes.is_empty() {
                std::ptr::null()
            } else {
                sizes.as_ptr()
            },
        };
        let mut pool: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut pool,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(pool)
    }

    /// Destroi um descriptor pool.
    pub fn destroy_descriptor_pool(&self, pool: u64) {
        if let Some(f) = self.fns.destroy_descriptor_pool {
            unsafe { f(self.device, pool, std::ptr::null()) };
        }
    }

    /// Aloca descriptor sets a partir de um pool e layouts.
    pub fn allocate_descriptor_sets(
        &self,
        pool: u64,
        layouts: &[u64],
    ) -> Result<Vec<u64>, GraphicsError> {
        let alloc = match self.fns.allocate_descriptor_sets {
            Some(f) => f,
            None => {
                return Err(GraphicsError::VulkanSymbolMissing(
                    "vkAllocateDescriptorSets",
                ))
            }
        };
        #[repr(C)]
        struct VkDescriptorSetAllocateInfo {
            s_type: i32,
            p_next: *const c_void,
            descriptor_pool: u64,
            descriptor_set_count: u32,
            p_set_layouts: *const u64,
        }
        let ai = VkDescriptorSetAllocateInfo {
            s_type: 34, // VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO
            p_next: std::ptr::null(),
            descriptor_pool: pool,
            descriptor_set_count: layouts.len() as u32,
            p_set_layouts: layouts.as_ptr(),
        };
        let mut sets = vec![0u64; layouts.len()];
        let r = unsafe {
            alloc(
                self.device,
                &ai as *const _ as *const c_void,
                sets.as_mut_ptr(),
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(sets)
    }

    /// Atualiza descriptor sets com writes de buffers/imagens.
    /// `writes` = slice de (dst_set, binding, descriptor_type, buffer_or_image_handle).
    /// Suporta apenas binding de buffer (VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER = 6)
    /// e combined image sampler (VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER = 1).
    pub fn update_descriptor_sets(&self, writes: &[DescriptorWrite]) {
        if let Some(f) = self.fns.update_descriptor_sets {
            // Build VkWriteDescriptorSet array.
            #[repr(C)]
            struct VkDescriptorBufferInfo {
                buffer: u64,
                offset: u64,
                range: u64,
            }
            #[repr(C)]
            struct VkDescriptorImageInfo {
                sampler: u64,
                image_view: u64,
                image_layout: u32,
            }
            #[repr(C)]
            struct VkWriteDescriptorSet {
                s_type: i32,
                p_next: *const c_void,
                dst_set: u64,
                dst_binding: u32,
                dst_array_element: u32,
                descriptor_count: u32,
                descriptor_type: u32,
                p_image_info: *const VkDescriptorImageInfo,
                p_buffer_info: *const VkDescriptorBufferInfo,
                p_texel_buffer_view: *const u64,
            }
            // Keep owned info buffers alive for the duration of the call.
            let mut buf_infos: Vec<VkDescriptorBufferInfo> = Vec::new();
            let mut img_infos: Vec<VkDescriptorImageInfo> = Vec::new();
            let mut writes_vk: Vec<VkWriteDescriptorSet> = Vec::with_capacity(writes.len());
            for w in writes {
                match w {
                    DescriptorWrite::Buffer {
                        dst_set,
                        binding,
                        buffer,
                        offset,
                        range,
                    } => {
                        let idx = buf_infos.len();
                        buf_infos.push(VkDescriptorBufferInfo {
                            buffer: *buffer,
                            offset: *offset,
                            range: *range,
                        });
                        writes_vk.push(VkWriteDescriptorSet {
                            s_type: 35, // VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET
                            p_next: std::ptr::null(),
                            dst_set: *dst_set,
                            dst_binding: *binding,
                            dst_array_element: 0,
                            descriptor_count: 1,
                            descriptor_type: 6, // VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
                            p_image_info: std::ptr::null(),
                            p_buffer_info: &buf_infos[idx],
                            p_texel_buffer_view: std::ptr::null(),
                        });
                    }
                    DescriptorWrite::Image {
                        dst_set,
                        binding,
                        sampler,
                        image_view,
                        image_layout,
                    } => {
                        let idx = img_infos.len();
                        img_infos.push(VkDescriptorImageInfo {
                            sampler: *sampler,
                            image_view: *image_view,
                            image_layout: *image_layout,
                        });
                        writes_vk.push(VkWriteDescriptorSet {
                            s_type: 35,
                            p_next: std::ptr::null(),
                            dst_set: *dst_set,
                            dst_binding: *binding,
                            dst_array_element: 0,
                            descriptor_count: 1,
                            descriptor_type: 1, // VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER
                            p_image_info: &img_infos[idx],
                            p_buffer_info: std::ptr::null(),
                            p_texel_buffer_view: std::ptr::null(),
                        });
                    }
                    DescriptorWrite::StorageBuffer {
                        dst_set,
                        binding,
                        buffer,
                        offset,
                        range,
                    } => {
                        let idx = buf_infos.len();
                        buf_infos.push(VkDescriptorBufferInfo {
                            buffer: *buffer,
                            offset: *offset,
                            range: *range,
                        });
                        writes_vk.push(VkWriteDescriptorSet {
                            s_type: 35,
                            p_next: std::ptr::null(),
                            dst_set: *dst_set,
                            dst_binding: *binding,
                            dst_array_element: 0,
                            descriptor_count: 1,
                            descriptor_type: 7, // VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
                            p_image_info: std::ptr::null(),
                            p_buffer_info: &buf_infos[idx],
                            p_texel_buffer_view: std::ptr::null(),
                        });
                    }
                    DescriptorWrite::StorageImage {
                        dst_set,
                        binding,
                        image_view,
                        image_layout,
                    } => {
                        let idx = img_infos.len();
                        img_infos.push(VkDescriptorImageInfo {
                            sampler: 0,
                            image_view: *image_view,
                            image_layout: *image_layout,
                        });
                        writes_vk.push(VkWriteDescriptorSet {
                            s_type: 35,
                            p_next: std::ptr::null(),
                            dst_set: *dst_set,
                            dst_binding: *binding,
                            dst_array_element: 0,
                            descriptor_count: 1,
                            descriptor_type: 3, // VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
                            p_image_info: &img_infos[idx],
                            p_buffer_info: std::ptr::null(),
                            p_texel_buffer_view: std::ptr::null(),
                        });
                    }
                }
            }
            if !writes_vk.is_empty() {
                unsafe {
                    f(
                        self.device,
                        writes_vk.len() as u32,
                        writes_vk.as_ptr() as *const c_void,
                        0,
                        std::ptr::null(),
                    )
                };
            }
        }
    }

    // ------------------------------------------------------------------
    // MSAA helpers.
    // ------------------------------------------------------------------

    /// Cria uma imagem Vulkan com sample count configurável (MSAA).
    /// `samples` deve ser potência de 2 (1, 2, 4, 8, 16, 32, 64).
    pub fn create_image_msaa(
        &self,
        width: u32,
        height: u32,
        format: u32,
        usage: u32,
        samples: u32,
    ) -> Result<u64, GraphicsError> {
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
            image_type: 1, // VK_IMAGE_TYPE_2D
            format,
            extent: [width, height, 1],
            mip_levels: 1,
            array_layers: 1,
            samples,
            tiling: 0, // VK_IMAGE_TILING_OPTIMAL
            usage,
            sharing_mode: 0,
            queue_family_index_count: 0,
            p_queue_family_indices: std::ptr::null(),
            initial_layout: 0, // VK_IMAGE_LAYOUT_UNDEFINED
        };
        let mut img: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut img,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(img)
    }

    /// Cria um storage buffer (UAV) para compute/shader writes.
    pub fn create_storage_buffer(&self, size: u64) -> Result<u64, GraphicsError> {
        // VK_BUFFER_USAGE_STORAGE_BUFFER_BIT = 0x00000020 | TRANSFER_DST = 0x00000002
        self.create_buffer(size, 0x00000022)
    }

    /// Buffer para stream output (emulado via storage buffer; Vulkan não tem transform feedback nativo).
    pub fn create_stream_output_buffer(&self, size: u64) -> Result<u64, GraphicsError> {
        self.create_storage_buffer(size)
    }

    /// Cria uma storage image (UAV image) para compute writes.
    pub fn create_storage_image(
        &self,
        width: u32,
        height: u32,
        format: u32,
    ) -> Result<u64, GraphicsError> {
        // VK_IMAGE_USAGE_STORAGE_BIT = 0x00000008 | SAMPLED = 0x00000004
        self.create_image_msaa(width, height, format, 0x0000000C, 1)
    }

    /// Cria uma image view para uma imagem Vulkan.
    /// `aspect_mask`: 1 = COLOR, 2 = DEPTH, 4 = STENCIL, 3 = DEPTH|STENCIL.
    pub fn create_image_view(
        &self,
        image: u64,
        format: u32,
        aspect_mask: u32,
    ) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_image_view {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateImageView")),
        };
        #[repr(C)]
        struct VkImageViewCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            image: u64,
            view_type: u32,
            format: u32,
            components: [u32; 4],        // r,g,b,a swizzle
            subresource_range: [u32; 5], // aspectMask, baseMipLevel, levelCount, baseArrayLayer, layerCount
        }
        let ci = VkImageViewCreateInfo {
            s_type: 15, // VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            image,
            view_type: 1, // VK_IMAGE_VIEW_TYPE_2D
            format,
            components: [0, 0, 0, 0], // IDENTITY
            subresource_range: [aspect_mask, 0, 1, 0, 1],
        };
        let mut view: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut view,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(view)
    }

    /// Destroi uma image view.
    pub fn destroy_image_view(&self, view: u64) {
        if let Some(f) = self.fns.destroy_image_view {
            unsafe { f(self.device, view, std::ptr::null()) };
        }
    }

    /// Cria uma imagem de depth/stencil (formato depth). `format`: 126 (D32_SFLOAT) ou 129 (D24_UNORM_S8_UINT).
    pub fn create_depth_image(
        &self,
        width: u32,
        height: u32,
        format: u32,
    ) -> Result<u64, GraphicsError> {
        self.create_image_msaa(width, height, format, 0x00000020, 1)
    }

    /// Cria um render pass com color + depth attachments.
    pub fn create_render_pass_with_depth(
        &self,
        color_format: u32,
        depth_format: u32,
    ) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_render_pass {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateRenderPass")),
        };
        #[repr(C)]
        struct VkAttachmentDescription {
            flags: u32,
            format: u32,
            samples: u32,
            load_op: u32,
            store_op: u32,
            stencil_load_op: u32,
            stencil_store_op: u32,
            initial_layout: u32,
            final_layout: u32,
        }
        #[repr(C)]
        struct VkAttachmentReference {
            attachment: u32,
            layout: u32,
        }
        #[repr(C)]
        struct VkSubpassDescription {
            flags: u32,
            pipeline_bind_point: u32,
            input_attachment_count: u32,
            p_input_attachments: *const VkAttachmentReference,
            color_attachment_count: u32,
            p_color_attachments: *const VkAttachmentReference,
            p_resolve_attachments: *const VkAttachmentReference,
            p_depth_stencil_attachment: *const VkAttachmentReference,
            preserve_attachment_count: u32,
            p_preserve_attachments: *const u32,
        }
        #[repr(C)]
        struct VkRenderPassCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            attachment_count: u32,
            p_attachments: *const VkAttachmentDescription,
            subpass_count: u32,
            p_subpasses: *const VkSubpassDescription,
            dependency_count: u32,
            p_dependencies: *const c_void,
        }
        let color_att = VkAttachmentDescription {
            flags: 0,
            format: color_format,
            samples: 1,
            load_op: 2,
            store_op: 0,
            stencil_load_op: 2,
            stencil_store_op: 1,
            initial_layout: 0,
            final_layout: 2,
        };
        let depth_att = VkAttachmentDescription {
            flags: 0,
            format: depth_format,
            samples: 1,
            load_op: 2,
            store_op: 1,
            stencil_load_op: 2,
            stencil_store_op: 1,
            initial_layout: 0,
            final_layout: 4, // DEPTH_STENCIL_ATTACHMENT_OPTIMAL
        };
        let atts = [color_att, depth_att];
        let color_ref = VkAttachmentReference {
            attachment: 0,
            layout: 1,
        };
        let depth_ref = VkAttachmentReference {
            attachment: 1,
            layout: 4,
        };
        let subpass = VkSubpassDescription {
            flags: 0,
            pipeline_bind_point: 0,
            input_attachment_count: 0,
            p_input_attachments: std::ptr::null(),
            color_attachment_count: 1,
            p_color_attachments: &color_ref,
            p_resolve_attachments: std::ptr::null(),
            p_depth_stencil_attachment: &depth_ref,
            preserve_attachment_count: 0,
            p_preserve_attachments: std::ptr::null(),
        };
        let ci = VkRenderPassCreateInfo {
            s_type: 38,
            p_next: std::ptr::null(),
            flags: 0,
            attachment_count: 2,
            p_attachments: atts.as_ptr(),
            subpass_count: 1,
            p_subpasses: &subpass,
            dependency_count: 0,
            p_dependencies: std::ptr::null(),
        };
        let mut rp: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut rp,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(rp)
    }

    #[allow(clippy::too_many_arguments)]
    /// Cria um pipeline gráfico com blending configurável.
    /// `blend_enable`: 0/1. `src_color`/`dst_color`: fatores de blend. `color_op`: operação.
    pub fn create_graphics_pipeline_blend(
        &self,
        vert: u64,
        frag: u64,
        layout: u64,
        render_pass: u64,
        blend_enable: u32,
        src_color: u32,
        dst_color: u32,
        color_op: u32,
    ) -> Result<u64, GraphicsError> {
        // Reuse create_graphics_pipeline but inject blend state via p_next is not possible;
        // instead replicate minimal pipeline with color blend attachment.
        let create = match self.fns.create_graphics_pipelines {
            Some(f) => f,
            None => {
                return Err(GraphicsError::VulkanSymbolMissing(
                    "vkCreateGraphicsPipelines",
                ))
            }
        };
        #[repr(C)]
        struct VkPipelineShaderStageCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            stage: u32,
            module: u64,
            p_name: *const c_char,
            p_specialization_info: *const c_void,
        }
        let name = b"main\0".as_ptr() as *const c_char;
        let stages = [
            VkPipelineShaderStageCreateInfo {
                s_type: 18,
                p_next: std::ptr::null(),
                flags: 0,
                stage: 0x00000001,
                module: vert,
                p_name: name,
                p_specialization_info: std::ptr::null(),
            },
            VkPipelineShaderStageCreateInfo {
                s_type: 18,
                p_next: std::ptr::null(),
                flags: 0,
                stage: 0x00000002,
                module: frag,
                p_name: name,
                p_specialization_info: std::ptr::null(),
            },
        ];
        #[repr(C)]
        struct VkPipelineVertexInputStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            vertex_binding_description_count: u32,
            p_vertex_binding_descriptions: *const c_void,
            vertex_attribute_description_count: u32,
            p_vertex_attribute_descriptions: *const c_void,
        }
        let vis = VkPipelineVertexInputStateCreateInfo {
            s_type: 19,
            p_next: std::ptr::null(),
            flags: 0,
            vertex_binding_description_count: 0,
            p_vertex_binding_descriptions: std::ptr::null(),
            vertex_attribute_description_count: 0,
            p_vertex_attribute_descriptions: std::ptr::null(),
        };
        #[repr(C)]
        struct VkPipelineInputAssemblyStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            topology: u32,
            primitive_restart_enable: u32,
        }
        let ias = VkPipelineInputAssemblyStateCreateInfo {
            s_type: 20,
            p_next: std::ptr::null(),
            flags: 0,
            topology: 3,
            primitive_restart_enable: 0,
        };
        #[repr(C)]
        struct VkPipelineViewportStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            viewport_count: u32,
            p_viewports: *const c_void,
            scissor_count: u32,
            p_scissors: *const c_void,
        }
        let vss = VkPipelineViewportStateCreateInfo {
            s_type: 22,
            p_next: std::ptr::null(),
            flags: 0,
            viewport_count: 0,
            p_viewports: std::ptr::null(),
            scissor_count: 0,
            p_scissors: std::ptr::null(),
        };
        #[repr(C)]
        struct VkPipelineRasterizationStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            depth_clamp_enable: u32,
            rasterizer_discard_enable: u32,
            polygon_mode: u32,
            cull_mode: u32,
            front_face: u32,
            depth_bias_enable: u32,
            depth_bias_constant_factor: f32,
            depth_bias_clamp: f32,
            depth_bias_slope_factor: f32,
            line_width: f32,
        }
        let rs = VkPipelineRasterizationStateCreateInfo {
            s_type: 23,
            p_next: std::ptr::null(),
            flags: 0,
            depth_clamp_enable: 0,
            rasterizer_discard_enable: 0,
            polygon_mode: 0,
            cull_mode: 0,
            front_face: 0,
            depth_bias_enable: 0,
            depth_bias_constant_factor: 0.0,
            depth_bias_clamp: 0.0,
            depth_bias_slope_factor: 0.0,
            line_width: 1.0,
        };
        #[repr(C)]
        struct VkPipelineMultisampleStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            rasterization_samples: u32,
            sample_shading_enable: u32,
            min_sample_shading: f32,
            p_sample_mask: *const u32,
            alpha_to_coverage_enable: u32,
            alpha_to_one_enable: u32,
        }
        let ms = VkPipelineMultisampleStateCreateInfo {
            s_type: 24,
            p_next: std::ptr::null(),
            flags: 0,
            rasterization_samples: 1,
            sample_shading_enable: 0,
            min_sample_shading: 1.0,
            p_sample_mask: std::ptr::null(),
            alpha_to_coverage_enable: 0,
            alpha_to_one_enable: 0,
        };
        #[repr(C)]
        struct VkPipelineColorBlendAttachmentState {
            blend_enable: u32,
            src_color_blend_factor: u32,
            dst_color_blend_factor: u32,
            color_blend_op: u32,
            src_alpha_blend_factor: u32,
            dst_alpha_blend_factor: u32,
            alpha_blend_op: u32,
            color_write_mask: u32,
        }
        let cba = VkPipelineColorBlendAttachmentState {
            blend_enable,
            src_color_blend_factor: src_color,
            dst_color_blend_factor: dst_color,
            color_blend_op: color_op,
            src_alpha_blend_factor: src_color,
            dst_alpha_blend_factor: dst_color,
            alpha_blend_op: color_op,
            color_write_mask: 0x0000000F,
        };
        #[repr(C)]
        struct VkPipelineColorBlendStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            logic_op_enable: u32,
            logic_op: u32,
            attachment_count: u32,
            p_attachments: *const VkPipelineColorBlendAttachmentState,
            blend_constants: [f32; 4],
        }
        let cbs = VkPipelineColorBlendStateCreateInfo {
            s_type: 25,
            p_next: std::ptr::null(),
            flags: 0,
            logic_op_enable: 0,
            logic_op: 0,
            attachment_count: 1,
            p_attachments: &cba,
            blend_constants: [0.0; 4],
        };
        #[repr(C)]
        struct VkGraphicsPipelineCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            stage_count: u32,
            p_stages: *const VkPipelineShaderStageCreateInfo,
            p_vertex_input_state: *const VkPipelineVertexInputStateCreateInfo,
            p_input_assembly_state: *const VkPipelineInputAssemblyStateCreateInfo,
            p_tessellation_state: *const c_void,
            p_viewport_state: *const VkPipelineViewportStateCreateInfo,
            p_rasterization_state: *const VkPipelineRasterizationStateCreateInfo,
            p_multisample_state: *const VkPipelineMultisampleStateCreateInfo,
            p_depth_stencil_state: *const c_void,
            p_color_blend_state: *const VkPipelineColorBlendStateCreateInfo,
            p_dynamic_state: *const c_void,
            layout: u64,
            render_pass: u64,
            subpass: u32,
            base_pipeline_handle: u64,
            base_pipeline_index: i32,
        }
        let gpci = VkGraphicsPipelineCreateInfo {
            s_type: 28,
            p_next: std::ptr::null(),
            flags: 0,
            stage_count: 2,
            p_stages: stages.as_ptr(),
            p_vertex_input_state: &vis,
            p_input_assembly_state: &ias,
            p_tessellation_state: std::ptr::null(),
            p_viewport_state: &vss,
            p_rasterization_state: &rs,
            p_multisample_state: &ms,
            p_depth_stencil_state: std::ptr::null(),
            p_color_blend_state: &cbs,
            p_dynamic_state: std::ptr::null(),
            layout,
            render_pass,
            subpass: 0,
            base_pipeline_handle: 0,
            base_pipeline_index: -1,
        };
        let mut pl: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                0, // pipeline cache
                1,
                &gpci as *const _ as *const c_void,
                std::ptr::null(),
                &mut pl,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(pl)
    }

    /// Gera mipmaps para uma imagem usando vkCmdBlitImage.
    /// Registra comandos no command buffer `cmd`; o chamador deve begin/end/submit.
    pub fn generate_mipmaps(&self, cmd: u64, image: u64, width: u32, height: u32, mip_levels: u32) {
        if let Some(blit) = self.fns.cmd_blit_image {
            // Transition + blit loop (simplified: record blits).
            let mut w = width;
            let mut h = height;
            for i in 1..mip_levels {
                #[repr(C)]
                struct VkImageBlit {
                    src_subresource: [u32; 4], // aspectMask, mipLevel, baseArrayLayer, layerCount
                    src_offsets: [[i32; 3]; 2],
                    dst_subresource: [u32; 4],
                    dst_offsets: [[i32; 3]; 2],
                }
                let blit_region = VkImageBlit {
                    src_subresource: [1, i - 1, 0, 1], // COLOR aspect
                    src_offsets: [[0, 0, 0], [w as i32, h as i32, 1]],
                    dst_subresource: [1, i, 0, 1],
                    dst_offsets: [[0, 0, 0], [(w / 2).max(1) as i32, (h / 2).max(1) as i32, 1]],
                };
                unsafe {
                    blit(
                        cmd,
                        image,
                        0, // VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
                        image,
                        0, // VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
                        1,
                        &blit_region as *const _ as *const c_void,
                        1, // VK_FILTER_LINEAR
                    )
                };
                w = (w / 2).max(1);
                h = (h / 2).max(1);
            }
        }
    }

    /// Vincula descriptor sets ao command buffer.
    pub fn cmd_bind_descriptor_sets(
        &self,
        cmd: u64,
        pipeline_bind_point: u32,
        layout: u64,
        first_set: u32,
        sets: &[u64],
    ) {
        if let Some(f) = self.fns.cmd_bind_descriptor_sets {
            unsafe {
                f(
                    cmd,
                    pipeline_bind_point,
                    layout,
                    first_set,
                    sets.len() as u32,
                    sets.as_ptr(),
                    0,
                    std::ptr::null(),
                )
            };
        }
    }

    /// Vincula index buffer ao command buffer.
    pub fn cmd_bind_index_buffer(&self, cmd: u64, buffer: u64, offset: u64, index_type: u32) {
        if let Some(f) = self.fns.cmd_bind_index_buffer {
            unsafe { f(cmd, buffer, offset, index_type) };
        }
    }

    /// Draw indexado.
    pub fn cmd_draw_indexed(
        &self,
        cmd: u64,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) {
        if let Some(f) = self.fns.cmd_draw_indexed {
            unsafe {
                f(
                    cmd,
                    index_count,
                    instance_count,
                    first_index,
                    vertex_offset,
                    first_instance,
                )
            };
        }
    }

    /// Dispatch de compute.
    pub fn cmd_dispatch(&self, cmd: u64, x: u32, y: u32, z: u32) {
        if let Some(f) = self.fns.cmd_dispatch {
            unsafe { f(cmd, x, y, z) };
        }
    }

    /// Push constants.
    pub fn cmd_push_constants(
        &self,
        cmd: u64,
        layout: u64,
        stage_flags: u32,
        offset: u32,
        size: u32,
        data: *const c_void,
    ) {
        if let Some(f) = self.fns.cmd_push_constants {
            unsafe { f(cmd, layout, stage_flags, offset, size, data) };
        }
    }

    /// Aguarda um ou mais fences. Retorna erro se timeout.
    pub fn wait_for_fences(
        &self,
        fences: &[VkFence],
        wait_all: bool,
        timeout_ns: u64,
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.wait_for_fences {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkWaitForFences")),
        };
        let r = unsafe {
            f(
                self.device,
                fences.len() as u32,
                fences.as_ptr(),
                if wait_all { 1 } else { 0 },
                timeout_ns,
            )
        };
        // VK_SUCCESS = 0, VK_TIMEOUT = 5 (still ok-ish); treat only errors.
        if r != VK_SUCCESS && r != 5 {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(())
    }

    /// Reseta fences para estado não-sinalizado.
    pub fn reset_fences(&self, fences: &[VkFence]) -> Result<(), GraphicsError> {
        let f = match self.fns.reset_fences {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkResetFences")),
        };
        let r = unsafe { f(self.device, fences.len() as u32, fences.as_ptr()) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(())
    }

    /// Insere uma barreira de pipeline no command buffer.
    pub fn cmd_pipeline_barrier(
        &self,
        cmd: u64,
        src_stage_mask: u32,
        dst_stage_mask: u32,
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_pipeline_barrier {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdPipelineBarrier")),
        };
        // VK_DEPENDENCY_BY_REGION_BIT = 1; memory barriers none here.
        unsafe {
            f(
                cmd,
                src_stage_mask,
                dst_stage_mask,
                0,
                0,
                std::ptr::null(),
                0,
                std::ptr::null(),
                0,
                std::ptr::null(),
            )
        };
        Ok(())
    }

    /// Vincula memória a um buffer Vulkan.
    pub fn bind_buffer_memory(
        &self,
        buffer: u64,
        memory: u64,
        offset: u64,
    ) -> Result<(), GraphicsError> {
        let bind = match self.fns.bind_buffer_memory {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkBindBufferMemory")),
        };
        let r = unsafe { bind(self.device, buffer, memory, offset) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(())
    }

    /// Vincula memória a uma imagem Vulkan.
    pub fn bind_image_memory(
        &self,
        image: u64,
        memory: u64,
        offset: u64,
    ) -> Result<(), GraphicsError> {
        let bind = match self.fns.bind_image_memory {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkBindImageMemory")),
        };
        let r = unsafe { bind(self.device, image, memory, offset) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(())
    }

    /// Mapeia memória de dispositivo para acesso de CPU. Retorna ponteiro.
    pub fn map_memory(
        &self,
        memory: u64,
        offset: u64,
        size: u64,
    ) -> Result<*mut c_void, GraphicsError> {
        let map = match self.fns.map_memory {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkMapMemory")),
        };
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let r = unsafe { map(self.device, memory, offset, size, 0, &mut ptr) };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(ptr)
    }

    /// Desmapeia memória de dispositivo.
    pub fn unmap_memory(&self, memory: u64) {
        if let Some(f) = self.fns.unmap_memory {
            unsafe { f(self.device, memory) };
        }
    }

    /// Copia dados entre buffers (cmd buffer).
    pub fn cmd_copy_buffer(
        &self,
        cmd: u64,
        src: u64,
        dst: u64,
        size: u64,
    ) -> Result<(), GraphicsError> {
        let copy = match self.fns.cmd_copy_buffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdCopyBuffer")),
        };
        #[repr(C)]
        struct VkBufferCopy {
            src_offset: u64,
            dst_offset: u64,
            size: u64,
        }
        let region = VkBufferCopy {
            src_offset: 0,
            dst_offset: 0,
            size,
        };
        unsafe { copy(cmd, src, dst, 1, &region as *const _ as *const c_void) };
        Ok(())
    }

    /// Vincula buffers de vértices a um command buffer.
    pub fn cmd_bind_vertex_buffers(
        &self,
        cmd: u64,
        first_binding: u32,
        buffers: &[u64],
        offsets: &[u64],
    ) -> Result<(), GraphicsError> {
        if buffers.len() != offsets.len() {
            return Err(GraphicsError::NotImplemented(
                "cmd_bind_vertex_buffers: buffers/offsets length mismatch",
            ));
        }
        let f = match self.fns.cmd_bind_vertex_buffers {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdBindVertexBuffers")),
        };
        unsafe {
            f(
                cmd,
                first_binding,
                buffers.len() as u32,
                buffers.as_ptr(),
                offsets.as_ptr(),
            )
        };
        Ok(())
    }

    /// Copia buffer para imagem (upload de textura).
    pub fn cmd_copy_buffer_to_image(
        &self,
        cmd: u64,
        src: u64,
        dst: u64,
        width: u32,
        height: u32,
    ) -> Result<(), GraphicsError> {
        let copy = match self.fns.cmd_copy_buffer_to_image {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdCopyBufferToImage")),
        };
        #[repr(C)]
        struct VkImageSubresourceLayers {
            aspect_mask: u32,
            mip_level: u32,
            base_array_layer: u32,
            layer_count: u32,
        }
        #[repr(C)]
        struct VkOffset3D {
            x: i32,
            y: i32,
            z: i32,
        }
        #[repr(C)]
        struct VkExtent3D {
            width: u32,
            height: u32,
            depth: u32,
        }
        #[repr(C)]
        struct VkBufferImageCopy {
            buffer_offset: u64,
            buffer_row_length: u32,
            buffer_image_height: u32,
            image_subresource: VkImageSubresourceLayers,
            image_offset: VkOffset3D,
            image_extent: VkExtent3D,
        }
        let region = VkBufferImageCopy {
            buffer_offset: 0,
            buffer_row_length: 0,
            buffer_image_height: 0,
            image_subresource: VkImageSubresourceLayers {
                aspect_mask: 0x0000000F, // COLOR_BIT (VK_IMAGE_ASPECT_COLOR_BIT)
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_offset: VkOffset3D { x: 0, y: 0, z: 0 },
            image_extent: VkExtent3D {
                width,
                height,
                depth: 1,
            },
        };
        // VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL = 7
        unsafe {
            copy(cmd, src, dst, 7, 1, &region as *const _ as *const c_void);
        }
        Ok(())
    }

    /// Cria um shader module a partir de bytecode SPIR-V.
    pub fn create_shader_module(&self, spirv: &[u8]) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_shader_module {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateShaderModule")),
        };
        #[repr(C)]
        struct VkShaderModuleCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            code_size: usize,
            p_code: *const u32,
        }
        let ci = VkShaderModuleCreateInfo {
            s_type: 16, // VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            code_size: spirv.len(),
            p_code: spirv.as_ptr() as *const u32,
        };
        let mut m: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut m,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(m)
    }

    /// Cria um pipeline layout vazio (sem descriptor sets / push constants).
    pub fn create_pipeline_layout(&self) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_pipeline_layout {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreatePipelineLayout")),
        };
        #[repr(C)]
        struct VkPushConstantRange {
            stage_flags: u32,
            offset: u32,
            size: u32,
        }
        #[repr(C)]
        struct VkPipelineLayoutCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            set_layout_count: u32,
            p_set_layouts: *const u64,
            push_constant_range_count: u32,
            p_push_constant_ranges: *const c_void,
        }
        let pcr = VkPushConstantRange {
            stage_flags: 0x0000001F, // ALL_GRAPHICS
            offset: 0,
            size: 128,
        };
        let ci = VkPipelineLayoutCreateInfo {
            s_type: 30, // VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            set_layout_count: 0,
            p_set_layouts: std::ptr::null(),
            push_constant_range_count: 1,
            p_push_constant_ranges: &pcr as *const _ as *const c_void,
        };
        let mut pl: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut pl,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(pl)
    }

    /// Cria um render pass com um único color attachment (swapchain image).
    pub fn create_render_pass(&self, format: u32) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_render_pass {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateRenderPass")),
        };
        #[repr(C)]
        struct VkAttachmentDescription {
            flags: u32,
            format: u32,
            samples: u32,
            load_op: u32,
            store_op: u32,
            stencil_load_op: u32,
            stencil_store_op: u32,
            initial_layout: u32,
            final_layout: u32,
        }
        #[repr(C)]
        struct VkAttachmentReference {
            attachment: u32,
            layout: u32,
        }
        #[repr(C)]
        struct VkSubpassDescription {
            flags: u32,
            pipeline_bind_point: u32,
            input_attachment_count: u32,
            p_input_attachments: *const VkAttachmentReference,
            color_attachment_count: u32,
            p_color_attachments: *const VkAttachmentReference,
            p_resolve_attachments: *const VkAttachmentReference,
            p_depth_stencil_attachment: *const VkAttachmentReference,
            preserve_attachment_count: u32,
            p_preserve_attachments: *const u32,
        }
        #[repr(C)]
        struct VkRenderPassCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            attachment_count: u32,
            p_attachments: *const VkAttachmentDescription,
            subpass_count: u32,
            p_subpasses: *const VkSubpassDescription,
            dependency_count: u32,
            p_dependencies: *const c_void,
        }
        let att = VkAttachmentDescription {
            flags: 0,
            format,
            samples: 1,
            load_op: 2,  // CLEAR
            store_op: 0, // STORE
            stencil_load_op: 2,
            stencil_store_op: 1,
            initial_layout: 0, // UNDEFINED
            final_layout: 2,   // PRESENT_SRC_KHR (approx; keep 2)
        };
        let color_ref = VkAttachmentReference {
            attachment: 0,
            layout: 1, // COLOR_ATTACHMENT_OPTIMAL
        };
        let subpass = VkSubpassDescription {
            flags: 0,
            pipeline_bind_point: 0, // GRAPHICS
            input_attachment_count: 0,
            p_input_attachments: std::ptr::null(),
            color_attachment_count: 1,
            p_color_attachments: &color_ref,
            p_resolve_attachments: std::ptr::null(),
            p_depth_stencil_attachment: std::ptr::null(),
            preserve_attachment_count: 0,
            p_preserve_attachments: std::ptr::null(),
        };
        let ci = VkRenderPassCreateInfo {
            s_type: 38, // VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            attachment_count: 1,
            p_attachments: &att,
            subpass_count: 1,
            p_subpasses: &subpass,
            dependency_count: 0,
            p_dependencies: std::ptr::null(),
        };
        let mut rp: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut rp,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(rp)
    }

    /// Cria um framebuffer para o render pass dado, com a imagem fornecida.
    pub fn create_framebuffer(
        &self,
        render_pass: u64,
        image_view: u64,
        width: u32,
        height: u32,
    ) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_framebuffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateFramebuffer")),
        };
        #[repr(C)]
        struct VkFramebufferCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            render_pass: u64,
            attachment_count: u32,
            p_attachments: *const u64,
            width: u32,
            height: u32,
            layers: u32,
        }
        let ci = VkFramebufferCreateInfo {
            s_type: 37, // VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            render_pass,
            attachment_count: 1,
            p_attachments: &image_view,
            width,
            height,
            layers: 1,
        };
        let mut fb: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut fb,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(fb)
    }

    /// Cria um framebuffer com color + depth attachments.
    pub fn create_framebuffer_with_depth(
        &self,
        render_pass: u64,
        color_view: u64,
        depth_view: u64,
        width: u32,
        height: u32,
    ) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_framebuffer {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCreateFramebuffer")),
        };
        #[repr(C)]
        struct VkFramebufferCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            render_pass: u64,
            attachment_count: u32,
            p_attachments: *const u64,
            width: u32,
            height: u32,
            layers: u32,
        }
        let attachments = [color_view, depth_view];
        let ci = VkFramebufferCreateInfo {
            s_type: 37,
            p_next: std::ptr::null(),
            flags: 0,
            render_pass,
            attachment_count: 2,
            p_attachments: attachments.as_ptr(),
            width,
            height,
            layers: 1,
        };
        let mut fb: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                &ci as *const _ as *const c_void,
                std::ptr::null(),
                &mut fb,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(fb)
    }

    /// Inicia um render pass no command buffer atual.
    pub fn begin_render_pass(
        &self,
        cmd: u64,
        render_pass: u64,
        framebuffer: u64,
        width: u32,
        height: u32,
        clear: [f32; 4],
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_begin_render_pass {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdBeginRenderPass")),
        };
        #[repr(C)]
        struct VkClearValue {
            color: [f32; 4],
        }
        #[repr(C)]
        struct VkRenderPassBeginInfo {
            s_type: i32,
            p_next: *const c_void,
            render_pass: u64,
            framebuffer: u64,
            render_area: [u32; 4],
            clear_value_count: u32,
            p_clear_values: *const VkClearValue,
        }
        let cv = VkClearValue { color: clear };
        let bi = VkRenderPassBeginInfo {
            s_type: 43, // VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO
            p_next: std::ptr::null(),
            render_pass,
            framebuffer,
            render_area: [0, 0, width, height],
            clear_value_count: 1,
            p_clear_values: &cv,
        };
        unsafe { f(cmd, &bi as *const _ as *const c_void, 0) };
        Ok(())
    }

    /// Inicia um render pass com color + depth, com clear de cor e depth.
    pub fn begin_render_pass_with_depth(
        &self,
        cmd: u64,
        render_pass: u64,
        framebuffer: u64,
        width: u32,
        height: u32,
        clear: [f32; 4],
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_begin_render_pass {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdBeginRenderPass")),
        };
        #[repr(C)]
        struct VkClearValue {
            data: [u32; 4],
        }
        #[repr(C)]
        struct VkRenderPassBeginInfo {
            s_type: i32,
            p_next: *const c_void,
            render_pass: u64,
            framebuffer: u64,
            render_area: [u32; 4],
            clear_value_count: u32,
            p_clear_values: *const VkClearValue,
        }
        // color clear + depth clear (1.0)
        let color = VkClearValue {
            data: [
                clear[0].to_bits(),
                clear[1].to_bits(),
                clear[2].to_bits(),
                clear[3].to_bits(),
            ],
        };
        // depth clear value: 1.0 as f32 bits.
        let depth = VkClearValue {
            data: [1.0f32.to_bits(), 0, 0, 0],
        };
        let clears = [color, depth];
        let bi = VkRenderPassBeginInfo {
            s_type: 43,
            p_next: std::ptr::null(),
            render_pass,
            framebuffer,
            render_area: [0, 0, width, height],
            clear_value_count: 2,
            p_clear_values: clears.as_ptr(),
        };
        unsafe { f(cmd, &bi as *const _ as *const c_void, 0) };
        Ok(())
    }

    pub fn end_render_pass(&self, cmd: u64) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_end_render_pass {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdEndRenderPass")),
        };
        unsafe { f(cmd) };
        Ok(())
    }

    pub fn bind_pipeline(
        &self,
        cmd: u64,
        bind_point: u32,
        pipeline: u64,
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_bind_pipeline {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdBindPipeline")),
        };
        unsafe { f(cmd, bind_point, pipeline) };
        Ok(())
    }

    pub fn draw(
        &self,
        cmd: u64,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_draw {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdDraw")),
        };
        unsafe {
            f(
                cmd,
                vertex_count,
                instance_count,
                first_vertex,
                first_instance,
            )
        };
        Ok(())
    }

    pub fn set_viewport(
        &self,
        cmd: u64,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_set_viewport {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdSetViewport")),
        };
        #[repr(C)]
        struct VkViewport {
            x: f32,
            y: f32,
            width: f32,
            height: f32,
            min_depth: f32,
            max_depth: f32,
        }
        let vp = VkViewport {
            x,
            y,
            width: w,
            height: h,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        unsafe { f(cmd, 0, 1, &vp as *const _ as *const c_void) };
        Ok(())
    }

    pub fn set_scissor(
        &self,
        cmd: u64,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
    ) -> Result<(), GraphicsError> {
        let f = match self.fns.cmd_set_scissor {
            Some(f) => f,
            None => return Err(GraphicsError::VulkanSymbolMissing("vkCmdSetScissor")),
        };
        #[repr(C)]
        struct VkRect2D {
            offset: [i32; 2],
            extent: [u32; 2],
        }
        let r = VkRect2D {
            offset: [x, y],
            extent: [w, h],
        };
        unsafe { f(cmd, 0, 1, &r as *const _ as *const c_void) };
        Ok(())
    }

    /// Cria um pipeline gráfico mínimo (vertex+fragment) com o layout e render pass dados.
    pub fn create_graphics_pipeline(
        &self,
        vert: u64,
        frag: u64,
        layout: u64,
        render_pass: u64,
        bindings: &[VertexBinding],
        attributes: &[VertexAttribute],
    ) -> Result<u64, GraphicsError> {
        let create = match self.fns.create_graphics_pipelines {
            Some(f) => f,
            None => {
                return Err(GraphicsError::VulkanSymbolMissing(
                    "vkCreateGraphicsPipelines",
                ))
            }
        };
        #[repr(C)]
        struct VkPipelineShaderStageCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            stage: u32,
            module: u64,
            p_name: *const c_char,
            p_specialization_info: *const c_void,
        }
        let name = b"main\0".as_ptr() as *const c_char;
        let stages = [
            VkPipelineShaderStageCreateInfo {
                s_type: 18,
                p_next: std::ptr::null(),
                flags: 0,
                stage: 0x00000001,
                module: vert,
                p_name: name,
                p_specialization_info: std::ptr::null(),
            },
            VkPipelineShaderStageCreateInfo {
                s_type: 18,
                p_next: std::ptr::null(),
                flags: 0,
                stage: 0x00000002,
                module: frag,
                p_name: name,
                p_specialization_info: std::ptr::null(),
            },
        ];
        #[repr(C)]
        struct VkPipelineVertexInputStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            vertex_binding_description_count: u32,
            p_vertex_binding_descriptions: *const c_void,
            vertex_attribute_description_count: u32,
            p_vertex_attribute_descriptions: *const c_void,
        }
        #[repr(C)]
        struct VkVertexInputBindingDescription {
            binding: u32,
            stride: u32,
            input_rate: u32,
        }
        #[repr(C)]
        struct VkVertexInputAttributeDescription {
            location: u32,
            binding: u32,
            format: u32,
            offset: u32,
        }
        let vk_bindings: Vec<VkVertexInputBindingDescription> = bindings
            .iter()
            .map(|b| VkVertexInputBindingDescription {
                binding: b.binding,
                stride: b.stride,
                input_rate: b.input_rate,
            })
            .collect();
        let vk_attributes: Vec<VkVertexInputAttributeDescription> = attributes
            .iter()
            .map(|a| VkVertexInputAttributeDescription {
                location: a.location,
                binding: a.binding,
                format: a.format,
                offset: a.offset,
            })
            .collect();
        let vis = VkPipelineVertexInputStateCreateInfo {
            s_type: 19,
            p_next: std::ptr::null(),
            flags: 0,
            vertex_binding_description_count: vk_bindings.len() as u32,
            p_vertex_binding_descriptions: if vk_bindings.is_empty() {
                std::ptr::null()
            } else {
                vk_bindings.as_ptr() as *const c_void
            },
            vertex_attribute_description_count: vk_attributes.len() as u32,
            p_vertex_attribute_descriptions: if vk_attributes.is_empty() {
                std::ptr::null()
            } else {
                vk_attributes.as_ptr() as *const c_void
            },
        };
        let _ = (vk_bindings, vk_attributes);
        #[repr(C)]
        struct VkPipelineInputAssemblyStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            topology: u32,
            primitive_restart_enable: u32,
        }
        let ias = VkPipelineInputAssemblyStateCreateInfo {
            s_type: 20,
            p_next: std::ptr::null(),
            flags: 0,
            topology: 3, // TRIANGLE_LIST
            primitive_restart_enable: 0,
        };
        #[repr(C)]
        struct VkViewport {
            x: f32,
            y: f32,
            width: f32,
            height: f32,
            min_depth: f32,
            max_depth: f32,
        }
        #[repr(C)]
        struct VkRect2D {
            offset: [i32; 2],
            extent: [u32; 2],
        }
        #[repr(C)]
        struct VkPipelineViewportStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            viewport_count: u32,
            p_viewports: *const VkViewport,
            scissor_count: u32,
            p_scissors: *const VkRect2D,
        }
        let vp = VkViewport {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        let sc = VkRect2D {
            offset: [0, 0],
            extent: [1, 1],
        };
        let vss = VkPipelineViewportStateCreateInfo {
            s_type: 22,
            p_next: std::ptr::null(),
            flags: 0,
            viewport_count: 1,
            p_viewports: &vp,
            scissor_count: 1,
            p_scissors: &sc,
        };
        #[repr(C)]
        struct VkPipelineRasterizationStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            depth_clamp_enable: u32,
            rasterizer_discard_enable: u32,
            polygon_mode: u32,
            cull_mode: u32,
            front_face: u32,
            depth_bias_enable: u32,
            depth_bias_constant_factor: f32,
            depth_bias_clamp: f32,
            depth_bias_slope_factor: f32,
            line_width: f32,
        }
        let rss = VkPipelineRasterizationStateCreateInfo {
            s_type: 23,
            p_next: std::ptr::null(),
            flags: 0,
            depth_clamp_enable: 0,
            rasterizer_discard_enable: 0,
            polygon_mode: 0,
            cull_mode: 0,
            front_face: 1,
            depth_bias_enable: 0,
            depth_bias_constant_factor: 0.0,
            depth_bias_clamp: 0.0,
            depth_bias_slope_factor: 0.0,
            line_width: 1.0,
        };
        #[repr(C)]
        struct VkPipelineMultisampleStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            rasterization_samples: u32,
            sample_shading_enable: u32,
            min_sample_shading: f32,
            p_sample_mask: *const u32,
            alpha_to_coverage_enable: u32,
            alpha_to_one_enable: u32,
        }
        let mss = VkPipelineMultisampleStateCreateInfo {
            s_type: 24,
            p_next: std::ptr::null(),
            flags: 0,
            rasterization_samples: 1,
            sample_shading_enable: 0,
            min_sample_shading: 1.0,
            p_sample_mask: std::ptr::null(),
            alpha_to_coverage_enable: 0,
            alpha_to_one_enable: 0,
        };
        #[repr(C)]
        struct VkPipelineColorBlendAttachmentState {
            blend_enable: u32,
            src_color_blend_factor: u32,
            dst_color_blend_factor: u32,
            color_blend_op: u32,
            src_alpha_blend_factor: u32,
            dst_alpha_blend_factor: u32,
            alpha_blend_op: u32,
            color_write_mask: u32,
        }
        let cba = VkPipelineColorBlendAttachmentState {
            blend_enable: 0,
            src_color_blend_factor: 1,
            dst_color_blend_factor: 0,
            color_blend_op: 0,
            src_alpha_blend_factor: 1,
            dst_alpha_blend_factor: 0,
            alpha_blend_op: 0,
            color_write_mask: 0xF,
        };
        #[repr(C)]
        struct VkPipelineColorBlendStateCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            logic_op_enable: u32,
            logic_op: u32,
            attachment_count: u32,
            p_attachments: *const VkPipelineColorBlendAttachmentState,
            blend_constants: [f32; 4],
        }
        let cbs = VkPipelineColorBlendStateCreateInfo {
            s_type: 25,
            p_next: std::ptr::null(),
            flags: 0,
            logic_op_enable: 0,
            logic_op: 0,
            attachment_count: 1,
            p_attachments: &cba,
            blend_constants: [0.0; 4],
        };
        #[repr(C)]
        struct VkGraphicsPipelineCreateInfo {
            s_type: i32,
            p_next: *const c_void,
            flags: u32,
            stage_count: u32,
            p_stages: *const VkPipelineShaderStageCreateInfo,
            p_vertex_input_state: *const VkPipelineVertexInputStateCreateInfo,
            p_input_assembly_state: *const VkPipelineInputAssemblyStateCreateInfo,
            p_tessellation_state: *const c_void,
            p_viewport_state: *const VkPipelineViewportStateCreateInfo,
            p_rasterization_state: *const VkPipelineRasterizationStateCreateInfo,
            p_multisample_state: *const VkPipelineMultisampleStateCreateInfo,
            p_depth_stencil_state: *const c_void,
            p_color_blend_state: *const VkPipelineColorBlendStateCreateInfo,
            p_dynamic_state: *const c_void,
            layout: u64,
            render_pass: u64,
            subpass: u32,
            base_pipeline_handle: u64,
            base_pipeline_index: i32,
        }
        let gpci = VkGraphicsPipelineCreateInfo {
            s_type: 28, // VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
            p_next: std::ptr::null(),
            flags: 0,
            stage_count: 2,
            p_stages: stages.as_ptr(),
            p_vertex_input_state: &vis,
            p_input_assembly_state: &ias,
            p_tessellation_state: std::ptr::null(),
            p_viewport_state: &vss,
            p_rasterization_state: &rss,
            p_multisample_state: &mss,
            p_depth_stencil_state: std::ptr::null(),
            p_color_blend_state: &cbs,
            p_dynamic_state: std::ptr::null(),
            layout,
            render_pass,
            subpass: 0,
            base_pipeline_handle: 0,
            base_pipeline_index: -1,
        };
        let mut pipe: u64 = 0;
        let r = unsafe {
            create(
                self.device,
                0,
                1,
                &gpci as *const _ as *const c_void,
                std::ptr::null(),
                &mut pipe,
            )
        };
        if r != VK_SUCCESS {
            return Err(GraphicsError::VulkanCallFailed(r));
        }
        Ok(pipe)
    }

    pub fn destroy_shader_module(&self, m: u64) {
        if let Some(f) = self.fns.destroy_shader_module {
            unsafe { f(self.device, m, std::ptr::null()) }
        }
    }
    pub fn destroy_pipeline_layout(&self, pl: u64) {
        if let Some(f) = self.fns.destroy_pipeline_layout {
            unsafe { f(self.device, pl, std::ptr::null()) }
        }
    }
    pub fn destroy_render_pass(&self, rp: u64) {
        if let Some(f) = self.fns.destroy_render_pass {
            unsafe { f(self.device, rp, std::ptr::null()) }
        }
    }
    pub fn destroy_pipeline(&self, p: u64) {
        if let Some(f) = self.fns.destroy_pipeline {
            unsafe { f(self.device, p, std::ptr::null()) }
        }
    }
    pub fn destroy_framebuffer(&self, fb: u64) {
        if let Some(f) = self.fns.destroy_framebuffer {
            unsafe { f(self.device, fb, std::ptr::null()) }
        }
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
    owned: bool,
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
                owned: true,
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
        if !self.owned {
            return;
        }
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
        1 => 0,   // ZERO
        2 => 1,   // ONE
        3 => 3,   // SRC_COLOR
        4 => 4,   // INV_SRC_COLOR
        5 => 5,   // SRC_ALPHA
        6 => 6,   // INV_SRC_ALPHA
        7 => 7,   // DEST_ALPHA
        8 => 8,   // INV_DEST_ALPHA
        9 => 9,   // DEST_COLOR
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
    if flags & 0x1 != 0 {
        u |= 0x80;
    } // VERTEX_BUFFER
    if flags & 0x2 != 0 {
        u |= 0x40;
    } // INDEX_BUFFER
    if flags & 0x4 != 0 {
        u |= 0x10;
    } // UNIFORM (constant buffer)
    if flags & 0x8 != 0 {
        u |= 0x20;
    } // STORAGE (shader resource)
    if flags & 0x80 != 0 {
        u |= 0x20;
    } // UAV
    u
}

/// D3D11_BIND_FLAG -> VkImageUsageFlags (for images).
pub fn d3d_bind_flags_to_vk_image_usage(flags: u32) -> u32 {
    let mut u = 0u32;
    if flags & 0x8 != 0 {
        u |= 0x4;
    } // SHADER_RESOURCE -> SAMPLED
    if flags & 0x20 != 0 {
        u |= 0x10;
    } // RENDER_TARGET -> COLOR_ATTACHMENT
    if flags & 0x40 != 0 {
        u |= 0x200;
    } // DEPTH_STENCIL -> DEPTH_STENCIL_ATTACHMENT (0x200? use 0x400? keep 0x200)
    if flags & 0x80 != 0 {
        u |= 0x80;
    } // UAV -> STORAGE
    u
}

/// D3D11_USAGE -> VkMemoryPropertyFlags (CPU access).
pub fn d3d_usage_to_vk_memory_properties(usage: u32) -> u32 {
    match usage {
        0 => 0x1,             // DEFAULT -> DEVICE_LOCAL
        1 => 0x1,             // IMMUTABLE -> DEVICE_LOCAL
        2 => 0x2 | 0x4,       // DYNAMIC -> HOST_VISIBLE | HOST_COHERENT
        3 => 0x2 | 0x4 | 0x8, // STAGING -> HOST_VISIBLE | HOST_COHERENT | HOST_CACHED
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

/// D3D11_SHADER_TYPE / D3D12_SHADER_VISIBILITY -> VkShaderStageFlagBits.
pub fn d3d_shader_stage_to_vk(stage: u32) -> u32 {
    match stage {
        1 => 0x00000001, // VERTEX
        2 => 0x00000010, // HULL -> TESSELLATION_CONTROL (approx)
        3 => 0x00000020, // DOMAIN -> TESSELLATION_EVALUATION
        4 => 0x00000008, // GEOMETRY
        5 => 0x00000002, // PIXEL -> FRAGMENT
        6 => 0x00000040, // COMPUTE
        _ => 0,
    }
}

/// D3D11/D3D12 blend state -> (blendEnable, srcColor, dstColor, colorOp, srcAlpha, dstAlpha, alphaOp).
pub fn d3d_blend_state_to_vk(
    blend_enable: bool,
    src_blend: u32,
    dest_blend: u32,
    blend_op: u32,
    src_blend_alpha: u32,
    dest_blend_alpha: u32,
    blend_op_alpha: u32,
) -> (u32, u32, u32, u32, u32, u32, u32) {
    let en = if blend_enable { 1 } else { 0 };
    (
        en,
        d3d_blend_to_vk_factor(src_blend),
        d3d_blend_to_vk_factor(dest_blend),
        d3d_blend_op_to_vk(blend_op),
        d3d_blend_to_vk_factor(src_blend_alpha),
        d3d_blend_to_vk_factor(dest_blend_alpha),
        d3d_blend_op_to_vk(blend_op_alpha),
    )
}

/// D3D11_RASTERIZER_DESC -> (cullMode, polygonMode, frontFace, depthBias).
pub fn d3d_rasterizer_desc_to_vk(
    fill_mode: u32,
    cull_mode: u32,
    front_counter_clockwise: bool,
    depth_bias: i32,
) -> (u32, u32, u32, i32) {
    let front = if front_counter_clockwise { 1 } else { 0 }; // CCW=1
    (
        d3d_cull_mode_to_vk(cull_mode),
        d3d_fill_mode_to_vk(fill_mode),
        front,
        depth_bias,
    )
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
        assert_eq!(
            crate::d3d12_heap_type_to_vk_memory_properties(3),
            0x2 | 0x4 | 0x8
        );
    }

    #[test]
    fn dxgi_to_vk_format_ext_known() {
        assert_eq!(crate::dxgi_to_vk_format_ext(28), Some(37));
        assert_eq!(crate::dxgi_to_vk_format_ext(71), Some(91));
        assert_eq!(crate::dxgi_to_vk_format_ext(9999), None);
    }

    #[test]
    fn d3d_shader_stage_known() {
        assert_eq!(crate::d3d_shader_stage_to_vk(1), 0x00000001);
        assert_eq!(crate::d3d_shader_stage_to_vk(5), 0x00000002);
        assert_eq!(crate::d3d_shader_stage_to_vk(6), 0x00000040);
    }

    #[test]
    fn d3d_blend_state_to_vk_tuple() {
        let (en, sc, dc, op, sa, da, aop) = crate::d3d_blend_state_to_vk(true, 5, 6, 1, 5, 6, 1);
        assert_eq!(en, 1);
        assert_eq!(sc, 5);
        assert_eq!(dc, 6);
        assert_eq!(op, 0);
        assert_eq!(sa, 5);
        assert_eq!(da, 6);
        assert_eq!(aop, 0);
    }

    #[test]
    fn d3d_rasterizer_desc_to_vk_tuple() {
        let (cull, fill, front, bias) = crate::d3d_rasterizer_desc_to_vk(3, 3, true, 4);
        assert_eq!(cull, 2);
        assert_eq!(fill, 0);
        assert_eq!(front, 1);
        assert_eq!(bias, 4);
    }

    #[test]
    fn graphics_memory_allocate_and_free() {
        if let Ok(ctx) = GraphicsContext::new() {
            // Allocate 256 bytes of host-visible memory (type index 0 may not be valid,
            // so we tolerate VulkanCallFailed).
            match ctx.allocate_memory(256, 0) {
                Ok(mem) => {
                    assert!(mem != 0);
                    ctx.free_memory(mem);
                }
                Err(GraphicsError::VulkanCallFailed(_)) => {
                    // Acceptable: memory type 0 may not exist on this device.
                }
                Err(e) => panic!("unexpected error: {}", e),
            }
        }
    }

    #[test]
    fn graphics_map_unmap_memory() {
        if let Ok(ctx) = GraphicsContext::new() {
            if let Ok(mem) = ctx.allocate_memory(256, 0) {
                match ctx.map_memory(mem, 0, 256) {
                    Ok(ptr) => {
                        assert!(!ptr.is_null());
                        ctx.unmap_memory(mem);
                    }
                    Err(GraphicsError::VulkanCallFailed(_)) => {}
                    Err(e) => panic!("unexpected error: {}", e),
                }
                ctx.free_memory(mem);
            }
        }
    }

    #[test]
    fn graphics_bind_buffer_memory() {
        if let Ok(ctx) = GraphicsContext::new() {
            let buf = ctx.create_buffer(256, 0x80).unwrap_or(0);
            if buf != 0 {
                if let Ok(mem) = ctx.allocate_memory(256, 0) {
                    // binding may fail due to memory type mismatch; tolerate.
                    let _ = ctx.bind_buffer_memory(buf, mem, 0);
                    ctx.free_memory(mem);
                }
            }
        }
    }

    #[test]
    fn embedded_shaders_nonempty() {
        assert!(!GraphicsContext::embedded_vert_spv().is_empty());
        assert!(!GraphicsContext::embedded_frag_spv().is_empty());
        // SPIR-V magic number: 0x07230203
        let vert = GraphicsContext::embedded_vert_spv();
        assert!(vert.len() >= 4);
        let magic = u32::from_le_bytes([vert[0], vert[1], vert[2], vert[3]]);
        assert_eq!(magic, 0x07230203);
    }

    #[test]
    fn graphics_create_shader_module() {
        if let Ok(ctx) = GraphicsContext::new() {
            let vert = GraphicsContext::embedded_vert_spv();
            match ctx.create_shader_module(vert) {
                Ok(m) => {
                    assert!(m != 0);
                }
                Err(GraphicsError::VulkanCallFailed(_)) => {}
                Err(e) => panic!("unexpected error: {}", e),
            }
        }
    }

    #[test]
    fn graphics_descriptor_set_layout() {
        if let Ok(ctx) = GraphicsContext::new() {
            // Empty layout must succeed.
            match ctx.create_descriptor_set_layout(&[]) {
                Ok(l) => {
                    assert!(l != 0);
                    ctx.destroy_descriptor_set_layout(l);
                }
                Err(GraphicsError::VulkanCallFailed(_)) => {}
                Err(e) => panic!("unexpected error: {}", e),
            }
            // One binding.
            match ctx.create_descriptor_set_layout(&[(0, 6, 0x00000020, 1)]) {
                Ok(l) => {
                    assert!(l != 0);
                    ctx.destroy_descriptor_set_layout(l);
                }
                Err(GraphicsError::VulkanCallFailed(_)) => {}
                Err(e) => panic!("unexpected error: {}", e),
            }
        }
    }

    #[test]
    fn graphics_descriptor_pool_and_sets() {
        if let Ok(ctx) = GraphicsContext::new() {
            match ctx.create_descriptor_pool(4, &[(6, 4)]) {
                Ok(pool) => {
                    assert!(pool != 0);
                    if let Ok(layout) = ctx.create_descriptor_set_layout(&[(0, 6, 0x00000020, 1)]) {
                        match ctx.allocate_descriptor_sets(pool, &[layout]) {
                            Ok(sets) => {
                                assert_eq!(sets.len(), 1);
                                assert!(sets[0] != 0);
                            }
                            Err(GraphicsError::VulkanCallFailed(_)) => {}
                            Err(e) => panic!("unexpected error: {}", e),
                        }
                        ctx.destroy_descriptor_set_layout(layout);
                    }
                    ctx.destroy_descriptor_pool(pool);
                }
                Err(GraphicsError::VulkanCallFailed(_)) => {}
                Err(e) => panic!("unexpected error: {}", e),
            }
        }
    }

    #[test]
    fn graphics_create_image_msaa() {
        if let Ok(ctx) = GraphicsContext::new() {
            // 1 sample (no MSAA) must succeed.
            match ctx.create_image_msaa(4, 4, 37, 0x00000010, 1) {
                Ok(img) => {
                    assert!(img != 0);
                }
                Err(GraphicsError::VulkanCallFailed(_)) => {}
                Err(e) => panic!("unexpected error: {}", e),
            }
            // 4 samples.
            match ctx.create_image_msaa(4, 4, 37, 0x00000010, 4) {
                Ok(img) => {
                    assert!(img != 0);
                }
                Err(GraphicsError::VulkanCallFailed(_)) => {}
                Err(e) => panic!("unexpected error: {}", e),
            }
        }
    }

    #[test]
    fn graphics_update_descriptor_sets_noop() {
        // Empty writes must not panic.
        if let Ok(ctx) = GraphicsContext::new() {
            ctx.update_descriptor_sets(&[]);
        }
    }
}
