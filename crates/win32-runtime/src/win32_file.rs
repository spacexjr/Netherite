//! Minimal win32 file functions for `api-ms-win-core-file-l1-1-0`.
//! Only stubs that return success/failure values; real filesystem handling
//! can be added later without breaking the import wire.
//! provenance: reimplemented — evidence: the 21 `api-ms-win-core-file-l1-1-0`
//! imports of the target and documented Win32 file contracts.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

fn wide_to_string(path: *const u16) -> Option<String> {
    if path.is_null() {
        return None;
    }
    let mut len = 0usize;
    unsafe {
        while *path.add(len) != 0 {
            len += 1;
            if len > 32768 {
                return None;
            }
        }
    }
    let slice = unsafe { std::slice::from_raw_parts(path, len) };
    let s = String::from_utf16(slice).ok()?;
    // Windows paths use backslashes; Linux uses forward slashes. Normalize
    // so that relative/absolute Windows paths resolve on the Linux host.
    // provenance: reimplemented — evidence: CreateFileW path handling.
    Some(s.replace('\\', "/"))
}

fn ansi_to_string(path: *const i8) -> Option<String> {
    if path.is_null() {
        return None;
    }
    let mut len = 0usize;
    unsafe {
        while *path.add(len) != 0 {
            len += 1;
            if len > 32768 {
                return None;
            }
        }
    }
    let slice = unsafe { std::slice::from_raw_parts(path as *const u8, len) };
    let s = String::from_utf8(slice.to_vec()).ok()?;
    // Normalize Windows backslashes to Linux forward slashes.
    Some(s.replace('\\', "/"))
}

/// `BOOL CreateDirectoryW(LPCWSTR lpPathName, LPSECURITY_ATTRIBUTES lpSecurityAttributes)`
pub extern "win64" fn create_directory_w(path: *const u16, _security_attributes: *mut u8) -> i32 {
    let Some(s) = wide_to_string(path) else {
        return 0;
    };
    match std::fs::create_dir(&s) {
        Ok(()) => 1,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => 1,
        Err(_) => 0,
    }
}

/// `BOOL CreateDirectoryA(LPCSTR lpPathName, LPSECURITY_ATTRIBUTES lpSecurityAttributes)`
pub extern "win64" fn create_directory_a(path: *const i8, _security_attributes: *mut u8) -> i32 {
    let Some(s) = ansi_to_string(path) else {
        return 0;
    };
    match std::fs::create_dir(&s) {
        Ok(()) => 1,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => 1,
        Err(_) => 0,
    }
}

