//! Minimal COM apartment state.
//!
//! `Minecraft.Windows.exe` imports only `CoInitializeEx` from
//! `api-ms-win-core-com-l1-1-0` (no `CoCreateInstance`, `CoUninitialize`, …),
//! so the apartment tracking needed for the startup path is small. The
//! per-thread state follows the documented `CoInitializeEx` contract:
//! first call returns `S_OK`, a repeat with the same mode returns `S_FALSE`,
//! and a conflicting mode returns `RPC_E_CHANGED_MODE`. No COM object model or
//! class factories are provided.
//!
//! provenance: reimplemented — evidence:
//! `analysis/imports/Minecraft.Windows.exe.imports.txt`.

use std::cell::Cell;

const S_OK: i32 = 0;
const S_FALSE: i32 = 1;
const RPC_E_CHANGED_MODE: i32 = 0x8001_0106u32 as i32;
const UNINITIALIZED: i32 = -1;

thread_local! {
    static APARTMENT: Cell<i32> = const { Cell::new(UNINITIALIZED) };
}

/// `HRESULT CoInitializeEx(LPVOID pvReserved, DWORD dwCoInit)`
pub extern "win64" fn co_initialize_ex(_reserved: usize, co_init: u32) -> i32 {
    APARTMENT.with(|apartment| {
        let current = apartment.get();
        if current == UNINITIALIZED {
            apartment.set(co_init as i32);
            S_OK
        } else if current as u32 == co_init {
            S_FALSE
        } else {
            RPC_E_CHANGED_MODE
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apartment_contract() {
        // `COINIT_APARTMENTTHREADED = 0x2`, `COINIT_MULTITHREADED = 0x0`.
        // Run on a dedicated thread so the thread-local starts uninitialised.
        std::thread::spawn(|| {
            assert_eq!(co_initialize_ex(0, 0x2), S_OK);
            assert_eq!(co_initialize_ex(0, 0x2), S_FALSE);
            assert_eq!(co_initialize_ex(0, 0x0), RPC_E_CHANGED_MODE);
        })
        .join()
        .unwrap();
    }
}
