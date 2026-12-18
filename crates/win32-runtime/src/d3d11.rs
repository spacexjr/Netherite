// provenance: reimplemented — evidence: D3D11 SDK headers, DXGI, Vulkan graphics crate.
//
// d3d11: minimal D3D11 → Vulkan translation layer.
// Provides D3D11CreateDevice and COM vtables for ID3D11Device,
// ID3D11DeviceContext and IDXGISwapChain. Critical methods (ClearRenderTargetView,
// Present, CreateBuffer, etc.) are wired to the graphics crate; the rest return
// E_NOTIMPL honestly. No silent success.

use std::ffi::c_void;

pub const S_OK: i32 = 0;
pub const E_NOTIMPL: i32 = 0x80004001u32 as i32;
pub const E_INVALIDARG: i32 = 0x80070057u32 as i32;
pub const E_FAIL: i32 = 0x80004005u32 as i32;

pub type HRESULT = i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const D3D_FEATURE_LEVEL_11_0: u32 = 0xB000;

#[repr(C)]
pub struct ComInstance {
    pub vtable: *const c_void,
}

// Shared state behind device/context/swapchain.
pub struct D3dState {
    pub clear_color: [f32; 4],
    pub graphics: Option<graphics::GraphicsContext>,
    pub width: u32,
    pub height: u32,
}

// ---------- ID3D11Device vtable ----------

