// provenance: reimplemented — evidence: native/include/vkd3d/vkd3d_shader.h,
// native/include/vkd3d/vkd3d_types.h, libvkd3d-shader.so.1.19.0 (SteamRT4).
//
// vkd3d: minimal FFI binding to libvkd3d-shader for DXBC -> SPIR-V translation.
// Loads the shared library at runtime via dlopen. No silent success: every
// failure (missing library, missing symbol, compile error) is returned as an
// Err with a human-readable message.

use std::ffi::{c_char, c_void};

const VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO: i32 = 0; // first enum value
const VKD3D_SHADER_SOURCE_DXBC_TPF: i32 = 1; // after NONE
const VKD3D_SHADER_TARGET_SPIRV_BINARY: i32 = 1; // after NONE
const VKD3D_SHADER_LOG_NONE: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
struct Vkd3dShaderCode {
    code: *const c_void,
    size: usize,
}

#[repr(C)]
struct Vkd3dShaderCompileInfo {
    ty: i32,
    next: *const c_void,
    source: Vkd3dShaderCode,
    source_type: i32,
    target_type: i32,
    options: *const c_void,
    option_count: u32,
    log_level: i32,
    source_name: *const c_char,
}

type CompileFn = unsafe extern "C" fn(
    *const Vkd3dShaderCompileInfo,
    *mut Vkd3dShaderCode,
    *mut *mut c_char,
) -> i32;
type FreeCodeFn = unsafe extern "C" fn(*mut Vkd3dShaderCode);
type FreeMsgFn = unsafe extern "C" fn(*mut c_char);

struct Fns {
    handle: *mut c_void,
    compile: CompileFn,
    free_code: FreeCodeFn,
    free_msg: FreeMsgFn,
}

static mut FNS: Option<Fns> = None;
static mut FNS_INIT: std::sync::Once = std::sync::Once::new();

extern "C" {
    fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> i32;
}

const RTLD_NOW: i32 = 2;
const RTLD_LOCAL: i32 = 0;

fn ensure_loaded() -> Result<(), String> {
    unsafe {
        FNS_INIT.call_once(|| {
            let candidates: &[&[u8]] = &[
                b"/home/renatto/.local/share/umu/steamrt4/steamrt4_platform_4.0.20261110.268882/files/lib/x86_64-linux-gnu/libvkd3d-shader.so.1.19.0\0",
                b"libvkd3d-shader.so.1.19.0\0",
                b"libvkd3d-shader.so.1\0",
                b"libvkd3d-shader.so\0",
            ];
            for c in candidates {
                let h = dlopen(c.as_ptr() as *const c_char, RTLD_NOW | RTLD_LOCAL);
                if h.is_null() {
                    continue;
                }
                let sym_compile = dlsym(h, b"vkd3d_shader_compile\0".as_ptr() as *const c_char);
                let sym_free_code =
                    dlsym(h, b"vkd3d_shader_free_shader_code\0".as_ptr() as *const c_char);
                let sym_free_msg = dlsym(h, b"vkd3d_shader_free_messages\0".as_ptr() as *const c_char);
                if sym_compile.is_null() || sym_free_code.is_null() || sym_free_msg.is_null() {
                    dlclose(h);
                    continue;
                }
                FNS = Some(Fns {
                    handle: h,
                    compile: std::mem::transmute(sym_compile),
                    free_code: std::mem::transmute(sym_free_code),
                    free_msg: std::mem::transmute(sym_free_msg),
                });
                return;
            }
            FNS = None;
        });
    }
    if unsafe { FNS.is_some() } {
        Ok(())
    } else {
        Err("libvkd3d-shader not found or missing symbols (vkd3d_shader_compile, vkd3d_shader_free_shader_code, vkd3d_shader_free_messages)".to_string())
    }
}

/// Compile DXBC (SM4/SM5 TPF) bytecode into SPIR-V binary.
/// Returns the SPIR-V bytes on success.
pub fn compile_dxbc_to_spirv(bytecode: &[u8]) -> Result<Vec<u8>, String> {
    ensure_loaded()?;
    if bytecode.is_empty() {
        return Err("empty DXBC bytecode".to_string());
    }
    unsafe {
        let fns = FNS.as_ref().ok_or_else(|| "vkd3d not loaded".to_string())?;
        let mut info: Vkd3dShaderCompileInfo = Vkd3dShaderCompileInfo {
            ty: VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
            next: std::ptr::null(),
            source: Vkd3dShaderCode {
                code: bytecode.as_ptr() as *const c_void,
                size: bytecode.len(),
            },
            source_type: VKD3D_SHADER_SOURCE_DXBC_TPF,
            target_type: VKD3D_SHADER_TARGET_SPIRV_BINARY,
            options: std::ptr::null(),
            option_count: 0,
            log_level: VKD3D_SHADER_LOG_NONE,
            source_name: std::ptr::null(),
        };
        let mut out: Vkd3dShaderCode = Vkd3dShaderCode {
            code: std::ptr::null(),
            size: 0,
        };
        let mut messages: *mut c_char = std::ptr::null_mut();
        let rc = (fns.compile)(&info, &mut out, &mut messages);
        // Free messages regardless.
        if !messages.is_null() {
            (fns.free_msg)(messages);
        }
        if rc < 0 {
            // negative = error in vkd3d_result
            let _ = (fns.free_code)(&mut out);
            return Err(format!("vkd3d_shader_compile failed: rc={}", rc));
        }
        if out.code.is_null() || out.size == 0 {
            let _ = (fns.free_code)(&mut out);
            return Err("vkd3d_shader_compile returned empty output".to_string());
        }
        // Copy out before freeing.
        let spirv = std::slice::from_raw_parts(out.code as *const u8, out.size).to_vec();
        (fns.free_code)(&mut out);
        Ok(spirv)
    }
}

pub fn is_available() -> bool {
    ensure_loaded().is_ok()
}
