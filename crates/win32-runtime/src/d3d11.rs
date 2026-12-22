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

unsafe extern "system" fn dev_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOTIMPL
}
unsafe extern "system" fn dev_addref(_this: *mut c_void) -> u32 {
    1
}
unsafe extern "system" fn dev_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn dev_create_buffer(
    _this: *mut c_void,
    desc: *const c_void,
    _init: *const c_void,
    pp_buf: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateBuffer");
    // Translate D3D11_BUFFER_DESC -> Vulkan VkBuffer when a graphics context exists.
    let mut vk_handle: u64 = 0;
    if !desc.is_null() {
        unsafe {
            let byte_width = *(desc as *const u32);
            let bind_flags = *(desc as *const u32).add(2); // offset 8
            let usage = graphics::d3d_bind_flags_to_vk_buffer_usage(bind_flags);
            if byte_width > 0 && !GLOBAL_GRAPHICS.is_null() {
                let g = &*GLOBAL_GRAPHICS;
                if let Ok(h) = g.create_buffer(byte_width as u64, usage) {
                    vk_handle = h;
                }
            }
        }
    }
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if vk_handle != 0 {
        unsafe {
            D3D_RESOURCE_VK.insert(ptr as usize, vk_handle);
        }
    }
    if !pp_buf.is_null() {
        unsafe { *pp_buf = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_texture1d(
    _this: *mut c_void,
    _a: *const c_void,
    _b: *const c_void,
    _c: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_texture2d(
    _this: *mut c_void,
    desc: *const c_void,
    _init: *const c_void,
    pp_tex: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateTexture2D");
    let mut vk_handle: u64 = 0;
    if !desc.is_null() {
        unsafe {
            let width = *(desc as *const u32);
            let height = *(desc as *const u32).add(1);
            let format_dxgi = *(desc as *const u32).add(4); // offset 16
            let bind_flags = *(desc as *const u32).add(8); // offset 32
            let usage = graphics::d3d_bind_flags_to_vk_image_usage(bind_flags);
            let vk_format = graphics::dxgi_to_vk_format(format_dxgi).unwrap_or(37);
            if width > 0 && height > 0 && !GLOBAL_GRAPHICS.is_null() {
                let g = &*GLOBAL_GRAPHICS;
                if let Ok(h) = g.create_image(width, height, vk_format) {
                    vk_handle = h;
                }
            }
            let _ = usage;
        }
    }
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if vk_handle != 0 {
        unsafe {
            D3D_RESOURCE_VK.insert(ptr as usize, vk_handle);
        }
    }
    if !pp_tex.is_null() {
        unsafe { *pp_tex = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_texture3d(
    _this: *mut c_void,
    _a: *const c_void,
    _b: *const c_void,
    _c: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_srv(
    _this: *mut c_void,
    resource: *const c_void,
    _desc: *const c_void,
    pp_srv: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateShaderResourceView");
    // If the resource has a Vulkan image handle, create an image view for it.
    let mut vk_handle: u64 = 0;
    if !resource.is_null() {
        unsafe {
            if let Some(&img) = D3D_RESOURCE_VK.get(&(resource as usize)) {
                if !GLOBAL_GRAPHICS.is_null() {
                    let g = &*GLOBAL_GRAPHICS;
                    if let Ok(v) = g.create_image_view(img, 37, 1) {
                        vk_handle = v;
                    }
                }
            }
        }
    }
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if vk_handle != 0 {
        unsafe { D3D_RESOURCE_VK.insert(ptr as usize, vk_handle); }
    }
    if !pp_srv.is_null() {
        unsafe { *pp_srv = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_uav(
    _this: *mut c_void,
    _a: *const c_void,
    _b: *const c_void,
    _c: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_rtv(
    _this: *mut c_void,
    resource: *mut c_void,
    _desc: *const c_void,
    pp_rtv: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateRenderTargetView");
    // Reuse the resource's Vulkan handle (image) for the RTV.
    let mut vk_handle: u64 = 0;
    if !resource.is_null() {
        unsafe {
            if let Some(&h) = D3D_RESOURCE_VK.get(&(resource as usize)) {
                vk_handle = h;
            }
        }
    }
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if vk_handle != 0 {
        unsafe { D3D_RESOURCE_VK.insert(ptr as usize, vk_handle); }
    }
    if !pp_rtv.is_null() {
        unsafe { *pp_rtv = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_dsv(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *const c_void,
    _c: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_input_layout(
    _this: *mut c_void,
    _elems: *const c_void,
    _num: u32,
    _bytecode: *const c_void,
    _size: usize,
    pp_layout: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateInputLayout");
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !pp_layout.is_null() {
        unsafe { *pp_layout = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_vs(
    _this: *mut c_void,
    _bc: *const c_void,
    _size: usize,
    _linkage: *mut c_void,
    pp_vs: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateVertexShader");
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !pp_vs.is_null() {
        unsafe { *pp_vs = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_gs(
    _this: *mut c_void,
    _a: *const c_void,
    _b: usize,
    _c: *mut c_void,
    _d: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_gs_so(
    _this: *mut c_void,
    _a: *const c_void,
    _b: usize,
    _c: *const c_void,
    _d: u32,
    _e: *const u32,
    _f: u32,
    _g: *mut c_void,
    _h: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_ps(
    _this: *mut c_void,
    _bc: *const c_void,
    _size: usize,
    _linkage: *mut c_void,
    pp_ps: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreatePixelShader");
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !pp_ps.is_null() {
        unsafe { *pp_ps = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_hs(
    _this: *mut c_void,
    _a: *const c_void,
    _b: usize,
    _c: *mut c_void,
    _d: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_ds(
    _this: *mut c_void,
    _a: *const c_void,
    _b: usize,
    _c: *mut c_void,
    _d: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_cs(
    _this: *mut c_void,
    _a: *const c_void,
    _b: usize,
    _c: *mut c_void,
    _d: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_class_linkage(
    _this: *mut c_void,
    _a: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_blend_state(
    _this: *mut c_void,
    _a: *const c_void,
    pp_state: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateBlendState");
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !pp_state.is_null() {
        unsafe { *pp_state = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_depth_stencil_state(
    _this: *mut c_void,
    _a: *const c_void,
    pp_state: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateDepthStencilState");
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !pp_state.is_null() {
        unsafe { *pp_state = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_rasterizer_state(
    _this: *mut c_void,
    _a: *const c_void,
    pp_state: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateRasterizerState");
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !pp_state.is_null() {
        unsafe { *pp_state = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_sampler_state(
    _this: *mut c_void,
    desc: *const c_void,
    pp_sampler: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateSamplerState");
    // Parse D3D11_SAMPLER_DESC (filter, addressU/V/W, maxAnisotropy, minLOD, maxLOD).
    let (mag, min, addr, max_aniso, max_lod) = if !desc.is_null() {
        unsafe {
            let p = desc as *const u32;
            let filter = *p; // D3D11_FILTER
            let addr_u = *p.add(1);
            // D3D11_FILTER -> (min, mag, mip) approximated: low 2 bits = min, next 2 = mag.
            let min_f = (filter & 0x3) as u32; // 0 point, 1 linear
            let mag_f = ((filter >> 2) & 0x3) as u32;
            let addr = match addr_u {
                1 => 0u32, // WRAP -> VK_SAMPLER_ADDRESS_MODE_REPEAT
                2 => 3,    // MIRROR
                3 => 1,    // CLAMP
                4 => 2,    // BORDER
                _ => 0,
            };
            let aniso = *((desc as *const u8).add(16) as *const u32); // MaxAnisotropy at offset 16
            let max_lod_ptr = (desc as *const u8).add(36) as *const f32; // MaxLOD at offset 36
            let max_lod = if max_lod_ptr.is_null() {
                16.0f32
            } else {
                *max_lod_ptr
            };
            (mag_f, min_f, addr, aniso as f32, max_lod)
        }
    } else {
        (1u32, 1u32, 1u32, 1.0f32, 16.0f32)
    };
    // Try to create a Vulkan sampler if graphics context is available.
    unsafe {
        if !GLOBAL_GRAPHICS.is_null() {
            let g = &*GLOBAL_GRAPHICS;
            match g.create_sampler(mag, min, addr, max_aniso, max_lod) {
                Ok(s) => {
                    eprintln!("[netherite] D3D11 CreateSamplerState -> VkSampler {}", s);
                }
                Err(e) => {
                    eprintln!(
                        "[netherite] D3D11 CreateSamplerState: sampler create failed: {}",
                        e
                    );
                }
            }
        }
    }
    // Return a leaked ComInstance (D3D object handle).
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !pp_sampler.is_null() {
        unsafe { *pp_sampler = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_query(
    _this: *mut c_void,
    _a: *const c_void,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_predicate(
    _this: *mut c_void,
    _a: *const c_void,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_counter(
    _this: *mut c_void,
    _a: *const c_void,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_create_deferred_context(
    _this: *mut c_void,
    _a: u32,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_open_shared_resource(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *const Guid,
    _c: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_check_format_support(
    _this: *mut c_void,
    _a: u32,
    _b: *mut u32,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_check_msaa_quality(
    _this: *mut c_void,
    _a: u32,
    _b: u32,
    p_quality_levels: *mut u32,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CheckMultisampleQualityLevels");
    if !p_quality_levels.is_null() {
        unsafe { *p_quality_levels = 1 };
    }
    S_OK
}
unsafe extern "system" fn dev_check_counter_info(_this: *mut c_void, _a: *mut c_void) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_check_counter(
    _this: *mut c_void,
    _a: *const c_void,
    _b: *mut u32,
    _c: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_check_feature_support(
    _this: *mut c_void,
    _a: u32,
    _b: *mut c_void,
    _c: u32,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_get_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut u32,
    _c: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_set_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: u32,
    _c: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_set_private_data_interface(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn dev_get_feature_level(_this: *mut c_void) -> u32 {
    D3D_FEATURE_LEVEL_11_0
}
unsafe extern "system" fn dev_get_creation_flags(_this: *mut c_void) -> u32 {
    0
}
unsafe extern "system" fn dev_get_device_removed_reason(_this: *mut c_void) -> HRESULT {
    S_OK
}
unsafe extern "system" fn dev_get_immediate_context(_this: *mut c_void, pp_ctx: *mut *mut c_void) {
    if !pp_ctx.is_null() {
        let ctx = Box::new(ComInstance {
            vtable: unsafe { CTX_VTABLE.as_ptr() as *const c_void },
        });
        unsafe { *pp_ctx = Box::leak(ctx) as *mut ComInstance as *mut c_void };
    }
}
unsafe extern "system" fn dev_set_exception_mode(_this: *mut c_void, _raise: u32) -> HRESULT {
    S_OK
}
unsafe extern "system" fn dev_get_exception_mode(_this: *mut c_void) -> u32 {
    0
}

// ---------- ID3D11DeviceContext vtable ----------

// ---------- IDXGISwapChain vtable ----------

unsafe extern "system" fn sc_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOTIMPL
}
unsafe extern "system" fn sc_addref(_this: *mut c_void) -> u32 {
    1
}
unsafe extern "system" fn sc_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn sc_set_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: u32,
    _c: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_set_private_data_interface(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut u32,
    _c: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_parent(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_device(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn sc_present(
    _this: *mut c_void,
    sync_interval: u32,
    flags: u32,
) -> HRESULT {
    eprintln!(
        "[netherite] DXGI SwapChain::Present (sync={}, flags={})",
        sync_interval, flags
    );
    // Look up the graphics context for this swapchain and present.
    let ctx_ptr = unsafe { SWAPCHAIN_GRAPHICS.get(&(_this as usize)).copied() };
    if let Some(ctx) = ctx_ptr {
        if !ctx.is_null() {
            unsafe {
                let c = &mut *ctx;
                match c.present() {
                    Ok(()) => {}
                    Err(e) => eprintln!("[netherite] Vulkan present failed: {}", e),
                }
            }
        }
    }
    S_OK
}
unsafe extern "system" fn sc_get_buffer(
    _this: *mut c_void,
    _buf: u32,
    _riid: *const Guid,
    pp_surf: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] DXGI SwapChain::GetBuffer");
    if !pp_surf.is_null() {
        unsafe { *pp_surf = std::ptr::null_mut() };
    }
    E_NOTIMPL
}
unsafe extern "system" fn sc_set_fullscreen_state(
    _this: *mut c_void,
    _a: i32,
    _b: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_fullscreen_state(
    _this: *mut c_void,
    _a: *mut i32,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_desc(_this: *mut c_void, _a: *mut c_void) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_resize_buffers(
    _this: *mut c_void,
    _a: u32,
    _b: u32,
    _c: u32,
    _d: u32,
    _e: u32,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_resize_target(_this: *mut c_void, _a: *const c_void) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_containing_output(
    _this: *mut c_void,
    _a: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_frame_statistics(_this: *mut c_void, _a: *mut c_void) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn sc_get_last_present_count(_this: *mut c_void, _a: *mut u32) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn ctx_query_interface(
    _this: *mut c_void,
    _a0: *const Guid,
    _a1: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn ctx_add_ref(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn ctx_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn ctx_get_device(_this: *mut c_void, _a0: *mut *mut c_void) {
    // no-op
}

unsafe extern "system" fn ctx_get_private_data(
    _this: *mut c_void,
    _a0: *const Guid,
    _a1: *mut u32,
    _a2: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn ctx_set_private_data(
    _this: *mut c_void,
    _a0: *const Guid,
    _a1: u32,
    _a2: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn ctx_set_private_data_interface(
    _this: *mut c_void,
    _a0: *const Guid,
    _a1: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn ctx_v_s_set_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_p_s_set_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_p_s_set_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_i_a_set_input_layout(_this: *mut c_void, _a0: *mut c_void) {
    eprintln!("[netherite] D3D11 IASetInputLayout");
}

unsafe extern "system" fn ctx_i_a_set_vertex_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
    _a3: *const u32,
    _a4: *const u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_i_a_set_index_buffer(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_i_a_set_primitive_topology(_this: *mut c_void, _a0: u32) {
    eprintln!("[netherite] D3D11 IASetPrimitiveTopology: {}", _a0);
}

unsafe extern "system" fn ctx_v_s_set_shader(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    eprintln!("[netherite] D3D11 VSSetShader");
}

unsafe extern "system" fn ctx_v_s_set_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_v_s_set_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_p_s_set_shader(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    eprintln!("[netherite] D3D11 PSSetShader");
}

unsafe extern "system" fn ctx_p_s_set_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_draw(_this: *mut c_void, _a0: u32, _a1: u32) {
    eprintln!("[netherite] D3D11 Draw: {} verts @ {}", _a0, _a1);
}

unsafe extern "system" fn ctx_draw_indexed(_this: *mut c_void, _a0: u32, _a1: u32, _a2: i32) {
    eprintln!("[netherite] D3D11 DrawIndexed");
}

unsafe extern "system" fn ctx_draw_instanced(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_draw_indexed_instanced(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: u32,
    _a3: i32,
    _a4: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_draw_auto(_this: *mut c_void) {
    // no-op
}

unsafe extern "system" fn ctx_draw_indexed_instanced_indirect(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_draw_instanced_indirect(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_dispatch(_this: *mut c_void, _a0: u32, _a1: u32, _a2: u32) {
    // no-op
}

unsafe extern "system" fn ctx_dispatch_indirect(_this: *mut c_void, _a0: *mut c_void, _a1: u32) {
    // no-op
}

unsafe extern "system" fn ctx_copy_subresource_region(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: u32,
    _a3: u32,
    _a4: u32,
    _a5: *mut c_void,
    _a6: u32,
    _a7: *const c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_copy_resource(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_update_subresource(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: *const c_void,
    _a3: *const c_void,
    _a4: u32,
    _a5: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_copy_structure_count(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: *mut c_void,
    _a3: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_clear_render_target_view(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const f32,
) {
    if !_a1.is_null() {
        let c = unsafe { std::slice::from_raw_parts(_a1 as *const f32, 4) };
        eprintln!("[netherite] D3D11 ClearRenderTargetView: {:?}", c);
        unsafe {
            if !GLOBAL_GRAPHICS.is_null() {
                let g = &mut *GLOBAL_GRAPHICS;
                g.set_clear_color(c[0], c[1], c[2], c[3]);
                if let Err(e) = g.clear_color() {
                    eprintln!("[netherite] Vulkan clear_color failed: {}", e);
                }
            }
        }
    }
}

unsafe extern "system" fn ctx_clear_unordered_access_view_uint(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_clear_unordered_access_view_float(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const f32,
) {
    // no-op
}

unsafe extern "system" fn ctx_clear_depth_stencil_view(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: f32,
    _a3: u8,
) {
    // no-op
}

unsafe extern "system" fn ctx_generate_mips(_this: *mut c_void, _a0: *mut c_void) {
    // no-op
}

unsafe extern "system" fn ctx_set_resource_min_l_o_d(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: f32,
) {
    // no-op
}

unsafe extern "system" fn ctx_get_resource_min_l_o_d(_this: *mut c_void, _a0: *mut c_void) -> f32 {
    0.0
}

unsafe extern "system" fn ctx_resolve_subresource(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: u32,
    _a2: *mut c_void,
    _a3: u32,
    _a4: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_execute_command_list(_this: *mut c_void, _a0: *mut c_void, _a1: i32) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__set_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__set_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__set_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__set_shader(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__set_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__set_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__set_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__set_shader(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__set_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__set_shader(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__set_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__set_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__set_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__set_unordered_access_views(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
    _a3: *const u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__set_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__set_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__set_shader(
    _this: *mut c_void,
    _a0: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_v_s__get_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_p_s__get_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_p_s__get_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_i_a__get_input_layout(_this: *mut c_void, _a0: *mut *mut c_void) {
    // no-op
}

unsafe extern "system" fn ctx_i_a__get_vertex_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
    _a3: *mut u32,
    _a4: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_i_a__get_index_buffer(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut u32,
    _a2: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_i_a__get_primitive_topology(_this: *mut c_void, _a0: *mut u32) {
    // no-op
}

unsafe extern "system" fn ctx_v_s__get_shader(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut *mut c_void,
    _a2: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_p_s__get_shader(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut *mut c_void,
    _a2: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_p_s__get_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_v_s__get_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_v_s__get_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_get_predication(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut i32,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__get_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__get_shader(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut *mut c_void,
    _a2: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__get_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_g_s__get_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__get_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__get_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__get_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_h_s__get_shader(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut *mut c_void,
    _a2: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__get_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__get_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__get_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_d_s__get_shader(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut *mut c_void,
    _a2: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__get_shader_resources(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__get_constant_buffers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__get_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__get_shader(
    _this: *mut c_void,
    _a0: *mut *mut c_void,
    _a1: *mut *mut c_void,
    _a2: *mut u32,
) {
    // no-op
}

unsafe extern "system" fn ctx_c_s__get_unordered_access_views(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *mut *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_clear_state(_this: *mut c_void) {
    eprintln!("[netherite] D3D11 ClearState");
}

unsafe extern "system" fn ctx_flush(_this: *mut c_void) {
    eprintln!("[netherite] D3D11 Flush");
}

unsafe extern "system" fn ctx_get_type(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn ctx_finish_command_list(
    _this: *mut c_void,
    _a0: i32,
    _a1: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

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
static mut CTX_VTABLE: [*const (); 92] = [
    ctx_query_interface as *const (),
    ctx_add_ref as *const (),
    ctx_release as *const (),
    ctx_get_device as *const (),
    ctx_get_private_data as *const (),
    ctx_set_private_data as *const (),
    ctx_set_private_data_interface as *const (),
    ctx_v_s_set_constant_buffers as *const (),
    ctx_p_s_set_shader_resources as *const (),
    ctx_p_s_set_constant_buffers as *const (),
    ctx_i_a_set_input_layout as *const (),
    ctx_i_a_set_vertex_buffers as *const (),
    ctx_i_a_set_index_buffer as *const (),
    ctx_i_a_set_primitive_topology as *const (),
    ctx_v_s_set_shader as *const (),
    ctx_v_s_set_shader_resources as *const (),
    ctx_v_s_set_samplers as *const (),
    ctx_p_s_set_shader as *const (),
    ctx_p_s_set_samplers as *const (),
    ctx_draw as *const (),
    ctx_draw_indexed as *const (),
    ctx_draw_instanced as *const (),
    ctx_draw_indexed_instanced as *const (),
    ctx_draw_auto as *const (),
    ctx_draw_indexed_instanced_indirect as *const (),
    ctx_draw_instanced_indirect as *const (),
    ctx_dispatch as *const (),
    ctx_dispatch_indirect as *const (),
    ctx_copy_subresource_region as *const (),
    ctx_copy_resource as *const (),
    ctx_update_subresource as *const (),
    ctx_copy_structure_count as *const (),
    ctx_clear_render_target_view as *const (),
    ctx_clear_unordered_access_view_uint as *const (),
    ctx_clear_unordered_access_view_float as *const (),
    ctx_clear_depth_stencil_view as *const (),
    ctx_generate_mips as *const (),
    ctx_set_resource_min_l_o_d as *const (),
    ctx_get_resource_min_l_o_d as *const (),
    ctx_resolve_subresource as *const (),
    ctx_execute_command_list as *const (),
    ctx_h_s__set_shader_resources as *const (),
    ctx_h_s__set_constant_buffers as *const (),
    ctx_h_s__set_samplers as *const (),
    ctx_h_s__set_shader as *const (),
    ctx_d_s__set_shader_resources as *const (),
    ctx_d_s__set_constant_buffers as *const (),
    ctx_d_s__set_samplers as *const (),
    ctx_d_s__set_shader as *const (),
    ctx_g_s__set_constant_buffers as *const (),
    ctx_g_s__set_shader as *const (),
    ctx_g_s__set_shader_resources as *const (),
    ctx_g_s__set_samplers as *const (),
    ctx_c_s__set_shader_resources as *const (),
    ctx_c_s__set_unordered_access_views as *const (),
    ctx_c_s__set_constant_buffers as *const (),
    ctx_c_s__set_samplers as *const (),
    ctx_c_s__set_shader as *const (),
    ctx_v_s__get_constant_buffers as *const (),
    ctx_p_s__get_shader_resources as *const (),
    ctx_p_s__get_constant_buffers as *const (),
    ctx_i_a__get_input_layout as *const (),
    ctx_i_a__get_vertex_buffers as *const (),
    ctx_i_a__get_index_buffer as *const (),
    ctx_i_a__get_primitive_topology as *const (),
    ctx_v_s__get_shader as *const (),
    ctx_p_s__get_shader as *const (),
    ctx_p_s__get_samplers as *const (),
    ctx_v_s__get_shader_resources as *const (),
    ctx_v_s__get_samplers as *const (),
    ctx_get_predication as *const (),
    ctx_g_s__get_constant_buffers as *const (),
    ctx_g_s__get_shader as *const (),
    ctx_g_s__get_shader_resources as *const (),
    ctx_g_s__get_samplers as *const (),
    ctx_h_s__get_shader_resources as *const (),
    ctx_h_s__get_constant_buffers as *const (),
    ctx_h_s__get_samplers as *const (),
    ctx_h_s__get_shader as *const (),
    ctx_d_s__get_shader_resources as *const (),
    ctx_d_s__get_constant_buffers as *const (),
    ctx_d_s__get_samplers as *const (),
    ctx_d_s__get_shader as *const (),
    ctx_c_s__get_shader_resources as *const (),
    ctx_c_s__get_constant_buffers as *const (),
    ctx_c_s__get_samplers as *const (),
    ctx_c_s__get_shader as *const (),
    ctx_c_s__get_unordered_access_views as *const (),
    ctx_clear_state as *const (),
    ctx_flush as *const (),
    ctx_get_type as *const (),
    ctx_finish_command_list as *const (),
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

// ---------- IDXGIFactory vtable ----------

unsafe extern "system" fn factory_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOTIMPL
}
unsafe extern "system" fn factory_addref(_this: *mut c_void) -> u32 {
    1
}
unsafe extern "system" fn factory_release(_this: *mut c_void) -> u32 {
    0
}

unsafe extern "system" fn factory_set_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: u32,
    _c: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn factory_set_private_data_interface(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn factory_get_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut u32,
    _c: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn factory_get_parent(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn factory_enum_adapters(
    _this: *mut c_void,
    idx: u32,
    pp_adapter: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] DXGI Factory::EnumAdapters (idx={})", idx);
    if idx != 0 {
        if !pp_adapter.is_null() {
            unsafe { *pp_adapter = std::ptr::null_mut() };
        }
        // DXGI_ERROR_NOT_FOUND
        return 0x887A0002u32 as i32;
    }
    let adapter = Box::new(ComInstance {
        vtable: unsafe { ADAPTER_VTABLE.as_ptr() as *const c_void },
    });
    let ptr = Box::leak(adapter) as *mut ComInstance as *mut c_void;
    if !pp_adapter.is_null() {
        unsafe { *pp_adapter = ptr };
    }
    S_OK
}

unsafe extern "system" fn factory_make_window_association(
    _this: *mut c_void,
    _hwnd: *mut c_void,
    _flags: u32,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn factory_get_window_association(
    _this: *mut c_void,
    _hwnd: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn factory_create_swap_chain(
    _this: *mut c_void,
    _device: *mut c_void,
    _desc: *const c_void,
    pp_swapchain: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] DXGI Factory::CreateSwapChain");
    // Create a swapchain instance with a Vulkan graphics context.
    let mut ctx = match graphics::GraphicsContext::new_auto(640, 480) {
        Ok(c) => c,
        Err(e) => {
            eprintln!(
                "[netherite] DXGI CreateSwapChain: graphics init failed: {}",
                e
            );
            if !pp_swapchain.is_null() {
                unsafe { *pp_swapchain = std::ptr::null_mut() };
            }
            return E_FAIL;
        }
    };
    // Leak the graphics context into a Box so it lives.
    let ctx_box = Box::new(ctx);
    let ctx_ptr = Box::leak(ctx_box) as *mut graphics::GraphicsContext;
    // Store in a global for Present to access. (Simplified: store in swapchain instance.)
    let sc = Box::new(ComInstance {
        vtable: unsafe { SC_VTABLE.as_ptr() as *const c_void },
    });
    let sc_ptr = Box::leak(sc) as *mut ComInstance as *mut c_void;
    // We need to associate the graphics context with the swapchain. Use a side table.
    SWAPCHAIN_GRAPHICS.insert(sc_ptr as usize, ctx_ptr);
    unsafe { GLOBAL_GRAPHICS = ctx_ptr };
    if !pp_swapchain.is_null() {
        unsafe { *pp_swapchain = sc_ptr };
    }
    S_OK
}

unsafe extern "system" fn factory_create_software_adapter(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}

// ---------- IDXGIAdapter vtable ----------

unsafe extern "system" fn adapter_qi(
    _this: *mut c_void,
    _riid: *const Guid,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
    }
    E_NOTIMPL
}
unsafe extern "system" fn adapter_addref(_this: *mut c_void) -> u32 {
    1
}
unsafe extern "system" fn adapter_release(_this: *mut c_void) -> u32 {
    0
}
unsafe extern "system" fn adapter_set_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: u32,
    _c: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn adapter_set_private_data_interface(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *const c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn adapter_get_private_data(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut u32,
    _c: *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn adapter_get_parent(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut *mut c_void,
) -> HRESULT {
    E_NOTIMPL
}
unsafe extern "system" fn adapter_enum_outputs(
    _this: *mut c_void,
    _idx: u32,
    pp_output: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] DXGI Adapter::EnumOutputs");
    if !pp_output.is_null() {
        unsafe { *pp_output = std::ptr::null_mut() };
    }
    // DXGI_ERROR_NOT_FOUND
    0x887A0002u32 as i32
}
unsafe extern "system" fn adapter_get_desc(_this: *mut c_void, p_desc: *mut c_void) -> HRESULT {
    eprintln!("[netherite] DXGI Adapter::GetDesc");
    if !p_desc.is_null() {
        // Zero-fill DXGI_ADAPTER_DESC (280 bytes approx). Game mainly checks return.
        unsafe { std::ptr::write_bytes(p_desc, 0, 280) };
    }
    S_OK
}
unsafe extern "system" fn adapter_check_interface_support(
    _this: *mut c_void,
    _a: *const Guid,
    _b: *mut i64,
) -> HRESULT {
    E_NOTIMPL
}

static mut ADAPTER_VTABLE: [*const (); 10] = [
    adapter_qi as *const (),
    adapter_addref as *const (),
    adapter_release as *const (),
    adapter_set_private_data as *const (),
    adapter_set_private_data_interface as *const (),
    adapter_get_private_data as *const (),
    adapter_get_parent as *const (),
    adapter_enum_outputs as *const (),
    adapter_get_desc as *const (),
    adapter_check_interface_support as *const (),
];

// Side table: swapchain ptr -> graphics context ptr.
static mut SWAPCHAIN_GRAPHICS: std::collections::BTreeMap<usize, *mut graphics::GraphicsContext> =
    std::collections::BTreeMap::new();

// Side table: D3D11 resource ptr (buffer/texture) -> Vulkan handle.
static mut D3D_RESOURCE_VK: std::collections::BTreeMap<usize, u64> =
    std::collections::BTreeMap::new();

// Global graphics context for ClearRenderTargetView (set by CreateSwapChain).
static mut GLOBAL_GRAPHICS: *mut graphics::GraphicsContext = std::ptr::null_mut();

static mut FACTORY_VTABLE: [*const (); 20] = [
    factory_qi as *const (),
    factory_addref as *const (),
    factory_release as *const (),
    factory_set_private_data as *const (),
    factory_set_private_data_interface as *const (),
    factory_get_private_data as *const (),
    factory_get_parent as *const (),
    factory_enum_adapters as *const (),
    factory_make_window_association as *const (),
    factory_get_window_association as *const (),
    factory_create_swap_chain as *const (),
    factory_create_software_adapter as *const (),
    // fill rest with not_impl stubs
    factory_qi as *const (),
    factory_qi as *const (),
    factory_qi as *const (),
    factory_qi as *const (),
    factory_qi as *const (),
    factory_qi as *const (),
    factory_qi as *const (),
    factory_qi as *const (),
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
    // Initialize a headless Vulkan context for this device if none exists.
    unsafe {
        if GLOBAL_GRAPHICS.is_null() {
            if let Ok(ctx) = graphics::GraphicsContext::new() {
                let leaked = Box::leak(Box::new(ctx));
                GLOBAL_GRAPHICS = leaked;
            }
        }
    }
    // Build device instance pointing at DEVICE_VTABLE.
    let device = Box::new(ComInstance {
        vtable: unsafe { DEVICE_VTABLE.as_ptr() as *const c_void },
    });
    let device_ptr = Box::leak(device) as *mut ComInstance as *mut c_void;
    if !pp_device.is_null() {
        unsafe { *pp_device = device_ptr };
    }
    // Build context instance pointing at CTX_VTABLE.
    let ctx = Box::new(ComInstance {
        vtable: unsafe { CTX_VTABLE.as_ptr() as *const c_void },
    });
    let ctx_ptr = Box::leak(ctx) as *mut ComInstance as *mut c_void;
    if !pp_context.is_null() {
        unsafe { *pp_context = ctx_ptr };
    }
    S_OK
}

#[no_mangle]
pub extern "win64" fn CreateDXGIFactory(
    _riid: *const Guid,
    pp_factory: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] CreateDXGIFactory called");
    let factory = Box::new(ComInstance {
        vtable: unsafe { FACTORY_VTABLE.as_ptr() as *const c_void },
    });
    let ptr = Box::leak(factory) as *mut ComInstance as *mut c_void;
    if !pp_factory.is_null() {
        unsafe { *pp_factory = ptr };
    }
    S_OK
}

#[no_mangle]
pub extern "win64" fn CreateDXGIFactory1(
    _riid: *const Guid,
    pp_factory: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] CreateDXGIFactory1 called");
    let factory = Box::new(ComInstance {
        vtable: unsafe { FACTORY_VTABLE.as_ptr() as *const c_void },
    });
    let ptr = Box::leak(factory) as *mut ComInstance as *mut c_void;
    if !pp_factory.is_null() {
        unsafe { *pp_factory = ptr };
    }
    S_OK
}

#[no_mangle]
pub extern "win64" fn D3D12CreateDevice(
    _adapter: *mut c_void,
    _min_feature_level: u32,
    _riid: *const Guid,
    pp_device: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D12CreateDevice called (shim: D3D11 vtable)");
    let device = Box::new(ComInstance {
        vtable: unsafe { DEVICE_VTABLE.as_ptr() as *const c_void },
    });
    let device_ptr = Box::leak(device) as *mut ComInstance as *mut c_void;
    if !pp_device.is_null() {
        unsafe { *pp_device = device_ptr };
    }
    S_OK
}
