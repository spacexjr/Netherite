//! Minimal `FormatMessageA`/`FormatMessageW` shims.
//!
//! Only the `FORMAT_MESSAGE_FROM_SYSTEM` path is approximated; unknown codes
//! yield a generic "error 0x..." message. This is enough for the GDK boot path
//! to log and continue.
//!
//! provenance: reimplemented — evidence: analysis/imports/Minecraft.Windows.exe.imports.txt.

const FORMAT_MESSAGE_ALLOCATE_BUFFER: u32 = 0x0000_0100;
const FORMAT_MESSAGE_FROM_SYSTEM: u32 = 0x0000_1000;
const FORMAT_MESSAGE_IGNORE_INSERTS: u32 = 0x0000_0200;

fn message_for(code: u32) -> String {
    // Best-effort: prefer Rust's OS error text, fall back to a hex code.
    let s = std::io::Error::from_raw_os_error(code as i32).to_string();
    if s.is_empty() || s == "Invalid argument" && code != 22 {
        format!("Unknown error 0x{code:08x}")
    } else {
        s
    }
}

pub extern "win64" fn format_message_a(
    flags: u32,
    _source: *const core::ffi::c_void,
    message_id: u32,
    _language_id: u32,
    buffer: *mut u8,
    size: u32,
    _arguments: *mut core::ffi::c_void,
) -> u32 {
    let msg = if flags & FORMAT_MESSAGE_FROM_SYSTEM != 0 {
        format!("{}\r\n", message_for(message_id))
    } else {
        format!("{}\r\n", message_for(message_id))
    };
    let _ = (FORMAT_MESSAGE_IGNORE_INSERTS,);
    let bytes = msg.as_bytes();
    if flags & FORMAT_MESSAGE_ALLOCATE_BUFFER != 0 && !buffer.is_null() {
        // Allocate via LocalAlloc-like heap; store pointer in *buffer.
        let n = bytes.len() + 1;
        let ptr = unsafe { libc_malloc(n) };
        if ptr.is_null() {
            return 0;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            *ptr.add(bytes.len()) = 0;
            *(buffer as *mut *mut u8) = ptr;
        }
        bytes.len() as u32
    } else if !buffer.is_null() && size > 0 {
        let buf = buffer as *mut u8;
        let cap = size as usize;
        let n = bytes.len().min(cap.saturating_sub(1));
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, n);
            *buf.add(n) = 0;
        }
        n as u32
    } else {
        bytes.len() as u32
    }
}

pub extern "win64" fn format_message_w(
    flags: u32,
    _source: *const core::ffi::c_void,
    message_id: u32,
    _language_id: u32,
    buffer: *mut u8,
    size: u32,
    _arguments: *mut core::ffi::c_void,
) -> u32 {
    let msg = format!("{}\r\n", message_for(message_id));
    let wide: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
    if flags & FORMAT_MESSAGE_ALLOCATE_BUFFER != 0 && !buffer.is_null() {
        let n = wide.len();
        let ptr = unsafe { libc_malloc(n * 2) } as *mut u16;
        if ptr.is_null() {
            return 0;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, n);
            *(buffer as *mut *mut u16) = ptr;
        }
        (wide.len() - 1) as u32
    } else if !buffer.is_null() && size > 0 {
        let buf = buffer as *mut u16;
        let cap = size as usize;
        let n = (wide.len() - 1).min(cap.saturating_sub(1));
        unsafe {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), buf, n);
            *buf.add(n) = 0;
        }
        n as u32
    } else {
        (wide.len() - 1) as u32
    }
}

// Minimal allocator shim using libc malloc (available on Linux).
unsafe fn libc_malloc(size: usize) -> *mut u8 {
    // Use the process heap? Simpler: libc::malloc. But libc crate may not be dep.
    // Use std's global allocator via alloc.
    use std::alloc::{alloc, Layout};
    let layout = match Layout::from_size_align(size.max(1), 8) {
        Ok(l) => l,
        Err(_) => return std::ptr::null_mut(),
    };
    unsafe { alloc(layout) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_nonzero() {
        let mut buf: *mut u8 = std::ptr::null_mut();
        let r = format_message_a(
            0x1000,
            std::ptr::null(),
            5,
            0,
            &mut buf as *mut _ as *mut u8,
            0,
            std::ptr::null_mut(),
        );
        assert!(r > 0);
    }
}
