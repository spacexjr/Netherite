//! Win32 virtual-memory and system-information APIs.
//!
//! `VirtualAlloc`/`VirtualFree`/`VirtualProtect`/`VirtualQuery` are backed by the
//! host's `mmap`/`mprotect`/`munmap`, so reservations, commits and page
//! protections have real effect. The runtime keeps a registry of the regions it
//! created so `MEM_RELEASE` can recover the size (Win32 lets the caller pass 0).
//!
//! provenance: reimplemented — evidence: the `api-ms-win-core-memory`,
//! `api-ms-win-core-sysinfo`, `api-ms-win-core-timezone` and
//! `api-ms-win-core-psapi` imports of the target.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::HashMap;
use std::sync::Mutex;

/// `MEM_COMMIT`
pub const MEM_COMMIT: u32 = 0x0000_1000;
/// `MEM_RESERVE`
pub const MEM_RESERVE: u32 = 0x0000_2000;
/// `MEM_DECOMMIT`
pub const MEM_DECOMMIT: u32 = 0x0000_4000;
/// `MEM_RELEASE`
pub const MEM_RELEASE: u32 = 0x0000_8000;
/// `MEM_FREE`
pub const MEM_FREE: u32 = 0x0001_0000;
/// `MEM_PRIVATE`
pub const MEM_PRIVATE: u32 = 0x0002_0000;

const PAGE_NOACCESS: u32 = 0x01;
const PAGE_READONLY: u32 = 0x02;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_WRITECOPY: u32 = 0x08;
const PAGE_EXECUTE: u32 = 0x10;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;

extern "C" {
    fn mmap(
        address: *mut std::ffi::c_void,
        length: usize,
        protection: i32,
        flags: i32,
        fd: i32,
        offset: i64,
    ) -> *mut std::ffi::c_void;
    fn munmap(address: *mut std::ffi::c_void, length: usize) -> i32;
    fn mprotect(address: *mut std::ffi::c_void, length: usize, protection: i32) -> i32;
    fn sysconf(name: i32) -> i64;
}

const MAP_PRIVATE: i32 = 0x02;
const MAP_ANONYMOUS: i32 = 0x20;
const PROT_NONE: i32 = 0;
const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const PROT_EXEC: i32 = 4;
const _SC_PAGESIZE: i32 = 30;

fn page_size() -> usize {
    // SAFETY: `sysconf` has no preconditions.
    let size = unsafe { sysconf(_SC_PAGESIZE) };
    if size <= 0 {
        4096
    } else {
        size as usize
    }
}

fn to_protection(protect: u32) -> i32 {
    match protect & 0xff {
        PAGE_NOACCESS => PROT_NONE,
        PAGE_READONLY => PROT_READ,
        PAGE_READWRITE => PROT_READ | PROT_WRITE,
        PAGE_WRITECOPY => PROT_READ | PROT_WRITE,
        PAGE_EXECUTE => PROT_EXEC,
        PAGE_EXECUTE_READ => PROT_READ | PROT_EXEC,
        PAGE_EXECUTE_READWRITE => PROT_READ | PROT_WRITE | PROT_EXEC,
        PAGE_EXECUTE_WRITECOPY => PROT_READ | PROT_WRITE | PROT_EXEC,
        _ => PROT_READ | PROT_WRITE,
    }
}

fn to_win32_protection(protection: i32) -> u32 {
    match protection {
        PROT_NONE => PAGE_NOACCESS,
        p if p == PROT_READ => PAGE_READONLY,
        p if p == (PROT_READ | PROT_WRITE) => PAGE_READWRITE,
        p if p == PROT_EXEC => PAGE_EXECUTE,
        p if p == (PROT_READ | PROT_EXEC) => PAGE_EXECUTE_READ,
        p if p == (PROT_READ | PROT_WRITE | PROT_EXEC) => PAGE_EXECUTE_READWRITE,
        _ => PAGE_READWRITE,
    }
}

/// Regions this runtime created, keyed by base address.
static REGIONS: Mutex<Option<HashMap<usize, usize>>> = Mutex::new(None);

fn record_region(base: usize, size: usize) {
    let mut guard = REGIONS.lock().unwrap_or_else(|p| p.into_inner());
    guard.get_or_insert_with(HashMap::new).insert(base, size);
}

fn region_size(base: usize) -> Option<usize> {
    REGIONS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .as_ref()
        .and_then(|map| map.get(&base).copied())
}

fn forget_region(base: usize) -> Option<usize> {
    REGIONS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .as_mut()
        .and_then(|map| map.remove(&base))
}

fn align_up(value: usize, alignment: usize) -> usize {
    (value + alignment - 1) & !(alignment - 1)
}