/// `BOOL DeleteFileW(LPCWSTR lpFileName)`
pub extern "win64" fn delete_file_w(path: *const u16) -> i32 {
    let Some(s) = wide_to_string(path) else {
        return 0;
    };
    match std::fs::remove_file(&s) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

/// `BOOL DeleteFileA(LPCSTR lpFileName)`
pub extern "win64" fn delete_file_a(path: *const i8) -> i32 {
    let Some(s) = ansi_to_string(path) else {
        return 0;
    };
    match std::fs::remove_file(&s) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

/// `BOOL FindClose(HANDLE hFindFile)`
/// `BOOL CloseHandle(HANDLE hObject)` — closes a real file handle.
pub extern "win64" fn close_handle(handle: usize) -> i32 {
    let mut guard = FILE_HANDLES.lock().unwrap();
    if guard.remove(&handle).is_some() {
        1
    } else {
        // Not a tracked file handle; accept (mirrors Windows leniency for
        // pseudo-handles).
        1
    }
}

pub extern "win64" fn find_close(handle: usize) -> i32 {
    let mut guard = FIND_HANDLES.lock().unwrap();
    if let Some(map) = guard.as_mut() {
        map.remove(&handle);
    }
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

use std::sync::Mutex;

static FIND_HANDLES: Mutex<Option<std::collections::HashMap<usize, std::fs::ReadDir>>> =
    Mutex::new(None);
static FIND_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

fn fill_find_data(data: *mut Win32FindData, entry: &std::fs::DirEntry) {
    if data.is_null() {
        return;
    }
    let name = entry.file_name();
    let name_str = name.to_string_lossy();
    let mut wide: Vec<u16> = name_str.encode_utf16().collect();
    wide.push(0);
    let attrs = if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    unsafe {
        (*data).dwFileAttributes = attrs;
        (*data).cFileName = [0; 260];
        for (i, c) in wide.iter().enumerate() {
            if i < 260 {
                (*data).cFileName[i] = *c;
            }
        }
    }
}

/// `HANDLE FindFirstFileW(LPCWSTR lpFileName, LPWIN32_FIND_DATAW lpFindData)`
pub extern "win64" fn find_first_file_w(path: *const u16, data: *mut Win32FindData) -> usize {
    let Some(s) = wide_to_string(path) else {
        return 0; // INVALID_HANDLE_VALUE
    };
    // Strip trailing wildcard (e.g. "*.*") to get the directory.
    let dir = if let Some(idx) = s.rfind('\\') {
        &s[..=idx]
    } else if let Some(idx) = s.rfind('/') {
        &s[..=idx]
    } else {
        "."
    };
    let dir = if dir.is_empty() { "." } else { dir };
    let Ok(rd) = std::fs::read_dir(dir) else {
        return 0;
    };
    let handle = FIND_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    {
        let mut guard = FIND_HANDLES.lock().unwrap();
        let map = guard.get_or_insert_with(std::collections::HashMap::new);
        map.insert(handle, rd);
    }
    // Advance to first entry.
    let mut map_guard = FIND_HANDLES.lock().unwrap();
    if let Some(map) = map_guard.as_mut() {
        if let Some(rd) = map.get_mut(&handle) {
            if let Some(Ok(entry)) = rd.next() {
                fill_find_data(data, &entry);
            } else {
                // No entries; close and return invalid.
                map.remove(&handle);
                return 0;
            }
        }
    }
    handle
}

/// `BOOL FindNextFileW(HANDLE hFindFile, LPWIN32_FIND_DATAW lpFindData)`
pub extern "win64" fn find_next_file(handle: usize, data: *mut Win32FindData) -> i32 {
    let mut guard = FIND_HANDLES.lock().unwrap();
    let map = match guard.as_mut() {
        Some(m) => m,
        None => return 0,
    };
    let rd = match map.get_mut(&handle) {
        Some(r) => r,
        None => return 0,
    };
    match rd.next() {
        Some(Ok(entry)) => {
            fill_find_data(data, &entry);
            1
        }
        _ => 0,
    }
}

const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
const INVALID_FILE_ATTRIBUTES: i32 = -1;

/// `DWORD GetFileAttributesW(LPCWSTR lpFileName)`
pub extern "win64" fn get_file_attributes_w(path: *const u16) -> i32 {
    let Some(s) = wide_to_string(path) else {
        return INVALID_FILE_ATTRIBUTES;
    };
    match std::fs::metadata(&s) {
        Ok(m) => {
            if m.is_dir() {
                FILE_ATTRIBUTE_DIRECTORY as i32
            } else {
                FILE_ATTRIBUTE_NORMAL as i32
            }
        }
        Err(_) => INVALID_FILE_ATTRIBUTES,
    }
}

/// `WIN32_FILE_ATTRIBUTE_DATA` (24 bytes on x64).
#[repr(C)]
pub struct Win32FileAttributeData {
    pub dwFileAttributes: u32,
    pub ftCreationTime: u64,
    pub ftLastAccessTime: u64,
    pub ftLastWriteTime: u64,
    pub nFileSizeHigh: u32,
    pub nFileSizeLow: u32,
}

/// `BOOL GetFileAttributesExW(LPCWstr lpFileName, GET_FILE_EX_INFO_LEVELS fInfoLevelId, LPVOID lpFileInformation)`
pub extern "win64" fn get_file_attributes_ex_w(
    path: *const u16,
    _f_info_level_id: u32,
    lp_file_information: *mut u8,
) -> i32 {
    if lp_file_information.is_null() {
        return 0;
    }
    let Some(s) = wide_to_string(path) else {
        return 0;
    };
    let Ok(m) = std::fs::metadata(&s) else {
        return 0;
    };
    let attrs = if m.is_dir() {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    let size = m.len();
    let ft = (m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0));
    // Convert Unix nanos to Windows FILETIME (100ns since 1601). Approximate.
    let filetime = ft / 100 + 116444736000000000u64;
    unsafe {
        let out = lp_file_information as *mut Win32FileAttributeData;
        (*out).dwFileAttributes = attrs;
        (*out).ftCreationTime = filetime;
        (*out).ftLastAccessTime = filetime;
        (*out).ftLastWriteTime = filetime;
        (*out).nFileSizeHigh = (size >> 32) as u32;
        (*out).nFileSizeLow = size as u32;
    }
    1
}

/// `BOOL GetDiskFreeSpaceExW(LPCWstr lpDirectoryName, PULARGE_INTEGER lpFreeBytesAvailable,`
/// `PULARGE_INTEGER lpTotalNumberOfBytes, PULARGE_INTEGER lpTotalNumberOfFreeBytes)`
#[repr(C)]
struct LinuxStatFs {
    f_type: u64,
    f_bsize: u64,
    f_blocks: u64,
    f_bfree: u64,
    f_bavail: u64,
    f_files: u64,
    f_ffree: u64,
    f_fsid: [u32; 2],
    f_namelen: u64,
    f_frsize: u64,
    f_flags: u64,
    f_spare: [u64; 4],
}

fn path_to_cstr_wide(path: *const u16) -> Option<Vec<u8>> {
    if path.is_null() {
        return None;
    }
    let mut len = 0usize;
    unsafe {
        while *path.add(len) != 0 {
            len += 1;
        }
    }
    let wide = unsafe { std::slice::from_raw_parts(path, len) };
    let s = String::from_utf16_lossy(wide);
    let mut bytes = s.into_bytes();
    bytes.push(0);
    Some(bytes)
}

fn statfs_for(path: *const u16) -> Option<LinuxStatFs> {
    let bytes = path_to_cstr_wide(path)?;
    let mut buf = LinuxStatFs {
        f_type: 0,
        f_bsize: 0,
        f_blocks: 0,
        f_bfree: 0,
        f_bavail: 0,
        f_files: 0,
        f_ffree: 0,
        f_fsid: [0; 2],
        f_namelen: 0,
        f_frsize: 0,
        f_flags: 0,
        f_spare: [0; 4],
    };
    // SYS_statfs = 137 on x86_64.
    let rc: isize;
    unsafe {
        core::arch::asm!(
            "syscall",
            inlateout("rax") 137usize => rc,
            in("rdi") bytes.as_ptr(),
            in("rsi") &mut buf as *mut LinuxStatFs,
            lateout("rcx") _,
            lateout("r11") _,
        );
    }
    if rc != 0 {
        return None;
    }
    Some(buf)
}

pub extern "win64" fn get_disk_free_space_ex_w(
    directory: *const u16,
    free_bytes_available: *mut u64,
    total_number_of_bytes: *mut u64,
    total_number_of_free_bytes: *mut u64,
) -> i32 {
    let Some(st) = statfs_for(directory) else {
        return 0;
    };
    let cluster = if st.f_bsize == 0 { 1 } else { st.f_bsize };
    let total = st.f_blocks.saturating_mul(cluster);
    let free = st.f_bfree.saturating_mul(cluster);
    let avail = st.f_bavail.saturating_mul(cluster);
    unsafe {
        if !free_bytes_available.is_null() {
            *free_bytes_available = avail;
        }
        if !total_number_of_bytes.is_null() {
            *total_number_of_bytes = total;
        }
        if !total_number_of_free_bytes.is_null() {
            *total_number_of_free_bytes = free;
        }
    }
    1
}

/// `BOOL GetDiskFreeSpaceW(LPCWSTR lpRootPathName, LPDWORD lpSectorsPerCluster,
/// LPDWORD lpBytesPerSector, LPDWORD lpNumberOfFreeClusters,
/// LPDWORD lpTotalNumberOfClusters)`
pub extern "win64" fn get_disk_free_space_w(
    root_path: *const u16,
    sectors_per_cluster: *mut u32,
    bytes_per_sector: *mut u32,
    number_of_free_clusters: *mut u32,
    total_number_of_clusters: *mut u32,
) -> i32 {
    let Some(st) = statfs_for(root_path) else {
        return 0;
    };
    // Use 512-byte sectors and derive clusters from the filesystem block size.
    const BYTES_PER_SECTOR: u32 = 512;
    let spc = if st.f_bsize >= BYTES_PER_SECTOR as u64 {
        (st.f_bsize / BYTES_PER_SECTOR as u64) as u32
    } else {
        1
    };
    unsafe {
        if !sectors_per_cluster.is_null() {
            *sectors_per_cluster = if spc == 0 { 1 } else { spc };
        }
        if !bytes_per_sector.is_null() {
            *bytes_per_sector = BYTES_PER_SECTOR;
        }
        if !number_of_free_clusters.is_null() {
            *number_of_free_clusters = st.f_bfree.min(u32::MAX as u64) as u32;
        }
        if !total_number_of_clusters.is_null() {
            *total_number_of_clusters = st.f_blocks.min(u32::MAX as u64) as u32;
        }
    }
    1
}

/// BY_HANDLE_FILE_INFORMATION (52 bytes on x64).
#[repr(C)]
pub struct ByHandleFileInformation {
    pub dw_file_attributes: u32,
    pub ft_creation_time: u64,
    pub ft_last_access_time: u64,
    pub ft_last_write_time: u64,
    pub dw_volume_serial_number: u32,
    pub n_file_size_high: u32,
    pub n_file_size_low: u32,
    pub n_number_of_links: u32,
    pub n_file_index_high: u32,
    pub n_file_index_low: u32,
}

/// `BOOL GetFileInformationByHandle(HFILE hFile, LPBY_HANDLE_FILE_INFORMATION lpFileInformation)`
pub extern "win64" fn get_file_information_by_handle(
    hfile: usize,
    lp_file_information: *mut u8,
) -> i32 {
    if lp_file_information.is_null() {
        return 0;
    }
    let meta = with_file(hfile, |f| f.metadata());
    let Some(meta) = meta.and_then(|r| r.ok()) else {
        return 0;
    };
    let to_filetime = |t: std::time::SystemTime| -> u64 {
        t.duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|d| d.as_nanos() as u64 / 100 + 116444736000000000u64)
            .unwrap_or(0)
    };
    let size = meta.len();
    let attrs = if meta.is_dir() {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    unsafe {
        let out = lp_file_information as *mut ByHandleFileInformation;
        (*out).dw_file_attributes = attrs;
        (*out).ft_creation_time = to_filetime(
            meta.created()
                .unwrap_or(meta.modified().unwrap_or(std::time::UNIX_EPOCH)),
        );
        (*out).ft_last_access_time = to_filetime(
            meta.accessed()
                .unwrap_or(meta.modified().unwrap_or(std::time::UNIX_EPOCH)),
        );
        (*out).ft_last_write_time = to_filetime(meta.modified().unwrap_or(std::time::UNIX_EPOCH));
        (*out).dw_volume_serial_number = 0;
        (*out).n_file_size_high = (size >> 32) as u32;
        (*out).n_file_size_low = size as u32;
        (*out).n_number_of_links = 1;
        (*out).n_file_index_high = 0;
        (*out).n_file_index_low = 0;
    }
    1
}

/// `BOOL GetFileSizeEx(HANDLE hFile, PLARGE_INTEGER lpFileSize)`
pub extern "win64" fn get_file_size_ex(hfile: usize, lp_file_size: *mut u64) -> i32 {
    if lp_file_size.is_null() {
        return 0;
    }
    let size = with_file(hfile, |f| {
        let pos = f.stream_position().unwrap_or(0);
        let end = f.seek(SeekFrom::End(0)).unwrap_or(0);
        let _ = f.seek(SeekFrom::Start(pos));
        end
    });
    match size {
        Some(s) => {
            unsafe { *lp_file_size = s };
            1
        }
        None => 0,
    }
}

/// `BOOL ReadFile(...)`
pub extern "win64" fn read_file(
    hfile: usize,
    buffer: *mut u8,
    n_number_of_bytes_to_read: u32,
    lp_number_of_bytes_read: *mut u32,
    _lp_overlapped: *mut u8,
) -> i32 {
    if buffer.is_null() {
        return 0;
    }
    let n = n_number_of_bytes_to_read as usize;
    let mut buf = vec![0u8; n];
    let r = with_file(hfile, |f| f.read(&mut buf));
    match r {
        Some(Ok(read)) => {
            unsafe {
                std::ptr::copy_nonoverlapping(buf.as_ptr(), buffer, read);
                if !lp_number_of_bytes_read.is_null() {
                    *lp_number_of_bytes_read = read as u32;
                }
            }
            1
        }
        _ => 0,
    }
}

/// `BOOL SetFileAttributesW(LPCWstr lpFileName, DWORD dwFileAttributes)`
pub extern "win64" fn set_file_attributes_w(path: *const u16, _dw_file_attributes: u32) -> i32 {
    let Some(s) = wide_to_string(path) else {
        return 0;
    };
    // We can't easily set all Windows attributes on Linux; report success if
    // the file exists, failure otherwise (honest about existence).
    if std::fs::metadata(&s).is_ok() {
        1
    } else {
        0
    }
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

/// `BOOL WriteFile(...)`
pub extern "win64" fn write_file(
    hfile: usize,
    buffer: *const u8,
    n_number_of_bytes_to_write: u32,
    lp_number_of_bytes_written: *mut u32,
    _lp_overlapped: *mut u8,
) -> i32 {
    if buffer.is_null() && n_number_of_bytes_to_write > 0 {
        return 0;
    }
    let n = n_number_of_bytes_to_write as usize;
    let data = if n == 0 {
        &[] as &[u8]
    } else {
        unsafe { std::slice::from_raw_parts(buffer, n) }
    };
    let r = with_file(hfile, |f| f.write(data));
    match r {
        Some(Ok(written)) => {
            unsafe {
                if !lp_number_of_bytes_written.is_null() {
                    *lp_number_of_bytes_written = written as u32;
                }
            }
            1
        }
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// Real file handle registry (CreateFileW/A -> std::fs::File).
// ---------------------------------------------------------------------------

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write as IoWrite};

static FILE_HANDLES: Mutex<std::collections::BTreeMap<usize, File>> =
    Mutex::new(std::collections::BTreeMap::new());
static FILE_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0x1000);

fn alloc_handle(f: File) -> usize {
    let h = FILE_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    FILE_HANDLES.lock().unwrap().insert(h, f);
    h
}

fn with_file<R>(h: usize, f: impl FnOnce(&mut File) -> R) -> Option<R> {
    let mut guard = FILE_HANDLES.lock().unwrap();
    let file = guard.get_mut(&h)?;
    Some(f(file))
}

/// `HANDLE CreateFileW(...)` — opens/creates a real file on Linux.
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn create_file_w(
    name: *const u16,
    access: u32,
    _share: u32,
    _sa: *mut u8,
    creation: u32,
    _flags: u32,
    _template: usize,
) -> usize {
    let Some(s) = wide_to_string(name) else {
        return usize::MAX; // INVALID_HANDLE_VALUE
    };
    eprintln!(
        "[win32] create_file_w path={:?} access=0x{:x} creation={}",
        s, access, creation
    );
    // Access flags: GENERIC_READ=0x80000000, GENERIC_WRITE=0x40000000
    let read = access & 0x80000000 != 0 || access == 0;
    let write = access & 0x40000000 != 0;
    // Creation disposition: CREATE_NEW=1, CREATE_ALWAYS=2, OPEN_EXISTING=3,
    // OPEN_ALWAYS=4, TRUNCATE_EXISTING=5
    let mut opts = OpenOptions::new();
    opts.read(read || !write);
    opts.write(write);
    match creation {
        1 => {
            opts.create_new(true);
        } // CREATE_NEW
        2 => {
            opts.create(true).truncate(true);
        } // CREATE_ALWAYS
        3 => {} // OPEN_EXISTING (default)
        4 => {
            opts.create(true);
        } // OPEN_ALWAYS
        5 => {
            opts.truncate(true);
        } // TRUNCATE_EXISTING
        _ => {}
    }
    match opts.open(&s) {
        Ok(f) => alloc_handle(f),
        Err(_) => usize::MAX,
    }
}

/// `HANDLE CreateFileA(...)`
pub extern "win64" fn create_file_a(
    name: *const i8,
    access: u32,
    share: u32,
    sa: *mut u8,
    creation: u32,
    flags: u32,
    template: usize,
) -> usize {
    // Convert ANSI path to wide via lossy UTF-8 and delegate.
    let s = ansi_to_string(name);
    let Some(s) = s else {
        return usize::MAX;
    };
    // Build a temporary wide string.
    let wide: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    create_file_w(wide.as_ptr(), access, share, sa, creation, flags, template)
}

/// `HANDLE FindFirstFileExW(...)` — returns INVALID_HANDLE_VALUE.
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn find_first_file_ex_w(
    _name: *const u16,
    _info: i32,
    _data: *mut u8,
    _search: i32,
    _filter: *mut u8,
    _flags: u32,
) -> usize {
    usize::MAX
}

/// `BOOL GetFileTime(HANDLE, LPFILETIME, LPFILETIME, LPFILETIME)`
///
/// Reads the real creation/access/write timestamps from the tracked file
/// handle's metadata. Returns 0 (failure) when the handle is unknown or the
/// metadata cannot be read. No fabricated success.
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn get_file_time(
    h: usize,
    creation: *mut u64,
    access: *mut u64,
    write: *mut u64,
) -> i32 {
    let meta = with_file(h, |f| f.metadata());
    let Some(meta) = meta.and_then(|r| r.ok()) else {
        return 0;
    };
    // Windows FILETIME is 100 ns intervals since 1601-01-01.
    let to_filetime = |t: std::time::SystemTime| -> u64 {
        t.duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|d| d.as_nanos() as u64 / 100 + 116444736000000000u64)
            .unwrap_or(0)
    };
    unsafe {
        if !creation.is_null() {
            *creation = to_filetime(
                meta.created()
                    .unwrap_or(meta.modified().unwrap_or(std::time::UNIX_EPOCH)),
            );
        }
        if !access.is_null() {
            *access = to_filetime(
                meta.accessed()
                    .unwrap_or(meta.modified().unwrap_or(std::time::UNIX_EPOCH)),
            );
        }
        if !write.is_null() {
            *write = to_filetime(meta.modified().unwrap_or(std::time::UNIX_EPOCH));
        }
    }
    1
}

/// `DWORD GetFileType(HANDLE)`
///
/// Returns FILE_TYPE_DISK (1) for a tracked real file handle, FILE_TYPE_UNKNOWN
/// (0) for anything else. No fabricated type for unknown handles.
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn get_file_type(h: usize) -> u32 {
    if FILE_HANDLES.lock().unwrap().contains_key(&h) {
        1 // FILE_TYPE_DISK
    } else {
        0 // FILE_TYPE_UNKNOWN
    }
}

/// `DWORD GetFullPathNameW(LPCWSTR lpFileName, DWORD nBufferLength,
/// LPWSTR lpBuffer, LPWSTR *lpFilePart)`
///
/// Resolves the input path to an absolute path via `std::fs::canonicalize` when
/// the target exists; otherwise keeps the input as-is. Writes the result (with
/// a terminating NUL) into `lpBuffer` when it fits. Returns the number of wide
/// characters in the full path excluding the NUL, or the required size when the
/// buffer is too small. Returns 0 for a null input.
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn get_full_path_name_w(
    path: *const u16,
    buf_len: u32,
    buf: *mut u16,
    file_part: *mut *mut u16,
) -> u32 {
    let Some(s) = wide_to_string(path) else {
        return 0;
    };
    let full = std::fs::canonicalize(&s)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| {
            if std::path::Path::new(&s).is_absolute() {
                s.clone()
            } else {
                std::env::current_dir()
                    .map(|d| d.join(&s).to_string_lossy().into_owned())
                    .unwrap_or(s)
            }
        });
    let wide: Vec<u16> = full.encode_utf16().collect();
    let required = wide.len() as u32;
    if !buf.is_null() && buf_len > 0 {
        if buf_len > required {
            unsafe {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), buf, wide.len());
                *buf.add(wide.len()) = 0;
                if !file_part.is_null() {
                    // file part = last path component.
                    let mut idx = wide.len();
                    while idx > 0 && wide[idx - 1] != b'\\' as u16 && wide[idx - 1] != b'/' as u16 {
                        idx -= 1;
                    }
                    *file_part = buf.add(idx);
                }
            }
        }
    }
    // If buffer too small, return required size (without NUL) per Win32.
    if buf.is_null() || buf_len == 0 || buf_len <= required {
        required + 1
    } else {
        required
    }
}

