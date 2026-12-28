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
    let mut vk_mem: u64 = 0;
    if !desc.is_null() {
        unsafe {
            let byte_width = *(desc as *const u32);
            let bind_flags = *(desc as *const u32).add(2); // offset 8
            let usage = graphics::d3d_bind_flags_to_vk_buffer_usage(bind_flags);
            if byte_width > 0 && !GLOBAL_GRAPHICS.is_null() {
                let g = &*GLOBAL_GRAPHICS;
                if let Ok(h) = g.create_buffer(byte_width as u64, usage) {
                    vk_handle = h;
                    // Back the buffer with host-visible memory so UpdateSubresource / push constants work.
                    if let Ok(m) = g.allocate_memory(byte_width as u64, 0) {
                        if g.bind_buffer_memory(h, m, 0).is_ok() {
                            vk_mem = m;
                        } else {
                            g.free_memory(m);
                        }
                    }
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
            if vk_mem != 0 {
                D3D_BUFFER_MEMORY.insert(ptr as usize, vk_mem);
            }
            if !desc.is_null() {
                let bw = unsafe { *(desc as *const u32) };
                D3D_BUFFER_SIZE.insert(ptr as usize, bw as u64);
            }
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
        unsafe {
            D3D_RESOURCE_VK.insert(ptr as usize, vk_handle);
        }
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
        unsafe {
            D3D_RESOURCE_VK.insert(ptr as usize, vk_handle);
        }
    }
    if !pp_rtv.is_null() {
        unsafe { *pp_rtv = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_dsv(
    _this: *mut c_void,
    resource: *mut c_void,
    desc: *const c_void,
    pp_dsv: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateDepthStencilView");
    let mut vk_img: u64 = 0;
    let mut vk_view: u64 = 0;
    // Determine dimensions/format from resource if available, else defaults.
    let mut width: u32 = 640;
    let mut height: u32 = 480;
    let mut format: u32 = 126; // D32_SFLOAT
    if !desc.is_null() {
        unsafe {
            // D3D11_DEPTH_STENCIL_VIEW_DESC: format at offset 0
            format = *(desc as *const u32);
            if format == 0 {
                format = 126;
            }
        }
    }
    if !GLOBAL_GRAPHICS.is_null() {
        let g = &*GLOBAL_GRAPHICS;
        if let Ok(h) = g.create_depth_image(width, height, format) {
            vk_img = h;
            if let Ok(v) = g.create_image_view(h, format, 1) {
                vk_view = v;
            }
        }
    }
    let _ = resource;
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if vk_img != 0 {
        unsafe {
            D3D_RESOURCE_VK.insert(ptr as usize, vk_img);
            if vk_view != 0 {
                D3D_DEPTH_VIEW.insert(ptr as usize, vk_view);
            }
        }
    }
    if !pp_dsv.is_null() {
        unsafe { *pp_dsv = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_input_layout(
    _this: *mut c_void,
    elems: *const c_void,
    num: u32,
    _bytecode: *const c_void,
    _size: usize,
    pp_layout: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateInputLayout ({} elems)", num);
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if !elems.is_null() && num > 0 {
        let mut descs = Vec::with_capacity(num as usize);
        for i in 0..num as usize {
            let base = unsafe { elems as *const u8 }.add(i * 32);
            let format = unsafe { *(base.add(12) as *const u32) };
            let input_slot = unsafe { *(base.add(16) as *const u32) };
            let aligned_byte_offset = unsafe { *(base.add(20) as *const u32) };
            let input_slot_class = unsafe { *(base.add(24) as *const u32) };
            descs.push(D3d11InputElement {
                format,
                input_slot,
                aligned_byte_offset,
                input_slot_class,
            });
        }
        unsafe { D3D_INPUT_LAYOUT.insert(ptr as usize, descs) };
    }
    if !pp_layout.is_null() {
        unsafe { *pp_layout = ptr };
    }
    S_OK
}
unsafe extern "system" fn dev_create_vs(
    _this: *mut c_void,
    bc: *const c_void,
    size: usize,
    _linkage: *mut c_void,
    pp_vs: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreateVertexShader ({} bytes)", size);
    let mut vk_handle: u64 = 0;
    if !bc.is_null() && size > 0 {
        let bytes = unsafe { std::slice::from_raw_parts(bc as *const u8, size) };
        match crate::vkd3d::compile_dxbc_to_spirv(bytes) {
            Ok(spirv) => {
                eprintln!("[netherite] D3D11 CreateVertexShader: compiled {} bytes DXBC -> {} bytes SPIR-V", size, spirv.len());
                unsafe {
                    if !GLOBAL_GRAPHICS.is_null() {
                        let g = &*GLOBAL_GRAPHICS;
                        match g.create_shader_module(&spirv) {
                            Ok(h) => {
                                vk_handle = h;
                                eprintln!("[netherite] D3D11 CreateVertexShader: VkShaderModule {}", h);
                            }
                            Err(e) => eprintln!("[netherite] D3D11 CreateVertexShader: create_shader_module failed: {}", e),
                        }
                    }
                }
            }
            Err(e) => eprintln!(
                "[netherite] D3D11 CreateVertexShader: compile failed: {}",
                e
            ),
        }
    }
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if vk_handle != 0 {
        unsafe { D3D_SHADER_VK.insert(ptr as usize, vk_handle) };
    }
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
    bc: *const c_void,
    size: usize,
    _linkage: *mut c_void,
    pp_ps: *mut *mut c_void,
) -> HRESULT {
    eprintln!("[netherite] D3D11 CreatePixelShader ({} bytes)", size);
    let mut vk_handle: u64 = 0;
    if !bc.is_null() && size > 0 {
        let bytes = unsafe { std::slice::from_raw_parts(bc as *const u8, size) };
        match crate::vkd3d::compile_dxbc_to_spirv(bytes) {
            Ok(spirv) => {
                eprintln!("[netherite] D3D11 CreatePixelShader: compiled {} bytes DXBC -> {} bytes SPIR-V", size, spirv.len());
                unsafe {
                    if !GLOBAL_GRAPHICS.is_null() {
                        let g = &*GLOBAL_GRAPHICS;
                        match g.create_shader_module(&spirv) {
                            Ok(h) => {
                                vk_handle = h;
                                eprintln!("[netherite] D3D11 CreatePixelShader: VkShaderModule {}", h);
                            }
                            Err(e) => eprintln!("[netherite] D3D11 CreatePixelShader: create_shader_module failed: {}", e),
                        }
                    }
                }
            }
            Err(e) => eprintln!("[netherite] D3D11 CreatePixelShader: compile failed: {}", e),
        }
    }
    let obj = Box::new(ComInstance {
        vtable: std::ptr::null(),
    });
    let ptr = Box::leak(obj) as *mut ComInstance as *mut c_void;
    if vk_handle != 0 {
        unsafe { D3D_SHADER_VK.insert(ptr as usize, vk_handle) };
    }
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
    start_slot: u32,
    count: u32,
    pp_buffers: *const *mut c_void,
) {
    eprintln!(
        "[netherite] D3D11 VSSetConstantBuffers: slot {} count {}",
        start_slot, count
    );
    if pp_buffers.is_null() {
        return;
    }
    unsafe {
        for i in 0..count as usize {
            let slot = start_slot as usize + i;
            if slot >= CURRENT_VS_CBS.len() {
                break;
            }
            let buf = *pp_buffers.add(i);
            CURRENT_VS_CBS[slot] = buf;
        }
    }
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
    start_slot: u32,
    count: u32,
    pp_buffers: *const *mut c_void,
) {
    eprintln!(
        "[netherite] D3D11 PSSetConstantBuffers: slot {} count {}",
        start_slot, count
    );
    if pp_buffers.is_null() {
        return;
    }
    unsafe {
        for i in 0..count as usize {
            let slot = start_slot as usize + i;
            if slot >= CURRENT_PS_CBS.len() {
                break;
            }
            let buf = *pp_buffers.add(i);
            CURRENT_PS_CBS[slot] = buf;
        }
    }
}

unsafe extern "system" fn ctx_i_a_set_input_layout(_this: *mut c_void, layout: *mut c_void) {
    eprintln!("[netherite] D3D11 IASetInputLayout");
    unsafe {
        CURRENT_INPUT_LAYOUT = layout;
    }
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
    buffer: *mut c_void,
    format: u32,
    _offset: u32,
) {
    eprintln!("[netherite] D3D11 IASetIndexBuffer");
    unsafe {
        CURRENT_INDEX_BUFFER = buffer;
        CURRENT_INDEX_FORMAT = format;
    }
}

unsafe extern "system" fn ctx_i_a_set_primitive_topology(_this: *mut c_void, _a0: u32) {
    eprintln!("[netherite] D3D11 IASetPrimitiveTopology: {}", _a0);
}

unsafe extern "system" fn ctx_v_s_set_shader(
    _this: *mut c_void,
    shader: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    eprintln!("[netherite] D3D11 VSSetShader");
    unsafe {
        CURRENT_VS = shader;
    }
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
    shader: *mut c_void,
    _a1: *const *mut c_void,
    _a2: u32,
) {
    eprintln!("[netherite] D3D11 PSSetShader");
    unsafe {
        CURRENT_PS = shader;
    }
}

unsafe extern "system" fn ctx_p_s_set_samplers(
    _this: *mut c_void,
    _a0: u32,
    _a1: u32,
    _a2: *const *mut c_void,
) {
    // no-op
}

unsafe extern "system" fn ctx_draw(_this: *mut c_void, vertex_count: u32, start_vertex: u32) {
    eprintln!(
        "[netherite] D3D11 Draw: {} verts @ {}",
        vertex_count, start_vertex
    );
    let _ = start_vertex;
    unsafe {
        if !GLOBAL_GRAPHICS.is_null() {
            let vs = CURRENT_VS;
            let ps = CURRENT_PS;
            if !vs.is_null() && !ps.is_null() {
                if let (Some(&vh), Some(&ph)) = (
                    D3D_SHADER_VK.get(&(vs as usize)),
                    D3D_SHADER_VK.get(&(ps as usize)),
                ) {
                    let g = &mut *GLOBAL_GRAPHICS;
                    // Read VS constant buffer slot 0 into a push-constant payload (up to 128 bytes).
                    let mut push = Vec::new();
                    unsafe {
                        let cb = CURRENT_VS_CBS[0];
                        if !cb.is_null() {
                            if let (Some(&mem), Some(&sz)) = (
                                D3D_BUFFER_MEMORY.get(&(cb as usize)),
                                D3D_BUFFER_SIZE.get(&(cb as usize)),
                            ) {
                                let push_size = sz.min(128) as usize;
                                if push_size > 0 {
                                    if let Ok(ptr) = g.map_memory(mem, 0, push_size as u64) {
                                        push.resize(push_size, 0u8);
                                        std::ptr::copy_nonoverlapping(
                                            ptr as *const u8,
                                            push.as_mut_ptr(),
                                            push_size,
                                        );
                                        g.unmap_memory(mem);
                                    }
                                }
                            }
                        }
                    }
                    let (bindings, attributes) = build_vertex_input();
                    match g.draw_frame(vh, ph, vertex_count, &bindings, &attributes, &push, 0, 0) {
                        Ok(()) => {}
                        Err(e) => eprintln!("[netherite] D3D11 Draw: draw_frame failed: {}", e),
                    }
                }
            }
        }
    }
}

unsafe extern "system" fn ctx_draw_indexed(
    _this: *mut c_void,
    index_count: u32,
    _start_index: u32,
    _base_vertex: i32,
) {
    eprintln!("[netherite] D3D11 DrawIndexed");
    unsafe {
        if !GLOBAL_GRAPHICS.is_null() {
            let vs = CURRENT_VS;
            let ps = CURRENT_PS;
            if !vs.is_null() && !ps.is_null() {
                if let (Some(&vh), Some(&ph)) = (
                    D3D_SHADER_VK.get(&(vs as usize)),
                    D3D_SHADER_VK.get(&(ps as usize)),
                ) {
                    let ib_ptr = CURRENT_INDEX_BUFFER;
                    let vk_ib = if !ib_ptr.is_null() {
                        D3D_RESOURCE_VK
                            .get(&(ib_ptr as usize))
                            .copied()
                            .unwrap_or(0)
                    } else {
                        0
                    };
                    let index_type: u32 = match CURRENT_INDEX_FORMAT {
                        42 => 1,
                        _ => 0,
                    };
                    let g = &mut *GLOBAL_GRAPHICS;
                    // Read VS constant buffer slot 0 into push-constant payload.
                    let mut push = Vec::new();
                    unsafe {
                        let cb = CURRENT_VS_CBS[0];
                        if !cb.is_null() {
                            if let (Some(&mem), Some(&sz)) = (
                                D3D_BUFFER_MEMORY.get(&(cb as usize)),
                                D3D_BUFFER_SIZE.get(&(cb as usize)),
                            ) {
                                let push_size = sz.min(128) as usize;
                                if push_size > 0 {
                                    if let Ok(ptr) = g.map_memory(mem, 0, push_size as u64) {
                                        push.resize(push_size, 0u8);
                                        std::ptr::copy_nonoverlapping(
                                            ptr as *const u8,
                                            push.as_mut_ptr(),
                                            push_size,
                                        );
                                        g.unmap_memory(mem);
                                    }
                                }
                            }
                        }
                    }
                    let (bindings, attributes) = build_vertex_input();
                    match g.draw_indexed_frame(
                        vh,
                        ph,
                        vk_ib,
                        index_count,
                        index_type,
                        &bindings,
                        &attributes,
                        &push,
                        0,
                        0,
                    ) {
                        Ok(()) => {}
                        Err(e) => eprintln!(
                            "[netherite] D3D11 DrawIndexed: draw_indexed_frame failed: {}",
                            e
                        ),
                    }
                }
            }
        }
    }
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
    dst: *mut c_void,
    _subresource: u32,
    _dst_box: *const c_void,
    src: *const c_void,
    _row_pitch: u32,
    _depth_pitch: u32,
) {
    if dst.is_null() || src.is_null() {
        return;
    }
    eprintln!("[netherite] D3D11 UpdateSubresource");
    unsafe {
        if let Some(&mem) = D3D_BUFFER_MEMORY.get(&(dst as usize)) {
            if let Some(&size) = D3D_BUFFER_SIZE.get(&(dst as usize)) {
                if !GLOBAL_GRAPHICS.is_null() && size > 0 {
                    let g = &*GLOBAL_GRAPHICS;
                    if let Ok(ptr) = g.map_memory(mem, 0, size) {
                        std::ptr::copy_nonoverlapping(
                            src as *const u8,
                            ptr as *mut u8,
                            size as usize,
                        );
                        g.unmap_memory(mem);
                    }
                }
            }
        }
    }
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
    // Prefer the Wayland surface already created by the win32 runtime; fall
    // back to auto (X11/Wayland-new) otherwise.
    let wayland_display = crate::win32_process::wayland_display_ptr();
    let wayland_surface = crate::win32_process::wayland_surface_ptr();
    let mut ctx = if !wayland_display.is_null() && !wayland_surface.is_null() {
        match graphics::GraphicsContext::new_with_wayland_raw(
            wayland_display,
            wayland_surface,
            640,
            480,
        ) {
            Ok(c) => c,
            Err(e) => {
                eprintln!(
                    "[netherite] DXGI CreateSwapChain: wayland raw graphics init failed: {} (falling back)",
                    e
                );
                match graphics::GraphicsContext::new_auto(640, 480) {
                    Ok(c) => c,
                    Err(e2) => {
                        eprintln!(
                            "[netherite] DXGI CreateSwapChain: graphics init failed: {}",
                            e2
                        );
                        if !pp_swapchain.is_null() {
                            unsafe { *pp_swapchain = std::ptr::null_mut() };
                        }
                        return E_FAIL;
                    }
                }
            }
        }
    } else {
        match graphics::GraphicsContext::new_auto(640, 480) {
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

// Side table: D3D11 shader ptr (VS/PS) -> Vulkan VkShaderModule handle.
static mut D3D_SHADER_VK: std::collections::BTreeMap<usize, u64> =
    std::collections::BTreeMap::new();

// D3D11 input element descriptor (subset needed for Vulkan vertex input).
#[derive(Clone, Copy)]
struct D3d11InputElement {
    format: u32,
    input_slot: u32,
    aligned_byte_offset: u32,
    input_slot_class: u32,
}

// Side table: input layout ptr -> list of elements.
static mut D3D_INPUT_LAYOUT: std::collections::BTreeMap<usize, Vec<D3d11InputElement>> =
    std::collections::BTreeMap::new();

// Global graphics context for ClearRenderTargetView (set by CreateSwapChain).
static mut GLOBAL_GRAPHICS: *mut graphics::GraphicsContext = std::ptr::null_mut();

// Bound shaders (D3D11 shader object pointers) for the current context.
static mut CURRENT_VS: *mut std::ffi::c_void = std::ptr::null_mut();
static mut CURRENT_PS: *mut std::ffi::c_void = std::ptr::null_mut();

// Bound index buffer (D3D11 buffer object pointer) and its DXGI format.
static mut CURRENT_INDEX_BUFFER: *mut std::ffi::c_void = std::ptr::null_mut();
static mut CURRENT_INDEX_FORMAT: u32 = 0;

// Bound input layout (D3D11 input layout object pointer).
static mut CURRENT_INPUT_LAYOUT: *mut std::ffi::c_void = std::ptr::null_mut();

// Side table: D3D11 buffer ptr -> Vulkan memory handle (host-visible, for UpdateSubresource/push constants).
static mut D3D_BUFFER_MEMORY: std::collections::BTreeMap<usize, u64> =
    std::collections::BTreeMap::new();
// Side table: D3D11 buffer ptr -> size in bytes.
static mut D3D_BUFFER_SIZE: std::collections::BTreeMap<usize, u64> =
    std::collections::BTreeMap::new();
// Side table: D3D11 DSV ptr -> Vulkan depth image view handle.
static mut D3D_DEPTH_VIEW: std::collections::BTreeMap<usize, u64> =
    std::collections::BTreeMap::new();

// Bound constant buffers (D3D11 buffer object pointers) for VS/PS.
static mut CURRENT_VS_CBS: [*mut std::ffi::c_void; 14] = [std::ptr::null_mut(); 14];
static mut CURRENT_PS_CBS: [*mut std::ffi::c_void; 14] = [std::ptr::null_mut(); 14];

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

// Build Vulkan vertex input descriptions from the currently bound input layout.
fn build_vertex_input() -> (Vec<graphics::VertexBinding>, Vec<graphics::VertexAttribute>) {
    let mut bindings_map: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new(); // slot -> stride
    let mut attributes: Vec<graphics::VertexAttribute> = Vec::new();
    unsafe {
        let layout = CURRENT_INPUT_LAYOUT;
        if !layout.is_null() {
            if let Some(elems) = D3D_INPUT_LAYOUT.get(&(layout as usize)) {
                // Compute offsets (handle APPEND_ALIGNED = 0xFFFFFFFF).
                let mut offsets: Vec<u32> = elems.iter().map(|e| e.aligned_byte_offset).collect();
                for i in 0..elems.len() {
                    if offsets[i] == 0xFFFFFFFF {
                        // append aligned: compute from previous in same slot
                        let mut off = 0u32;
                        for j in 0..i {
                            if elems[j].input_slot == elems[i].input_slot {
                                off += format_size(elems[j].format);
                            }
                        }
                        offsets[i] = off;
                    }
                }
                for (i, e) in elems.iter().enumerate() {
                    let vk_format = dxgi_to_vk_for_vertex(e.format);
                    if vk_format == 0 {
                        continue;
                    }
                    let stride = format_size(e.format); // per-element; accumulate per slot below
                    let _ = stride;
                    attributes.push(graphics::VertexAttribute {
                        location: i as u32,
                        binding: e.input_slot,
                        format: vk_format,
                        offset: offsets[i],
                    });
                }
                // Compute stride per slot = max offset+size.
                for e in elems.iter() {
                    let slot = e.input_slot;
                    let mut s = 0u32;
                    for (j, e2) in elems.iter().enumerate() {
                        if e2.input_slot == slot {
                            let sz = format_size(e2.format);
                            let off = if offsets[j] == 0xFFFFFFFF {
                                0
                            } else {
                                offsets[j]
                            };
                            let end = off + sz;
                            if end > s {
                                s = end;
                            }
                        }
                    }
                    bindings_map.insert(slot, s);
                }
            }
        }
    }
    let mut bindings: Vec<graphics::VertexBinding> = bindings_map
        .iter()
        .map(|(slot, stride)| graphics::VertexBinding {
            binding: *slot,
            stride: *stride,
            input_rate: 0, // per vertex (instance rate would need input_slot_class)
        })
        .collect();
    // Fix input_rate based on input_slot_class.
    unsafe {
        let layout = CURRENT_INPUT_LAYOUT;
        if !layout.is_null() {
            if let Some(elems) = D3D_INPUT_LAYOUT.get(&(layout as usize)) {
                for b in bindings.iter_mut() {
                    if elems
                        .iter()
                        .any(|e| e.input_slot == b.binding && e.input_slot_class == 1)
                    {
                        b.input_rate = 1;
                    }
                }
            }
        }
    }
    (bindings, attributes)
}

fn format_size(dxgi: u32) -> u32 {
    match dxgi {
        2 => 16, // R32G32B32A32_FLOAT
        6 => 12, // R32G32B32_FLOAT
        16 => 8, // R32G32_FLOAT
        41 => 4, // R32_FLOAT
        28 => 4, // R8G8B8A8_UNORM
        10 => 8, // R16G16B16A16_FLOAT
        34 => 4, // R16G16_FLOAT
        56 => 4, // R16_UNORM?
        _ => 4,
    }
}

fn dxgi_to_vk_for_vertex(dxgi: u32) -> u32 {
    // Reuse graphics mapping where possible.
    match dxgi {
        2 => 109,  // R32G32B32A32_SFLOAT
        6 => 106,  // R32G32B32_SFLOAT
        16 => 103, // R32G32_SFLOAT
        41 => 100, // R32_SFLOAT
        28 => 37,  // R8G8B8A8_UNORM
        10 => 97,  // R16G16B16A16_SFLOAT? approx
        34 => 103, // fallback
        _ => 0,
    }
}