/// `LPVOID VirtualAlloc(LPVOID address, SIZE_T size, DWORD type, DWORD protect)`
pub extern "win64" fn virtual_alloc(address: usize, size: usize, kind: u32, protect: u32) -> usize {
    if size == 0 {
        return 0;
    }
    let aligned = align_up(size, page_size());
    // A commit onto an address we already reserved just changes protection.
    if kind & MEM_COMMIT != 0 && kind & MEM_RESERVE == 0 && address != 0 {
        if region_size(address).is_some() {
            // SAFETY: the range is ours and page-aligned.
            let result = unsafe {
                mprotect(
                    address as *mut std::ffi::c_void,
                    aligned,
                    to_protection(protect),
                )
            };
            return if result == 0 { address } else { 0 };
        }
    }
    let protection = if kind & MEM_COMMIT != 0 {
        to_protection(protect)
    } else {
        PROT_NONE
    };
    // SAFETY: anonymous private mapping with a null or hint address.
    let pointer = unsafe {
        mmap(
            address as *mut std::ffi::c_void,
            aligned,
            protection,
            MAP_PRIVATE | MAP_ANONYMOUS,
            -1,
            0,
        )
    };
    if pointer as usize == usize::MAX {
        return 0;
    }
    let base = pointer as usize;
    record_region(base, aligned);
    base
}

/// `BOOL VirtualFree(LPVOID address, SIZE_T size, DWORD type)`
pub extern "win64" fn virtual_free(address: usize, size: usize, kind: u32) -> i32 {
    if address == 0 {
        return 0;
    }
    if kind & MEM_RELEASE != 0 {
        let Some(region) = forget_region(address) else {
            return 0;
        };
        // SAFETY: the region was mapped by `VirtualAlloc`.
        return i32::from(unsafe { munmap(address as *mut std::ffi::c_void, region) } == 0);
    }
    if kind & MEM_DECOMMIT != 0 {
        let length = if size == 0 {
            region_size(address).unwrap_or(0)
        } else {
            align_up(size, page_size())
        };
        if length == 0 {
            return 0;
        }
        // SAFETY: the range belongs to a region we mapped.
        return i32::from(
            unsafe { mprotect(address as *mut std::ffi::c_void, length, PROT_NONE) } == 0,
        );
    }
    0
}

/// `BOOL VirtualProtect(LPVOID address, SIZE_T size, DWORD new_protect, DWORD *old_protect)`
pub extern "win64" fn virtual_protect(
    address: usize,
    size: usize,
    new_protect: u32,
    old_protect: *mut u32,
) -> i32 {
    if address == 0 || size == 0 {
        return 0;
    }
    if !old_protect.is_null() {
        // SAFETY: writable DWORD by contract.
        unsafe { *old_protect = PAGE_READWRITE };
    }
    let length = align_up(size, page_size());
    // SAFETY: the caller owns the range; `mprotect` validates it otherwise.
    i32::from(unsafe {
        mprotect(
            address as *mut std::ffi::c_void,
            length,
            to_protection(new_protect),
        ) == 0
    })
}

/// `MEMORY_BASIC_INFORMATION` (x64 layout, 48 bytes).
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct MemoryBasicInformation {
    base_address: usize,
    allocation_base: usize,
    allocation_protect: u32,
    partition_id: u16,
    _padding1: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    kind: u32,
    _padding2: u32,
}

/// `SIZE_T VirtualQuery(LPCVOID address, PMEMORY_BASIC_INFORMATION buffer, SIZE_T length)`
pub extern "win64" fn virtual_query(
    address: usize,
    buffer: *mut MemoryBasicInformation,
    length: usize,
) -> usize {
    if buffer.is_null() || length < std::mem::size_of::<MemoryBasicInformation>() {
        return 0;
    }
    let Some(region) = region_size(address) else {
        return 0;
    };
    // SAFETY: `buffer` is large enough per the check above.
    unsafe {
        *buffer = MemoryBasicInformation {
            base_address: address,
            allocation_base: address,
            allocation_protect: PAGE_READWRITE,
            partition_id: 0,
            _padding1: 0,
            region_size: region,
            state: MEM_COMMIT,
            protect: PAGE_READWRITE,
            kind: MEM_PRIVATE,
            _padding2: 0,
        };
    }
    std::mem::size_of::<MemoryBasicInformation>()
}

/// `BOOL UnmapViewOfFile(LPCVOID address)` — regions created via `mmap`.
pub extern "win64" fn unmap_view_of_file(address: usize) -> i32 {
    if address == 0 {
        return 0;
    }
    let Some(region) = forget_region(address) else {
        return 0;
    };
    // SAFETY: the region was mapped by us.
    i32::from(unsafe { munmap(address as *mut std::ffi::c_void, region) } == 0)
}

/// `MEMORYSTATUSEX` (64 bytes).
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

fn read_meminfo() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = None;
    let mut available = None;
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("MemTotal:") => total = parts.next().and_then(|v| v.parse::<u64>().ok()),
            Some("MemAvailable:") => available = parts.next().and_then(|v| v.parse::<u64>().ok()),
            _ => {}
        }
    }
    Some((total? * 1024, available? * 1024))
}