/// `BOOL SetFileInformationByHandle(HANDLE, FILE_INFO_BY_HANDLE_CLASS, LPVOID, DWORD)`
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn set_file_information_by_handle(
    _h: usize,
    _cls: i32,
    _info: *mut u8,
    _size: u32,
) -> i32 {
    1
}

/// `BOOL SetFilePointerEx(HANDLE, LARGE_INTEGER, PLARGE_INTEGER, DWORD)`
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn set_file_pointer_ex(
    h: usize,
    dist: i64,
    new_ptr: *mut i64,
    method: u32,
) -> i32 {
    let r = with_file(h, |f| {
        let pos = match method {
            0 => SeekFrom::Start(dist as u64), // FILE_BEGIN
            1 => SeekFrom::Current(dist),      // FILE_CURRENT
            2 => SeekFrom::End(dist),          // FILE_END
            _ => SeekFrom::Start(0),
        };
        f.seek(pos)
    });
    match r {
        Some(Ok(p)) => {
            if !new_ptr.is_null() {
                unsafe { *new_ptr = p as i64 };
            }
            1
        }
        _ => 0,
    }
}

/// `DWORD GetTempPathW(DWORD, LPWSTR)`
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn get_temp_path_w(buf_len: u32, buf: *mut u16) -> u32 {
    let s = "/tmp/\0";
    let w: Vec<u16> = s.encode_utf16().collect();
    if !buf.is_null() && buf_len >= w.len() as u32 {
        unsafe {
            for (i, c) in w.iter().enumerate() {
                *buf.add(i) = *c;
            }
        }
    }
    6
}

