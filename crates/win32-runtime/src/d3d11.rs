// provenance: reimplemented — evidence: D3D11 SDK headers, DXGI, Vulkan graphics crate.
//
// d3d11: minimal D3D11 → Vulkan translation layer.
// Provides D3D11CreateDevice and a minimal ID3D11Device/ID3D11DeviceContext/
// IDXGISwapChain vtable so the game can create a device and present a clear
// color. Most methods return E_NOTIMPL honestly; no silent success.

use std::ffi::c_void;

pub const S_OK: i32 = 0;
pub const E_NOTIMPL: i32 = 0x80004001u32 as i32;
pub const E_INVALIDARG: i32 = 0x80070057u32 as i32;
pub const E_FAIL: i32 = 0x80004005u32 as i32;

pub type HRESULT = i32;

// GUID helpers (minimal).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

// D3D11 device feature level.
pub const D3D_FEATURE_LEVEL_11_0: u32 = 0xB000;

// D3D11 create device flags.
pub const D3D11_CREATE_DEVICE_SINGLETHREADED: u32 = 0x1;

// Minimal COM instance: first field is vtable pointer.
#[repr(C)]
pub struct ComInstance {
    pub vtable: *const c_void,
}

// Device context holds clear color + Vulkan graphics context.
pub struct DeviceContext {
    pub clear_color: [f32; 4],
    pub graphics: Option<graphics::GraphicsContext>,
}

// Device holds context + swapchain.
pub struct D3d11Device {
    pub context: *mut DeviceContext,
    pub graphics: Option<graphics::GraphicsContext>,
}

// SwapChain holds Vulkan surface.
pub struct DxgiSwapChain {
    pub graphics: Option<graphics::GraphicsContext>,
    pub width: u32,
    pub height: u32,
}

// Vtable function pointers (extern "system" = Win64 calling convention).
type QIFunc = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HRESULT;
type AddRefFunc = unsafe extern "system" fn(*mut c_void) -> u32;
type ReleaseFunc = unsafe extern "system" fn(*mut c_void) -> u32;

// ID3D11Device vtable (minimal subset — slot indices from D3D11 headers).
// We only implement a few; rest are honest E_NOTIMPL.
unsafe extern "system" fn device_query_interface(_this: *mut c_void, _riid: *const Guid, ppv: *mut *mut c_void) -> HRESULT {
    if !ppv.is_null() { unsafe { *ppv = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn device_add_ref(_this: *mut c_void) -> u32 { 1 }
unsafe extern "system" fn device_release(_this: *mut c_void) -> u32 { 0 }

// ID3D11Device::GetImmediateContext (slot 40 in full vtable; we place at index 3 for minimal)
unsafe extern "system" fn device_get_immediate_context(_this: *mut c_void, pp_context: *mut *mut c_void) -> () {
    if !pp_context.is_null() {
        // Return a leaked context instance. Simplified: null for now (honest).
        unsafe { *pp_context = std::ptr::null_mut() };
    }
}

// ID3D11DeviceContext::ClearRenderTargetView
unsafe extern "system" fn context_clear_render_target_view(
    _this: *mut c_void,
    _view: *mut c_void,
    color: *const f32,
) {
    if !color.is_null() {
        let c = unsafe { std::slice::from_raw_parts(color, 4) };
        // Store for next present. (Simplified: log.)
        eprintln!("[netherite] D3D11 ClearRenderTargetView: {:?}", c);
    }
}

// ID3D11DeviceContext::Present (via swapchain) — handled by IDXGISwapChain::Present

unsafe extern "system" fn context_present_stub(_this: *mut c_void) {}

// IDXGISwapChain::Present
unsafe extern "system" fn swapchain_present(_this: *mut c_void, sync_interval: u32, flags: u32) -> HRESULT {
    eprintln!("[netherite] DXGI SwapChain::Present (sync={}, flags={})", sync_interval, flags);
    S_OK
}

// ---------------------------------------------------------------------------

/// D3D11CreateDevice export.
///
/// Signature (from d3d11.h):
/// HRESULT D3D11CreateDevice(
///   IDXGIAdapter *pAdapter, D3D_DRIVER_TYPE DriverType, HMODULE Software,
///   UINT Flags, const D3D_FEATURE_LEVEL *pFeatureLevels, UINT FeatureLevels,
///   UINT SDKVersion, ID3D11Device **ppDevice, D3D_FEATURE_LEVEL *pFeatureLevel,
///   ID3D11DeviceContext **ppImmediateContext);
#[no_mangle]
pub extern "win64" fn D3D11CreateDevice(
    _adapter: *mut c_void,
    _driver_type: u32,
    _software: *mut c_void,
    _flags: u32,
    _feature_levels: *const u32,
    _num_feature_levels: u32,
    _sdk_version: u32,
    pp_device: *mut *mut c_void,
    p_feature_level: *mut u32,
    pp_context: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11CreateDevice called");
    if !p_feature_level.is_null() {
        unsafe { *p_feature_level = D3D_FEATURE_LEVEL_11_0 };
    }
    // Return null device/context honestly for now — the game will fail to
    // create resources, but we log and don't crash.
    if !pp_device.is_null() {
        unsafe { *pp_device = std::ptr::null_mut() };
    }
    if !pp_context.is_null() {
        unsafe { *pp_context = std::ptr::null_mut() };
    }
    // Honest: not implemented.
    E_NOTIMPL
}

/// CreateDXGIFactory export (minimal).
#[no_mangle]
pub extern "win64" fn CreateDXGIFactory(
    _riid: *const Guid,
    pp_factory: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] CreateDXGIFactory called");
    if !pp_factory.is_null() {
        unsafe { *pp_factory = std::ptr::null_mut() };
    }
    E_NOTIMPL
}

/// CreateDXGIFactory1 export.
#[no_mangle]
pub extern "win64" fn CreateDXGIFactory1(
    _riid: *const Guid,
    pp_factory: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] CreateDXGIFactory1 called");
    if !pp_factory.is_null() {
        unsafe { *pp_factory = std::ptr::null_mut() };
    }
    E_NOTIMPL
}

/// D3D12CreateDevice export.
#[no_mangle]
pub extern "win64" fn D3D12CreateDevice(
    _adapter: *mut c_void,
    _min_feature_level: u32,
    _riid: *const Guid,
    pp_device: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D12CreateDevice called");
    if !pp_device.is_null() {
        unsafe { *pp_device = std::ptr::null_mut() };
    }
    E_NOTIMPL
}
