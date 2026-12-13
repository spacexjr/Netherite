//! C runtime file-system queries imported through `api-ms-win-crt-filesystem`.
//!
//! `_wstat64` / `_stat64i32` fill the documented Windows `struct _stat*` layout
//! from the host's `stat(2)` metadata, and `_wchmod` maps the MSVC `_S_I*` bits
//! onto POSIX permission bits. Fields the host does not expose (the Windows
//! drive id) are derived from the device/inode identity.
//!
//! provenance: reimplemented — evidence: the three `api-ms-win-crt-filesystem`
//! imports of the target and the documented `_stat64` layout.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::os::unix::fs::{MetadataExt, PermissionsExt};

/// `_S_IFMT` mask and file-type values from MSVC `<sys/stat.h>`.
const IFMT: u16 = 0xF000;
const IFDIR: u16 = 0x4000;
const IFREG: u16 = 0x8000;
const IFCHR: u16 = 0x2000;
const IFBLK: u16 = 0x6000;
const IFIFO: u16 = 0x1000;
const IFLNK: u16 = 0xA000;
/// MSVC permission bits.
const IREAD: u16 = 0x0100;
const IWRITE: u16 = 0x0080;
const IEXEC: u16 = 0x0040;

/// `struct _stat64` (64-bit size and time).
#[repr(C)]
#[derive(Default)]
pub struct Stat64 {
    dev: u32,
    ino: u16,
    mode: u16,
    nlink: i16,
    uid: i16,
    gid: i16,
    rdev: u32,
    size: i64,
    atime: i64,
    mtime: i64,
    ctime: i64,
}

/// `struct _stat64i32` (32-bit size, 64-bit time).
#[repr(C)]
#[derive(Default)]
pub struct Stat64i32 {
    dev: u32,
    ino: u16,
    mode: u16,
    nlink: i16,
    uid: i16,
    gid: i16,
    rdev: u32,
    size: i32,
    atime: i64,
    mtime: i64,
    ctime: i64,
}

fn windows_mode(metadata: &std::fs::Metadata) -> u16 {
    let file_type = metadata.file_type();
    let kind = if file_type.is_dir() {
        IFDIR
    } else if file_type.is_symlink() {
        IFLNK
    } else if file_type.is_file() {
        IFREG
    } else {
        use std::os::unix::fs::FileTypeExt;
        if file_type.is_char_device() {
            IFCHR
        } else if file_type.is_block_device() {
            IFBLK
        } else if file_type.is_fifo() {
            IFIFO
        } else {
            IFREG
        }
    };
    let permissions = metadata.permissions().mode();
    let mut mode = kind;
    if permissions & 0o400 != 0 {
        mode |= IREAD;
    }
    if permissions & 0o200 != 0 {
        mode |= IWRITE;
    }
    if permissions & 0o100 != 0 {
        mode |= IEXEC;
    }
    mode
}

fn wide_to_path(pointer: *const u16) -> Option<std::path::PathBuf> {
    if pointer.is_null() {
        return None;
    }
    let mut length = 0usize;
    // SAFETY: NUL-terminated wide string by contract.
    unsafe {
        while *pointer.add(length) != 0 {
            length += 1;
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(pointer, length));
        Some(std::path::PathBuf::from(text))
    }
}

fn fill_common(
    metadata: &std::fs::Metadata,
) -> (u32, u16, u16, i16, i16, i16, u32, i64, i64, i64, i64) {
    (
        metadata.dev() as u32,
        (metadata.ino() & 0xffff) as u16,
        windows_mode(metadata),
        metadata.nlink().min(i16::MAX as u64) as i16,
        (metadata.uid() & 0x7fff) as i16,
        (metadata.gid() & 0x7fff) as i16,
        metadata.rdev() as u32,
        metadata.size() as i64,
        metadata.atime(),
        metadata.mtime(),
        metadata.ctime(),
    )
}