/// `DWORD GetTempPathA(DWORD, LPSTR)`
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn get_temp_path_a(buf_len: u32, buf: *mut i8) -> u32 {
    let s = "/tmp/\0";
    if !buf.is_null() && buf_len >= s.len() as u32 {
        unsafe {
            for (i, c) in s.bytes().enumerate() {
                *buf.add(i) = c as i8;
            }
        }
    }
    6
}

/// `BOOL GetFileInformationByHandleEx(HANDLE, FILE_INFO_BY_HANDLE_CLASS, LPVOID, DWORD)`
///
/// Implements FileBasicInfo (0) and FileStandardInfo (1) from real metadata.
/// Other classes report failure (0) honestly.
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn get_file_information_by_handle_ex(
    h: usize,
    cls: i32,
    info: *mut u8,
    _size: u32,
) -> i32 {
    if info.is_null() {
        return 0;
    }
    let meta = with_file(h, |f| f.metadata());
    let Some(meta) = meta.and_then(|r| r.ok()) else {
        return 0;
    };
    let to_filetime = |t: std::time::SystemTime| -> i64 {
        t.duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|d| (d.as_nanos() as i64 / 100) + 116444736000000000i64)
            .unwrap_or(0)
    };
    match cls {
        0 => {
            // FILE_BASIC_INFO
            unsafe {
                let p = info as *mut i64;
                *p = to_filetime(
                    meta.created()
                        .unwrap_or(meta.modified().unwrap_or(std::time::UNIX_EPOCH)),
                );
                *p.add(1) = to_filetime(
                    meta.accessed()
                        .unwrap_or(meta.modified().unwrap_or(std::time::UNIX_EPOCH)),
                );
                *p.add(2) = to_filetime(meta.modified().unwrap_or(std::time::UNIX_EPOCH));
                *p.add(3) = to_filetime(meta.modified().unwrap_or(std::time::UNIX_EPOCH));
                let attrs = if meta.is_dir() {
                    FILE_ATTRIBUTE_DIRECTORY
                } else {
                    FILE_ATTRIBUTE_NORMAL
                };
                *(info.add(32) as *mut u32) = attrs;
            }
            1
        }
        1 => {
            // FILE_STANDARD_INFO
            let size = meta.len() as i64;
            unsafe {
                let p = info as *mut i64;
                *p = size; // AllocationSize
                *p.add(1) = size; // EndOfFile
                *(info.add(16) as *mut u32) = 1; // NumberOfLinks
                *(info.add(20)) = 0u8; // DeletePending
                *(info.add(21)) = if meta.is_dir() { 1u8 } else { 0u8 }; // Directory
            }
            1
        }
        _ => 0,
    }
}

