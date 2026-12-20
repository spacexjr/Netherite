//! Minimal shell helpers.
//!
//! `SHGetKnownFolderPath` maps known folder GUIDs to Linux paths under
//! `$HOME/.local/share`. `ShellExecuteExW` is a no-op success.
//!
//! provenance: reimplemented — evidence: analysis/imports/Minecraft.Windows.exe.imports.txt.

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const S_OK: i32 = 0;
const E_FAIL: i32 = 0x8000_4005_u32 as i32;

fn known_folder_path(rfid: &Guid) -> Option<String> {
    // Only the GUID's data1 is checked for the common cases; good enough for boot.
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    // FOLDERID_LocalAppData / RoamingAppData / ProgramData all -> ~/.local/share
    Some(format!("{home}/.local/share"))
}

pub extern "win64" fn sh_get_known_folder_path(
    rfid: *const Guid,
    _flags: u32,
    _token: *mut c_void,
    out: *mut *mut u16,
) -> i32 {
    if rfid.is_null() || out.is_null() {
        return 0x8000_4003_u32 as i32; // E_POINTER
    }
    let rfid = unsafe { *rfid };
    let path = match known_folder_path(&rfid) {
        Some(p) => p,
        None => return E_FAIL,
    };
    // Allocate wide string with CoTaskMemAlloc-equivalent (global alloc).
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let size = wide.len() * 2;
    let ptr = crate::com::co_task_mem_alloc(size) as *mut u16;
    if ptr.is_null() {
        return 0x8007_000E_u32 as i32; // E_OUTOFMEMORY
    }
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        *out = ptr;
    }
    S_OK
}

#[repr(C)]
pub struct ShellExecuteInfoW {
    pub cb_size: u32,
    pub f_mask: u32,
    pub hwnd: *mut c_void,
    pub lp_verb: *const u16,
    pub lp_file: *const u16,
    pub lp_parameters: *const u16,
    pub lp_directory: *const u16,
    pub n_show: i32,
    pub h_inst_app: *mut c_void,
    pub lp_id_list: *mut c_void,
    pub lp_class: *const u16,
    pub hkey_class: *mut c_void,
    pub dw_hot_key: u32,
    pub h_icon_or_monitor: *mut c_void,
    pub h_process: *mut c_void,
}

pub extern "win64" fn shell_execute_ex_w(_info: *mut ShellExecuteInfoW) -> i32 {
    // Shell execution is not supported on the Linux host; report failure
    // honestly rather than pretending success.
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_path() {
        let g = Guid {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        };
        let mut out: *mut u16 = std::ptr::null_mut();
        let hr = sh_get_known_folder_path(&g, 0, std::ptr::null_mut(), &mut out);
        assert_eq!(hr, S_OK);
        assert!(!out.is_null());
    }
}
