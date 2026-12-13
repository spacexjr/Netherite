//! Minimal win32 file functions for `api-ms-win-core-file-l1-1-0`.
//! Only stubs that return success/failure values; real filesystem handling
//! can be added later without breaking the import wire.
//! provenance: reimplemented — evidence: the 21 `api-ms-win-core-file-l1-1-0`
//! imports of the target and documented Win32 file contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// `BOOL CreateDirectoryW(LPCWSTR lpPathName, LPSECURITY_ATTRIBUTES lpSecurityAttributes)`
pub extern "win64" fn create_directory_w(_path: *const u16, _security_attributes: *mut u8) -> i32 {
    1
}

/// `BOOL CreateDirectoryA(LPCSTR lpPathName, LPSECURITY_ATTRIBUTES lpSecurityAttributes)`
pub extern "win64" fn create_directory_a(_path: *const i8, _security_attributes: *mut u8) -> i32 {
    1
}

/// `BOOL DeleteFileW(LPCWSTR lpFileName)`
pub extern "win64" fn delete_file_w(_path: *const u16) -> i32 {
    1
}

/// `BOOL DeleteFileA(LPCSTR lpFileName)`
pub extern "win64" fn delete_file_a(_path: *const i8) -> i32 {
    1
}

/// `BOOL FindClose(HANDLE hFindFile)`
pub extern "win64" fn find_close(_handle: usize) -> i32 {
    1
}

/// Simplified WIN32_FIND_DATA.
#[repr(C)]
pub struct Win32FindData {
    pub dwFileAttributes: u32,
    pub cFileName: [u16; 260],
}

impl Default for Win32FindData {
    fn default() -> Self {
        Win32FindData {
            dwFileAttributes: 0,
            cFileName: [0; 260],
        }
    }
}

/// `HANDLE FindFirstFileW(LPCWSTR lpFileName, LPWIN32_FIND_DATAW lpFindData)`
pub extern "win64" fn find_first_file_w(_path: *const u16, _data: *mut Win32FindData) -> usize {
    1
}

/// `BOOL FindNextFileW(HANDLE hFindFile, LPWIN32_FIND_DATAW lpFindData)`
pub extern "win64" fn find_next_file(_handle: usize, _data: *mut Win32FindData) -> i32 {
    0
}

/// `DWORD GetFileAttributesW(LPCWSTR lpFileName)`
pub extern "win64" fn get_file_attributes_w(_path: *const u16) -> i32 {
    0x80 // FILE_ATTRIBUTE_NORMAL
}

/// `BOOL GetFileAttributesExW(LPCWstr lpFileName, GET_FILE_EX_INFO_LEVELS fInfoLevelId, LPVOID lpFileInformation)`
pub extern "win64" fn get_file_attributes_ex_w(
    _path: *const u16,
    _f_info_level_id: u32,
    _lp_file_information: *mut u8,
) -> i32 {
    0
}

/// `BOOL GetDiskFreeSpaceExW(LPCWstr lpDirectoryName, PULARGE_INTEGER lpFreeBytesAvailable,`
/// `PULARGE_INTEGER lpTotalNumberOfBytes, PULARGE_INTEGER lpTotalNumberOfFreeBytes)`
pub extern "win64" fn get_disk_free_space_ex_w(
    _directory: *const u16,
    _free_bytes_available: *mut u64,
    _total_number_of_bytes: *mut u64,
    _total_number_of_free_bytes: *mut u64,
) -> i32 {
    1
}

/// `BOOL GetFileInformationByHandle(HFILE hFile, LPBY_HANDLE_FILE_INFORMATION lpFileInformation)`
pub extern "win64" fn get_file_information_by_handle(
    _hfile: usize,
    _lp_file_information: *mut u8,
) -> i32 {
    0
}

/// `BOOL GetFileSizeEx(HANDLE hFile, PLARGE_INTEGER lpFileSize)`
pub extern "win64" fn get_file_size_ex(_hfile: usize, _lp_file_size: *mut u64) -> i32 {
    0
}

/// `BOOL ReadFile(HFILE hFile, LPVOID lpBuffer, DWORD nNumberOfBytesToRead,`
/// `LPDWORD lpNumberOfBytesRead, LPOVERLAPPED lpOverlapped)`
pub extern "win64" fn read_file(
    _hfile: usize,
    _buffer: *mut u8,
    _n_number_of_bytes_to_read: u32,
    _lp_number_of_bytes_read: *mut u32,
    _lp_overlapped: *mut u8,
) -> i32 {
    0
}

/// `BOOL SetFileAttributesW(LPCWstr lpFileName, DWORD dwFileAttributes)`
pub extern "win64" fn set_file_attributes_w(_path: *const u16, _dw_file_attributes: u32) -> i32 {
    1
}

/// `BOOL SetFileTime(HANDLE hFile, const FILETIME *lpCreationTime,`
/// `const FILETIME *lpLastAccessTime, const FILETIME *lpLastWriteTime)`
pub extern "win64" fn set_file_time(
    _hfile: usize,
    _lp_creation_time: *const u8,
    _lp_last_access_time: *const u8,
    _lp_last_write_time: *const u8,
) -> i32 {
    0
}

/// `BOOL WriteFile(HFILE hFile, LPCVOID lpBuffer, DWORD nNumberOfBytesToWrite,`
/// `LPDWORD lpNumberOfBytesWritten, LPOVERLAPPED lpOverlapped)`
pub extern "win64" fn write_file(
    _hfile: usize,
    _buffer: *const u8,
    _n_number_of_bytes_to_write: u32,
    _lp_number_of_bytes_written: *mut u32,
    _lp_overlapped: *mut u8,
) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_stub_basic() {
        // All create/delete/find functions return success/stub values.
        assert_eq!(create_directory_w(std::ptr::null(), std::ptr::null()), 1);
        assert_eq!(create_directory_a(std::ptr::null(), std::ptr::null()), 1);
        assert_eq!(delete_file_w(std::ptr::null()), 1);
        assert_eq!(delete_file_a(std::ptr::null()), 1);
        assert_eq!(find_close(0), 1);
        let mut data = Win32FindData::default();
        assert_eq!(find_first_file_w(std::ptr::null(), &mut data), 1);
        assert_eq!(find_next_file(1, &mut data), 0);
        assert_eq!(get_file_attributes_w(std::ptr::null()), 0x80);
        assert_eq!(get_file_attributes_ex_w(std::ptr::null(), 0, std::ptr::null()), 0);
        assert_eq!(get_disk_free_space_ex_w(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()), 1);
        assert_eq!(get_file_information_by_handle(0, std::ptr::null()), 0);
        assert_eq!(get_file_size_ex(0, std::ptr::null_mut()), 0);
        assert_eq!(read_file(0, std::ptr::null_mut(), 0, std::ptr::null_mut(), std::ptr::null_mut()), 0);
        assert_eq!(set_file_attributes_w(std::ptr::null(), 0), 1);
        assert_eq!(set_file_time(0, std::ptr::null(), std::ptr::null(), std::ptr::null()), 0);
        assert_eq!(write_file(0, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut()), 0);
    }
}