/// `BOOL MoveFileExW(LPCWSTR lpExistingFileName, LPCWSTR lpNewFileName, DWORD dwFlags)`
///
/// Performs a real rename. Honours MOVEFILE_REPLACE_EXISTING (0x1) by removing
/// an existing destination first. Returns 1 on success, 0 on failure.
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-file export.
pub extern "win64" fn move_file_ex_w(existing: *const u16, new: *const u16, flags: u32) -> i32 {
    let Some(src) = wide_to_string(existing) else {
        return 0;
    };
    let Some(dst) = wide_to_string(new) else {
        return 0;
    };
    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    if flags & MOVEFILE_REPLACE_EXISTING != 0 {
        let _ = std::fs::remove_file(&dst);
    }
    match std::fs::rename(&src, &dst) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

/// `BOOL DeviceIoControl(HANDLE, DWORD, LPVOID, DWORD, LPVOID, DWORD, LPDWORD, LPOVERLAPPED)`
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-io export.
pub extern "win64" fn device_io_control(
    _h: usize,
    _code: u32,
    _in: *mut u8,
    _in_size: u32,
    _out: *mut u8,
    _out_size: u32,
    _returned: *mut u32,
    _ovl: *mut u8,
) -> i32 {
    // Device I/O control is not supported on the Linux host; report failure
    // honestly rather than pretending success.
    0
}

/// `HANDLE CreateFileMappingA(...)`
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-kernel32-legacy export.
pub extern "win64" fn create_file_mapping_a(
    _name: *const i8,
    _sa: *mut u8,
    _prot: u32,
    _max_high: u32,
    _max_low: u32,
    _name2: *const i8,
) -> usize {
    0x1000usize
}

/// `LPVOID MapViewOfFile(HANDLE, DWORD, DWORD, DWORD, SIZE_T)`
/// provenance: reimplemented — evidence: KERNEL32 / api-ms-win-core-memory export.
pub extern "win64" fn map_view_of_file(
    _h: usize,
    _access: u32,
    _off_high: u32,
    _off_low: u32,
    size: usize,
) -> *mut u8 {
    if size == 0 {
        return std::ptr::null_mut();
    }
    let layout = std::alloc::Layout::from_size_align(size, 8).unwrap();
    let p = unsafe { std::alloc::alloc(layout) };
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_stub_basic() {
        // All create/delete/find functions return success/stub values.
        assert_eq!(
            create_directory_w(std::ptr::null(), std::ptr::null_mut()),
            0
        );
        assert_eq!(
            create_directory_a(std::ptr::null(), std::ptr::null_mut()),
            0
        );
        assert_eq!(delete_file_w(std::ptr::null()), 0);
        assert_eq!(delete_file_a(std::ptr::null()), 0);
        assert_eq!(find_close(0), 1);
        let mut data = Win32FindData::default();
        assert_eq!(find_first_file_w(std::ptr::null(), &mut data), 0);
        assert_eq!(find_next_file(1, &mut data), 0);
        assert_eq!(get_file_attributes_w(std::ptr::null()), -1);
        assert_eq!(
            get_file_attributes_ex_w(std::ptr::null(), 0, std::ptr::null_mut()),
            0
        );
        assert_eq!(
            get_disk_free_space_ex_w(
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut()
            ),
            0
        );
        assert_eq!(get_file_information_by_handle(0, std::ptr::null_mut()), 0);
        assert_eq!(get_file_size_ex(0, std::ptr::null_mut()), 0);
        assert_eq!(
            read_file(
                0,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut()
            ),
            0
        );
        assert_eq!(set_file_attributes_w(std::ptr::null(), 0), 0);
        assert_eq!(
            set_file_time(0, std::ptr::null(), std::ptr::null(), std::ptr::null()),
            0
        );
        assert_eq!(
            write_file(
                0,
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut()
            ),
            0
        );
    }
}

#[cfg(test)]
mod real_file_tests {
    use super::*;

    #[test]
    fn file_type_known_handle() {
        let dir = std::env::temp_dir().join("netherite_filetype_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("t.txt");
        std::fs::write(&path, b"abc").unwrap();
        let wide: Vec<u16> = path
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let h = create_file_w(wide.as_ptr(), 0x80000000, 0, std::ptr::null_mut(), 3, 0, 0);
        assert_ne!(h, usize::MAX);
        assert_eq!(get_file_type(h), 1);
        assert_eq!(get_file_type(0), 0);
        close_handle(h);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn file_time_and_info() {
        let dir = std::env::temp_dir().join("netherite_fileinfo_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("t.txt");
        std::fs::write(&path, b"hello").unwrap();
        let wide: Vec<u16> = path
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let h = create_file_w(wide.as_ptr(), 0x80000000, 0, std::ptr::null_mut(), 3, 0, 0);
        assert_ne!(h, usize::MAX);
        let mut c = 0u64;
        let mut a = 0u64;
        let mut w = 0u64;
        assert_eq!(get_file_time(h, &mut c, &mut a, &mut w), 1);
        assert!(w > 116444736000000000u64);
        let mut info = ByHandleFileInformation {
            dw_file_attributes: 0,
            ft_creation_time: 0,
            ft_last_access_time: 0,
            ft_last_write_time: 0,
            dw_volume_serial_number: 0,
            n_file_size_high: 0,
            n_file_size_low: 0,
            n_number_of_links: 0,
            n_file_index_high: 0,
            n_file_index_low: 0,
        };
        assert_eq!(
            get_file_information_by_handle(h, &mut info as *mut _ as *mut u8),
            1
        );
        assert_eq!(info.n_file_size_low, 5);
        assert_eq!(
            get_file_information_by_handle_ex(h, 0, &mut info as *mut _ as *mut u8, 40),
            1
        );
        assert_eq!(
            get_file_information_by_handle_ex(h, 99, &mut info as *mut _ as *mut u8, 40),
            0
        );
        close_handle(h);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn move_file_ex_rename() {
        let dir = std::env::temp_dir().join("netherite_movefile_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.txt");
        let dst = dir.join("b.txt");
        std::fs::write(&src, b"x").unwrap();
        let wsrc: Vec<u16> = src
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let wdst: Vec<u16> = dst
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        assert_eq!(move_file_ex_w(wsrc.as_ptr(), wdst.as_ptr(), 0), 1);
        assert!(!src.exists() && dst.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn full_path_name_basic() {
        let input: Vec<u16> = "foo.txt\0".encode_utf16().collect();
        let mut buf = vec![0u16; 256];
        let mut file_part: *mut u16 = std::ptr::null_mut();
        let r = get_full_path_name_w(
            input.as_ptr(),
            buf.len() as u32,
            buf.as_mut_ptr(),
            &mut file_part,
        );
        assert!(r > 0);
    }
}