/// `BOOL GlobalMemoryStatusEx(LPMEMORYSTATUSEX status)`
pub extern "win64" fn global_memory_status_ex(status: *mut MemoryStatusEx) -> i32 {
    if status.is_null() {
        return 0;
    }
    let Some((total, available)) = read_meminfo() else {
        return 0;
    };
    let load = if total == 0 {
        0
    } else {
        (((total - available) as u128 * 100) / total as u128) as u32
    };
    // SAFETY: `status` is writable by contract.
    unsafe {
        *status = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            memory_load: load,
            total_phys: total,
            avail_phys: available,
            total_page_file: total,
            avail_page_file: available,
            total_virtual: total,
            avail_virtual: available,
            avail_extended_virtual: 0,
        };
    }
    1
}

/// `BOOL K32GetProcessMemoryInfo(HANDLE, PROCESS_MEMORY_COUNTERS *, DWORD)`
///
/// Fills the working-set and peak fields from `/proc/self/status`.
pub extern "win64" fn get_process_memory_info(
    _process: usize,
    counters: *mut u8,
    size: u32,
) -> i32 {
    // `PROCESS_MEMORY_COUNTERS`: cb, PageFaultCount, PeakWorkingSetSize,
    // WorkingSetSize, QuotaPeakPagedPoolUsage, QuotaPagedPoolUsage,
    // QuotaPeakNonPagedPoolUsage, QuotaNonPagedPoolUsage, PagefileUsage,
    // PeakPagefileUsage (4 + 4 + 8*8 = 72 bytes).
    if counters.is_null() || (size as usize) < 72 {
        return 0;
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let mut rss = 0u64;
    let mut peak = 0u64;
    for line in status.lines() {
        if let Some(value) = line.strip_prefix("VmRSS:") {
            rss = value
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
                * 1024;
        } else if let Some(value) = line.strip_prefix("VmHWM:") {
            peak = value
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
                * 1024;
        }
    }
    // SAFETY: the caller provides at least 72 writable bytes.
    unsafe {
        (counters as *mut u32).write(72);
        (counters.add(4) as *mut u32).write(0);
        (counters.add(8) as *mut u64).write(peak);
        (counters.add(16) as *mut u64).write(rss);
        for offset in [24usize, 32, 40, 48, 56, 64] {
            (counters.add(offset) as *mut u64).write(0);
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_alloc_commit_is_writable_and_freeable() {
        let size = 3 * page_size();
        let base = virtual_alloc(0, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert_ne!(base, 0);
        // SAFETY: the region is committed and writable.
        unsafe {
            for offset in (0..size).step_by(page_size()) {
                (base as *mut u8).add(offset).write(0x5a);
                assert_eq!((base as *const u8).add(offset).read(), 0x5a);
            }
        }
        assert_eq!(virtual_free(base, 0, MEM_RELEASE), 1);
        // Second release of the same base fails explicitly.
        assert_eq!(virtual_free(base, 0, MEM_RELEASE), 0);
    }

    #[test]
    fn virtual_reserve_then_commit() {
        let size = page_size();
        let base = virtual_alloc(0, size, MEM_RESERVE, PAGE_NOACCESS);
        assert_ne!(base, 0);
        let committed = virtual_alloc(base, size, MEM_COMMIT, PAGE_READWRITE);
        assert_eq!(committed, base);
        // SAFETY: committed above.
        unsafe {
            (base as *mut u8).write(7);
            assert_eq!((base as *const u8).read(), 7);
        }
        assert_eq!(virtual_free(base, 0, MEM_RELEASE), 1);
    }

    #[test]
    fn virtual_protect_and_query() {
        let size = page_size();
        let base = virtual_alloc(0, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert_ne!(base, 0);
        let mut old = 0u32;
        assert_eq!(virtual_protect(base, size, PAGE_READONLY, &mut old), 1);
        let mut info = MemoryBasicInformation::default();
        let written = virtual_query(
            base,
            &mut info,
            std::mem::size_of::<MemoryBasicInformation>(),
        );
        assert_eq!(written, std::mem::size_of::<MemoryBasicInformation>());
        assert_eq!(info.region_size, size);
        assert_eq!(virtual_free(base, 0, MEM_RELEASE), 1);
    }

    #[test]
    fn memory_status_reports_physical_memory() {
        let mut status = MemoryStatusEx::default();
        assert_eq!(global_memory_status_ex(&mut status), 1);
        assert!(status.total_phys > 0);
        assert!(status.avail_phys <= status.total_phys);
    }

    #[test]
    fn process_memory_info_fills_counters() {
        let mut counters = [0u8; 72];
        assert_eq!(
            get_process_memory_info(usize::MAX, counters.as_mut_ptr(), 72),
            1
        );
        // SAFETY: 72 bytes were written.
        let rss = unsafe { (counters.as_ptr().add(16) as *const u64).read() };
        assert!(rss > 0);
    }
}