/// `errno_t _wstat64(const wchar_t *path, struct _stat64 *buffer)`
pub extern "win64" fn wstat64(path: *const u16, buffer: *mut Stat64) -> i32 {
    if buffer.is_null() {
        return 22;
    }
    let Some(path) = wide_to_path(path) else {
        return 22;
    };
    match std::fs::metadata(&path) {
        Ok(metadata) => {
            let (dev, ino, mode, nlink, uid, gid, rdev, size, atime, mtime, ctime) =
                fill_common(&metadata);
            // SAFETY: `buffer` is writable by contract.
            unsafe {
                *buffer = Stat64 {
                    dev,
                    ino,
                    mode,
                    nlink,
                    uid,
                    gid,
                    rdev,
                    size,
                    atime,
                    mtime,
                    ctime,
                };
            }
            0
        }
        Err(error) => error.raw_os_error().unwrap_or(2),
    }
}

/// `errno_t _stat64i32(const char *path, struct _stat64i32 *buffer)`
pub extern "win64" fn stat64i32(path: *const i8, buffer: *mut Stat64i32) -> i32 {
    if path.is_null() || buffer.is_null() {
        return 22;
    }
    // SAFETY: `path` is NUL-terminated by contract.
    let bytes = unsafe { std::ffi::CStr::from_ptr(path) }.to_bytes();
    let Ok(text) = std::str::from_utf8(bytes) else {
        return 22;
    };
    match std::fs::metadata(text) {
        Ok(metadata) => {
            let (dev, ino, mode, nlink, uid, gid, rdev, size, atime, mtime, ctime) =
                fill_common(&metadata);
            // SAFETY: `buffer` is writable by contract.
            unsafe {
                *buffer = Stat64i32 {
                    dev,
                    ino,
                    mode,
                    nlink,
                    uid,
                    gid,
                    rdev,
                    size: size as i32,
                    atime,
                    mtime,
                    ctime,
                };
            }
            0
        }
        Err(error) => error.raw_os_error().unwrap_or(2),
    }
}

/// `int _wchmod(const wchar_t *path, int mode)`
///
/// Maps the MSVC `_S_IREAD` / `_S_IWRITE` / `_S_IEXEC` bits to POSIX bits.
pub extern "win64" fn wchmod(path: *const u16, mode: i32) -> i32 {
    let Some(path) = wide_to_path(path) else {
        return 22;
    };
    let mut permissions = 0o000u32;
    if mode & i32::from(IREAD) != 0 {
        permissions |= 0o444;
    }
    if mode & i32::from(IWRITE) != 0 {
        permissions |= 0o222;
    }
    if mode & i32::from(IEXEC) != 0 {
        permissions |= 0o111;
    }
    let permissions = std::fs::Permissions::from_mode(permissions);
    match std::fs::set_permissions(&path, permissions) {
        Ok(()) => 0,
        Err(error) => error.raw_os_error().unwrap_or(2),
    }
}

// Keep the Windows field names visible to consumers of the ABI structs.
impl Stat64 {
    /// Read the Windows `st_mode` field (used by tests).
    pub fn mode_bits(&self) -> u16 {
        self.mode
    }
    /// Read the Windows `st_size` field (used by tests).
    pub fn size_bits(&self) -> i64 {
        self.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(path: &std::path::Path) -> Vec<u16> {
        let mut units: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
        units.push(0);
        units
    }

    #[test]
    fn wstat64_reports_a_regular_file() {
        let path = std::env::temp_dir().join(format!(
            "netherite-stat-{}-{}.txt",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        std::fs::write(&path, b"data").unwrap();
        let path = wide(&path);
        let mut stat = Stat64::default();
        assert_eq!(wstat64(path.as_ptr(), &mut stat), 0);
        assert_eq!(stat.mode_bits() & IFMT, IFREG);
        assert_eq!(stat.size_bits(), 4);
        assert_ne!(stat.mode_bits() & IREAD, 0);
        let _ = std::fs::remove_file(String::from_utf16_lossy(&path[..path.len() - 1]));
    }

    #[test]
    fn wstat64_reports_a_directory() {
        let path = wide(&std::env::temp_dir());
        let mut stat = Stat64::default();
        assert_eq!(wstat64(path.as_ptr(), &mut stat), 0);
        assert_eq!(stat.mode_bits() & IFMT, IFDIR);
    }

    #[test]
    fn missing_file_reports_errno() {
        let missing = wide(std::path::Path::new("/nonexistent/netherite/file"));
        let mut stat = Stat64::default();
        let result = wstat64(missing.as_ptr(), &mut stat);
        assert_ne!(result, 0);
    }
}
