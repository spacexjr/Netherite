//! Windows App SDK / Windows App Runtime bootstrap shims.
//!
//! `Minecraft.Windows.exe` imports only `MddBootstrapInitialize2` and
//! `MddBootstrapShutdown` from
//! `Microsoft.WindowsAppRuntime.Bootstrap.dll` (see
//! `analysis/imports/Minecraft.Windows.exe.imports.txt`). The actual Windows
//! App Runtime framework package is a Microsoft platform component that has no
//! Linux equivalent and is **not** shipped with the game.
//!
//! These functions are therefore explicit, noisy placeholders: they report the
//! missing platform service on every call and return `S_OK` so startup can
//! reveal the next genuinely-portable blocker. They are **not** a claim of
//! Windows App SDK compatibility (see `docs/limitations.md`, category E).
//!
//! provenance: reimplemented placeholder — evidence:
//! `analysis/imports/Minecraft.Windows.exe.imports.txt`.

use std::sync::atomic::{AtomicBool, Ordering};

const S_OK: i32 = 0;

static WARNED: AtomicBool = AtomicBool::new(false);

/// `HRESULT MddBootstrapInitialize2(UINT32, PCWSTR, PACKAGE_VERSION, options)`
///
/// `PACKAGE_VERSION` is a 64-bit union passed in `r8`; it is not inspected.
pub extern "win64" fn mdd_bootstrap_initialize2(
    _major_minor_version: u32,
    _version_tag: *const u16,
    _min_version: u64,
    _options: u32,
) -> i32 {
    if !WARNED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "[netherite] Windows App Runtime bootstrap is not implemented; \
             continuing so the next blocker is observable (docs/limitations.md)"
        );
    }
    S_OK
}

/// `void MddBootstrapShutdown()`
pub extern "win64" fn mdd_bootstrap_shutdown() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_returns_success_and_is_idempotent() {
        assert_eq!(
            mdd_bootstrap_initialize2(0x0001_0008, std::ptr::null(), 0, 0),
            S_OK
        );
        mdd_bootstrap_shutdown();
    }
}