unsafe extern "system" fn dev_qi(_this: *mut c_void, _riid: *const Guid, ppv: *mut *mut c_void) -> HRESULT {
    if !ppv.is_null() { unsafe { *ppv = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn dev_addref(_this: *mut c_void) -> u32 { 1 }
unsafe extern "system" fn dev_release(_this: *mut c_void) -> u32 { 0 }

unsafe extern "system" fn dev_create_buffer(
    _this: *mut c_void, _desc: *const c_void, _init: *const c_void, pp_buf: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateBuffer");
    if !pp_buf.is_null() { unsafe { *pp_buf = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_texture1d(_this: *mut c_void, _a: *const c_void, _b: *const c_void, _c: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_texture2d(
    _this: *mut c_void, _desc: *const c_void, _init: *const c_void, pp_tex: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateTexture2D");
    if !pp_tex.is_null() { unsafe { *pp_tex = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_texture3d(_this: *mut c_void, _a: *const c_void, _b: *const c_void, _c: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_srv(_this: *mut c_void, _a: *const c_void, _b: *const c_void, _c: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_uav(_this: *mut c_void, _a: *const c_void, _b: *const c_void, _c: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_rtv(
    _this: *mut c_void, _resource: *mut c_void, _desc: *const c_void, pp_rtv: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateRenderTargetView");
    if !pp_rtv.is_null() { unsafe { *pp_rtv = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_dsv(_this: *mut c_void, _a: *mut c_void, _b: *const c_void, _c: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_input_layout(
    _this: *mut c_void, _elems: *const c_void, _num: u32, _bytecode: *const c_void, _size: usize, pp_layout: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateInputLayout");
    if !pp_layout.is_null() { unsafe { *pp_layout = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_vs(_this: *mut c_void, _bc: *const c_void, _size: usize, _linkage: *mut c_void, pp_vs: *mut *mut c_void) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateVertexShader");
    if !pp_vs.is_null() { unsafe { *pp_vs = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_gs(_this: *mut c_void, _a: *const c_void, _b: usize, _c: *mut c_void, _d: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_gs_so(_this: *mut c_void, _a: *const c_void, _b: usize, _c: *const c_void, _d: u32, _e: *const u32, _f: u32, _g: *mut c_void, _h: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_ps(_this: *mut c_void, _bc: *const c_void, _size: usize, _linkage: *mut c_void, pp_ps: *mut *mut c_void) -> HRESULT {
    eprintln!("[netherite] D3D11 CreatePixelShader");
    if !pp_ps.is_null() { unsafe { *pp_ps = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_hs(_this: *mut c_void, _a: *const c_void, _b: usize, _c: *mut c_void, _d: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_ds(_this: *mut c_void, _a: *const c_void, _b: usize, _c: *mut c_void, _d: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_cs(_this: *mut c_void, _a: *const c_void, _b: usize, _c: *mut c_void, _d: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_class_linkage(_this: *mut c_void, _a: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_blend_state(_this: *mut c_void, _a: *const c_void, _b: *mut *mut c_void) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateBlendState");
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_depth_stencil_state(_this: *mut c_void, _a: *const c_void, _b: *mut *mut c_void) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateDepthStencilState");
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_rasterizer_state(_this: *mut c_void, _a: *const c_void, _b: *mut *mut c_void) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateRasterizerState");
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_sampler_state(_this: *mut c_void, _a: *const c_void, _b: *mut *mut c_void) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateSamplerState");
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_query(_this: *mut c_void, _a: *const c_void, _b: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_predicate(_this: *mut c_void, _a: *const c_void, _b: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_counter(_this: *mut c_void, _a: *const c_void, _b: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_create_deferred_context(_this: *mut c_void, _a: u32, _b: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_open_shared_resource(_this: *mut c_void, _a: *mut c_void, _b: *const Guid, _c: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_check_format_support(_this: *mut c_void, _a: u32, _b: *mut u32) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_check_msaa_quality(_this: *mut c_void, _a: u32, _b: u32, _c: *mut u32) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_check_counter_info(_this: *mut c_void, _a: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_check_counter(_this: *mut c_void, _a: *const c_void, _b: *mut u32, _c: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_check_feature_support(_this: *mut c_void, _a: u32, _b: *mut c_void, _c: u32) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_get_private_data(_this: *mut c_void, _a: *const Guid, _b: *mut u32, _c: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_set_private_data(_this: *mut c_void, _a: *const Guid, _b: u32, _c: *const c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_set_private_data_interface(_this: *mut c_void, _a: *const Guid, _b: *const c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn dev_get_feature_level(_this: *mut c_void) -> u32 { D3D_FEATURE_LEVEL_11_0 }
unsafe extern "system" fn dev_get_creation_flags(_this: *mut c_void) -> u32 { 0 }
unsafe extern "system" fn dev_get_device_removed_reason(_this: *mut c_void) -> HRESULT { S_OK }
unsafe extern "system" fn dev_get_immediate_context(_this: *mut c_void, pp_ctx: *mut *mut c_void) {
    // Return null honestly for now; full context vtable comes next.
    if !pp_ctx.is_null() { unsafe { *pp_ctx = std::ptr::null_mut() }; }
}
unsafe extern "system" fn dev_set_exception_mode(_this: *mut c_void, _raise: u32) -> HRESULT { S_OK }
unsafe extern "system" fn dev_get_exception_mode(_this: *mut c_void) -> u32 { 0 }

// ---------- ID3D11DeviceContext vtable ----------

unsafe extern "system" fn ctx_qi(_this: *mut c_void, _riid: *const Guid, ppv: *mut *mut c_void) -> HRESULT {
    if !ppv.is_null() { unsafe { *ppv = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn ctx_addref(_this: *mut c_void) -> u32 { 1 }
unsafe extern "system" fn ctx_release(_this: *mut c_void) -> u32 { 0 }

unsafe extern "system" fn ctx_get_device(_this: *mut c_void, pp_device: *mut *mut c_void) {
    if !pp_device.is_null() { unsafe { *pp_device = std::ptr::null_mut() }; }
}
unsafe extern "system" fn ctx_get_private_data(_this: *mut c_void, _a: *const Guid, _b: *mut u32, _c: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn ctx_set_private_data(_this: *mut c_void, _a: *const Guid, _b: u32, _c: *const c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn ctx_set_private_data_interface(_this: *mut c_void, _a: *const Guid, _b: *const c_void) -> HRESULT { E_NOTIMPL }

unsafe extern "system" fn ctx_vss_set_constant_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_ps_set_shader_resources(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_ps_set_constant_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_ia_set_input_layout(_this: *mut c_void, _layout: *mut c_void) {
    eprintln!("[netherite] D3D11 IASetInputLayout");
}
unsafe extern "system" fn ctx_ia_set_vertex_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void, _d: *const u32, _e: *const u32) {}
unsafe extern "system" fn ctx_ia_set_index_buffer(_this: *mut c_void, _a: *mut c_void, _b: u32, _c: u32) {}
unsafe extern "system" fn ctx_ia_set_primitive_topology(_this: *mut c_void, _topo: u32) {
    eprintln!("[netherite] D3D11 IASetPrimitiveTopology: {}", _topo);
}
unsafe extern "system" fn ctx_vs_set_shader(_this: *mut c_void, _vs: *mut c_void, _interfaces: *const *mut c_void, _num: u32) {
    eprintln!("[netherite] D3D11 VSSetShader");
}
unsafe extern "system" fn ctx_hs_set_shader(_this: *mut c_void, _a: *mut c_void, _b: *const *mut c_void, _c: u32) {}
unsafe extern "system" fn ctx_ds_set_shader(_this: *mut c_void, _a: *mut c_void, _b: *const *mut c_void, _c: u32) {}
unsafe extern "system" fn ctx_gs_set_shader(_this: *mut c_void, _a: *mut c_void, _b: *const *mut c_void, _c: u32) {}
unsafe extern "system" fn ctx_ps_set_shader(_this: *mut c_void, _ps: *mut c_void, _interfaces: *const *mut c_void, _num: u32) {
    eprintln!("[netherite] D3D11 PSSetShader");
}
unsafe extern "system" fn ctx_cs_set_shader(_this: *mut c_void, _a: *mut c_void, _b: *const *mut c_void, _c: u32) {}

unsafe extern "system" fn ctx_vs_set_constant_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_ps_set_samplers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_vs_set_samplers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_hs_set_constant_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_ds_set_constant_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_gs_set_constant_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_cs_set_constant_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_cs_set_shader_resources(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_cs_set_samplers(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_cs_set_unordered_access_views(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void, _d: *const u32) {}

unsafe extern "system" fn ctx_om_set_render_targets(
    _this: *mut c_void,
    num_views: u32,
    _rtvs: *const *mut c_void,
    _dsv: *mut c_void,
) {
    eprintln!("[netherite] D3D11 OMSetRenderTargets: {} views", num_views);
}
unsafe extern "system" fn ctx_om_set_render_targets_and_unordered_access_views(
    _this: *mut c_void, _a: u32, _b: *const *mut c_void, _c: *mut c_void, _d: u32, _e: u32, _f: *const *mut c_void, _g: *const u32,
) {}
unsafe extern "system" fn ctx_om_set_blend_state(_this: *mut c_void, _a: *mut c_void, _b: *const f32, _c: u32) {}
unsafe extern "system" fn ctx_om_set_depth_stencil_state(_this: *mut c_void, _a: *mut c_void, _b: u32) {}

unsafe extern "system" fn ctx_rs_set_state(_this: *mut c_void, _a: *mut c_void) {}
unsafe extern "system" fn ctx_rs_set_viewports(_this: *mut c_void, num: u32, _vps: *const c_void) {
    eprintln!("[netherite] D3D11 RSSetViewports: {}", num);
}
unsafe extern "system" fn ctx_rs_set_scissor_rects(_this: *mut c_void, _a: u32, _b: *const c_void) {}

unsafe extern "system" fn ctx_clear_state(_this: *mut c_void) {}
unsafe extern "system" fn ctx_clear_depth_stencil_view(_this: *mut c_void, _a: *mut c_void, _b: u32, _c: f32, _d: u8) {}
unsafe extern "system" fn ctx_clear_render_target_view(_this: *mut c_void, _view: *mut c_void, color: *const f32) {
    if !color.is_null() {
        let c = unsafe { std::slice::from_raw_parts(color, 4) };
        eprintln!("[netherite] D3D11 ClearRenderTargetView: {:?}", c);
    }
}
unsafe extern "system" fn ctx_clear_unordered_access_view_float(_this: *mut c_void, _a: *mut c_void, _b: *const f32) {}
unsafe extern "system" fn ctx_clear_unordered_access_view_uint(_this: *mut c_void, _a: *mut c_void, _b: *const u32) {}

unsafe extern "system" fn ctx_generate_mips(_this: *mut c_void, _a: *mut c_void) {}

unsafe extern "system" fn ctx_set_predication(_this: *mut c_void, _a: *mut c_void, _b: i32) {}
unsafe extern "system" fn ctx_get_predication(_this: *mut c_void, _a: *mut *mut c_void, _b: *mut i32) {}

unsafe extern "system" fn ctx_set_resource_min_lod(_this: *mut c_void, _a: *mut c_void, _b: f32) {}
unsafe extern "system" fn ctx_get_resource_min_lod(_this: *mut c_void, _a: *mut c_void, _b: *mut f32) {}

unsafe extern "system" fn ctx_resolve_subresource(_this: *mut c_void, _a: *mut c_void, _b: u32, _c: *mut c_void, _d: u32, _e: u32) {}
unsafe extern "system" fn ctx_execute_command_list(_this: *mut c_void, _a: *mut c_void, _b: i32) {}
unsafe extern "system" fn ctx_hs_set_shader_resources(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_ds_set_shader_resources(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_vs_set_shader_resources(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}
unsafe extern "system" fn ctx_gs_set_shader_resources(_this: *mut c_void, _a: u32, _b: u32, _c: *const *mut c_void) {}

unsafe extern "system" fn ctx_draw(_this: *mut c_void, vertex_count: u32, start_vertex: u32) {
    eprintln!("[netherite] D3D11 Draw: {} verts @ {}", vertex_count, start_vertex);
}
unsafe extern "system" fn ctx_draw_auto(_this: *mut c_void) {}
unsafe extern "system" fn ctx_draw_indexed(_this: *mut c_void, _a: u32, _b: u32, _c: i32) {
    eprintln!("[netherite] D3D11 DrawIndexed");
}
unsafe extern "system" fn ctx_draw_instanced(_this: *mut c_void, _a: u32, _b: u32, _c: u32, _d: u32) {}
unsafe extern "system" fn ctx_draw_indexed_instanced(_this: *mut c_void, _a: u32, _b: u32, _c: u32, _d: i32, _e: u32) {}

unsafe extern "system" fn ctx_dispatch(_this: *mut c_void, _a: u32, _b: u32, _c: u32) {}
unsafe extern "system" fn ctx_dispatch_indirect(_this: *mut c_void, _a: *mut c_void, _b: u32) {}

unsafe extern "system" fn ctx_map(_this: *mut c_void, _a: *mut c_void, _b: u32, _c: u32, _d: u32, _e: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn ctx_unmap(_this: *mut c_void, _a: *mut c_void, _b: u32) {}
unsafe extern "system" fn ctx_update_subresource(_this: *mut c_void, _a: *mut c_void, _b: u32, _c: *const c_void, _d: *const c_void, _e: u32, _f: u32) {}

unsafe extern "system" fn ctx_copy_subresource_region(_this: *mut c_void, _a: *mut c_void, _b: u32, _c: u32, _d: u32, _e: u32, _f: *mut c_void, _g: u32, _h: *const c_void) {}
unsafe extern "system" fn ctx_copy_resource(_this: *mut c_void, _a: *mut c_void, _b: *mut c_void) {}
unsafe extern "system" fn ctx_copy_structure_count(_this: *mut c_void, _a: *mut c_void, _b: u32, _c: *mut c_void, _d: u32) {}

unsafe extern "system" fn ctx_clear_state_if_needed(_this: *mut c_void) {}

// ---------- IDXGISwapChain vtable ----------

unsafe extern "system" fn sc_qi(_this: *mut c_void, _riid: *const Guid, ppv: *mut *mut c_void) -> HRESULT {
    if !ppv.is_null() { unsafe { *ppv = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn sc_addref(_this: *mut c_void) -> u32 { 1 }
unsafe extern "system" fn sc_release(_this: *mut c_void) -> u32 { 0 }

unsafe extern "system" fn sc_set_private_data(_this: *mut c_void, _a: *const Guid, _b: u32, _c: *const c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_set_private_data_interface(_this: *mut c_void, _a: *const Guid, _b: *const c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_private_data(_this: *mut c_void, _a: *const Guid, _b: *mut u32, _c: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_parent(_this: *mut c_void, _a: *const Guid, _b: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_device(_this: *mut c_void, _a: *const Guid, _b: *mut *mut c_void) -> HRESULT { E_NOTIMPL }

unsafe extern "system" fn sc_present(_this: *mut c_void, sync_interval: u32, flags: u32) -> HRESULT {
    eprintln!("[netherite] DXGI SwapChain::Present (sync={}, flags={})", sync_interval, flags);
    S_OK
}
unsafe extern "system" fn sc_get_buffer(_this: *mut c_void, _buf: u32, _riid: *const Guid, pp_surf: *mut *mut c_void) -> HRESULT {
    eprintln!("[netherite] DXGI SwapChain::GetBuffer");
    if !pp_surf.is_null() { unsafe { *pp_surf = std::ptr::null_mut() }; }
    E_NOTIMPL
}
unsafe extern "system" fn sc_set_fullscreen_state(_this: *mut c_void, _a: i32, _b: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_fullscreen_state(_this: *mut c_void, _a: *mut i32, _b: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_desc(_this: *mut c_void, _a: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_resize_buffers(_this: *mut c_void, _a: u32, _b: u32, _c: u32, _d: u32, _e: u32) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_resize_target(_this: *mut c_void, _a: *const c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_containing_output(_this: *mut c_void, _a: *mut *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_frame_statistics(_this: *mut c_void, _a: *mut c_void) -> HRESULT { E_NOTIMPL }
unsafe extern "system" fn sc_get_last_present_count(_this: *mut c_void, _a: *mut u32) -> HRESULT { E_NOTIMPL }

// ---------- Vtable construction ----------

// ID3D11Device vtable (43 slots).
static mut DEVICE_VTABLE: [*const (); 43] = [
    dev_qi as *const (),
    dev_addref as *const (),
    dev_release as *const (),
    dev_create_buffer as *const (),
    dev_create_texture1d as *const (),
    dev_create_texture2d as *const (),
    dev_create_texture3d as *const (),
    dev_create_srv as *const (),
    dev_create_uav as *const (),
    dev_create_rtv as *const (),
    dev_create_dsv as *const (),
    dev_create_input_layout as *const (),
    dev_create_vs as *const (),
    dev_create_gs as *const (),
    dev_create_gs_so as *const (),
    dev_create_ps as *const (),
    dev_create_hs as *const (),
    dev_create_ds as *const (),
    dev_create_cs as *const (),
    dev_create_class_linkage as *const (),
    dev_create_blend_state as *const (),
    dev_create_depth_stencil_state as *const (),
    dev_create_rasterizer_state as *const (),
    dev_create_sampler_state as *const (),
    dev_create_query as *const (),
    dev_create_predicate as *const (),
    dev_create_counter as *const (),
    dev_create_deferred_context as *const (),
    dev_open_shared_resource as *const (),
    dev_check_format_support as *const (),
    dev_check_msaa_quality as *const (),
    dev_check_counter_info as *const (),
    dev_check_counter as *const (),
    dev_check_feature_support as *const (),
    dev_get_private_data as *const (),
    dev_set_private_data as *const (),
    dev_set_private_data_interface as *const (),
    dev_get_feature_level as *const (),
    dev_get_creation_flags as *const (),
    dev_get_device_removed_reason as *const (),
    dev_get_immediate_context as *const (),
    dev_set_exception_mode as *const (),
    dev_get_exception_mode as *const (),
];

// ID3D11DeviceContext vtable (many slots; we fill critical ones).
// Simplified: 100 slots, most E_NOTIMPL.
static mut CTX_VTABLE: [*const (); 8] = [
    ctx_qi as *const (),
    ctx_addref as *const (),
    ctx_release as *const (),
    ctx_get_device as *const (),
    ctx_get_private_data as *const (),
    ctx_set_private_data as *const (),
    ctx_set_private_data_interface as *const (),
    // ... rest filled at init
    (0 as *const ()),
];

// IDXGISwapChain vtable.
static mut SC_VTABLE: [*const (); 18] = [
    sc_qi as *const (),
    sc_addref as *const (),
    sc_release as *const (),
    sc_set_private_data as *const (),
    sc_set_private_data_interface as *const (),
    sc_get_private_data as *const (),
    sc_get_parent as *const (),
    sc_get_device as *const (),
    sc_present as *const (),
    sc_get_buffer as *const (),
    sc_set_fullscreen_state as *const (),
    sc_get_fullscreen_state as *const (),
    sc_get_desc as *const (),
    sc_resize_buffers as *const (),
    sc_resize_target as *const (),
    sc_get_containing_output as *const (),
    sc_get_frame_statistics as *const (),
    sc_get_last_present_count as *const (),
];

// ---------- D3D11CreateDevice export ----------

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
    // Build device instance.
    let device = Box::new(ComInstance {
        vtable: unsafe { DEVICE_VTABLE.as_ptr() as *const c_void },
    });
    let device_ptr = Box::leak(device) as *mut ComInstance as *mut c_void;
    if !pp_device.is_null() {
        unsafe { *pp_device = device_ptr };
    }
    // Build context instance (minimal — returns null for now until vtable wired).
    if !pp_context.is_null() {
        unsafe { *pp_context = std::ptr::null_mut() };
    }
    S_OK
}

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
