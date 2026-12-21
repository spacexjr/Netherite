//! Minimal XGameRuntime shim.
//!
//! `Minecraft.Windows.exe` loads `xgameruntime.dll` and resolves `QueryApiImpl`,
//! `InitializeApiImpl`, `InitializeApiImplEx`, `InitializeApiImplEx2`,
//! `XErrorReport` and `UninitializeApiImpl` from it. The DLL is a Microsoft
//! platform component not shipped with the game. We provide no-op success
//! implementations so the static XGameRuntime bootstrap (`0x14e938e54`) can
//! complete and the boot path can progress.
//!
//! provenance: reimplemented placeholder — evidence:
//! `analysis/reports/exe-runtime-cluster.c` (FUN_14e938e54, FUN_14e938dc0).

const S_OK: i32 = 0;

/// `int QueryApiImpl(void*, void*, void*)` — returns 0 (success).
pub extern "win64" fn query_api_impl(_a: usize, _b: usize, _c: usize) -> i32 {
    S_OK
}

/// `int InitializeApiImpl(uint64, uint64)` — returns 0 (success).
pub extern "win64" fn initialize_api_impl(_a: u64, _b: u64) -> i32 {
    S_OK
}

/// `int InitializeApiImplEx(uint64, uint64, uint64)` — returns 0 (success).
pub extern "win64" fn initialize_api_impl_ex(_a: u64, _b: u64, _c: u64) -> i32 {
    S_OK
}

/// `int InitializeApiImplEx2(uint64, uint64, uint64, void*)` — returns 0 (success).
pub extern "win64" fn initialize_api_impl_ex2(_a: u64, _b: u64, _c: u64, _d: usize) -> i32 {
    S_OK
}

/// `void XErrorReport(int hr, const char* msg)` — log and return.
pub extern "win64" fn x_error_report(hr: i32, msg: *const u8) {
    let text = if msg.is_null() {
        String::new()
    } else {
        // Read until NUL (best effort).
        let mut bytes = Vec::new();
        let mut p = msg;
        unsafe {
            while *p != 0 && bytes.len() < 256 {
                bytes.push(*p);
                p = p.add(1);
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    };
    eprintln!("[netherite] XErrorReport hr=0x{hr:x} msg={text}");
}

/// `void UninitializeApiImpl()` — no-op.
pub extern "win64" fn uninitialize_api_impl() {}
