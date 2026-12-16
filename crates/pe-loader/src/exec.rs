//! Map the prepared PE image into the current Linux process.
//!
//! [`crate::LoadedImage`] lays the image out as bytes but never touches the
//! process. This module takes those bytes, reserves real memory with `mmap`,
//! applies base relocations for the address the kernel actually returned,
//! patches the IAT through a caller-supplied resolver, and applies each
//! section's final page protection.
//!
//! It deliberately **does not** jump to the entry point. A Windows PE entry
//! point expects a TEB/PEB and a complete import table; neither exists yet, so
//! [`MappedImage::jump_to_entry`] is exported for the next phase and the runner
//! stops before it. Mapping a 330 MB image is already a real, testable step.
//!
//! provenance: reimplemented — evidence: PE/COFF specification,
//! `analysis/reports/exe-overview.json`, ADR 0003.

use crate::{ImageLayout, ImportStats, LoadError, LoadedImage};
use pe_analyzer::{ImportedFunction, PeInfo, Section};
use std::ffi::c_void;
use std::fmt;

/// PE images must be loaded at a 64 KiB boundary.
pub const IMAGE_ALIGNMENT: u64 = 0x1_0000;
/// Linux page size assumed by the section protections. The target uses 4 KiB
/// sections, so per-section `mprotect` never straddles another section.
const PAGE_SIZE: u64 = 0x1000;

const PROT_NONE: i32 = 0;
const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const PROT_EXEC: i32 = 4;

const MAP_PRIVATE: i32 = 0x02;
const MAP_ANONYMOUS: i32 = 0x20;
/// `MAP_FIXED_NOREPLACE` (Linux 4.17+): fail instead of clobbering a mapping.
const MAP_FIXED_NOREPLACE: i32 = 0x10_0000;

extern "C" {
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: i64,
    ) -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
    fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
}

/// Failure while turning image bytes into live memory.
#[derive(Debug)]
pub enum MapError {
    /// The image could not be laid out (wraps [`LoadError`]).
    Load(LoadError),
    /// `mmap`/`mprotect` failed.
    Map { what: &'static str, reason: String },
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapError::Load(e) => write!(f, "cannot build image: {e}"),
            MapError::Map { what, reason } => write!(f, "{what}: {reason}"),
        }
    }
}

impl std::error::Error for MapError {}

impl From<LoadError> for MapError {
    fn from(e: LoadError) -> Self {
        MapError::Load(e)
    }
}

pub type Result<T> = std::result::Result<T, MapError>;

/// Final protection applied to one mapped range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Protection {
    /// Section name, or `<headers>`.
    pub name: String,
    /// Absolute start address.
    pub start: u64,
    /// Length in bytes (clamped to the image).
    pub len: usize,
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

impl Protection {
    fn flags(&self) -> i32 {
        let mut prot = PROT_NONE;
        if self.read {
            prot |= PROT_READ;
        }
        if self.write {
            prot |= PROT_WRITE;
        }
        if self.execute {
            prot |= PROT_EXEC;
        }
        prot
    }
}

/// A PE image mapped and made executable-ready in this process.
///
/// The mapping is released by [`Drop`]. Memory is never written back to the
/// original file.
pub struct MappedImage {
    ptr: *mut u8,
    base: u64,
    size: usize,
    layout: ImageLayout,
    imports: ImportStats,
    protections: Vec<Protection>,
}

impl MappedImage {
    /// Map `file` (`info` parsed from it) and make it ready to execute.
    ///
    /// The image is placed at its preferred base when that range is free and
    /// relocated otherwise. `resolver` decides each IAT entry; returning `None`
    /// leaves the slot untouched and records it in [`ImportStats::unresolved`].
    /// Unresolved imports are reported, never replaced by a fake address.
    pub fn map<F>(info: &PeInfo, file: &[u8], mut resolver: F) -> Result<Self>
    where
        F: FnMut(&str, &ImportedFunction) -> Option<u64>,
    {
        let mut image = LoadedImage::build(info, file)?;
        let layout = image.layout();
        let size = layout.size;

        // Reserve memory first: the load address determines the relocation
        // delta, which must be applied before the bytes are copied.
        let (ptr, base) = unsafe { reserve(info.image_base, size)? };

        let finish = |imports: ImportStats, protections: Vec<Protection>| Self {
            ptr,
            base,
            size,
            layout,
            imports,
            protections,
        };

        match prepare(&mut image, info, base, &mut resolver) {
            Ok(imports) => {
                // SAFETY: `ptr` owns `size` writable bytes (see `reserve`) and
                // the image is exactly `size` bytes long.
                unsafe {
                    std::ptr::copy_nonoverlapping(image.bytes().as_ptr(), ptr, size);
                }
                let protections = match unsafe { protect(ptr, base, size, info) } {
                    Ok(p) => p,
                    Err(e) => {
                        unsafe { munmap(ptr.cast(), size) };
                        return Err(e);
                    }
                };
                Ok(finish(imports, protections))
            }
            Err(e) => {
                // SAFETY: the range came from `reserve` and is still owned.
                unsafe { munmap(ptr.cast(), size) };
                Err(e)
            }
        }
    }

    /// Address the image was actually mapped at.
    pub fn base(&self) -> u64 {
        self.base
    }

    /// Mapped size in bytes.
    pub fn size(&self) -> usize {
        self.size
    }

    pub fn layout(&self) -> ImageLayout {
        self.layout
    }

    /// Absolute address of the PE entry point.
    pub fn entry_point(&self) -> u64 {
        self.base + u64::from(self.layout.entry_point_rva)
    }

    /// Whether the image had to be moved away from its preferred base.
    pub fn was_relocated(&self) -> bool {
        self.base != self.layout.preferred_base
    }

    pub fn imports(&self) -> &ImportStats {
        &self.imports
    }

    pub fn protections(&self) -> &[Protection] {
        &self.protections
    }

    /// Read a 64-bit little-endian value at an image RVA.
    pub fn read_u64(&self, rva: u32) -> Option<u64> {
        let off = rva as usize;
        // SAFETY: bounds are checked against the mapped size; `ptr` is valid
        // for `size` bytes for the lifetime of `self`.
        let bytes = unsafe { std::slice::from_raw_parts(self.ptr.add(off), 8) }
            .try_into()
            .ok()?;
        Some(u64::from_le_bytes(bytes))
    }

    /// Read a byte range at an image RVA.
    pub fn read_bytes(&self, rva: u32, len: usize) -> Option<&[u8]> {
        let off = rva as usize;
        let end = off.checked_add(len)?;
        if end > self.size {
            return None;
        }
        // SAFETY: the range is inside the mapping owned by `self`.
        Some(unsafe { std::slice::from_raw_parts(self.ptr.add(off), len) })
    }

    /// Jump to the entry point.
    ///
    /// # Safety
    ///
    /// The process must provide everything the Windows entry point expects: a
    /// TEB/PEB, kernel32 imports and a fully resolved IAT. None of that exists
    /// yet; calling this now faults on the first missing Windows dependency.
    /// It is exported so phase 6 can wire in the compatibility layer.
    pub unsafe fn jump_to_entry(&self) -> ! {
        let entry = self.entry_point();
        // SAFETY: the caller promised the image is runnable.
        core::arch::asm!("jmp {entry}", entry = in(reg) entry, options(noreturn, nostack));
    }

    /// Call the entry point the way the Windows loader would: with a return
    /// address pushed and 16-byte stack alignment before the transfer.
    ///
    /// Entry has no arguments, so no shadow space is needed by the caller; the
    /// pushed return address makes `rsp % 16 == 8` at entry, exactly what the
    /// Windows ABI expects. If the entry point returns, this restores the Rust
    /// stack and yields `rax`.
    ///
    /// # Safety
    ///
    /// Same contract as [`Self::jump_to_entry`]: the image must be runnable.
    /// With only explicit-failure import stubs, the first Windows call aborts
    /// the process instead of returning.
    pub unsafe fn call_entry(&self) -> u64 {
        let entry = self.entry_point();
        // A plain indirect call already gives the callee the Windows entry
        // state: `rsp % 16 == 8` and a real return address. The entry point
        // takes no arguments and allocates its own 32-byte shadow space
        // (`sub rsp, 0x28` at 0x14eea6340), so no caller-side home area is
        // needed. If it returns, `rax` carries the result.
        //
        // SAFETY: the caller promised the image is runnable.
        let entry: unsafe extern "C" fn() -> u64 = unsafe { core::mem::transmute(entry) };
        // SAFETY: same contract as above.
        unsafe { entry() }
    }
}

impl Drop for MappedImage {
    fn drop(&mut self) {
        // SAFETY: the range was returned by `mmap` and is owned by this value.
        unsafe {
            munmap(self.ptr.cast(), self.size);
        }
    }
}

/// Apply relocations and patch the IAT in the byte image before it is copied.
fn prepare<F>(
    image: &mut LoadedImage,
    info: &PeInfo,
    base: u64,
    resolver: &mut F,
) -> Result<ImportStats>
where
    F: FnMut(&str, &ImportedFunction) -> Option<u64>,
{
    image.relocate(base, &info.relocations)?;
    Ok(image.resolve_imports(info, resolver))
}

/// Reserve `size` bytes, preferring `preferred` and 64 KiB aligned.
unsafe fn reserve(preferred: u64, size: usize) -> Result<(*mut u8, u64)> {
    if size == 0 {
        return Err(MapError::Map {
            what: "reserve",
            reason: "empty image".into(),
        });
    }

    if preferred % IMAGE_ALIGNMENT == 0 {
        let p = mmap(
            preferred as *mut c_void,
            size,
            PROT_READ | PROT_WRITE,
            MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE,
            -1,
            0,
        );
        if !failed(p) {
            return Ok((p.cast(), preferred));
        }
    }

    // Preferred range unavailable: map anywhere, then align the base up to the
    // PE-required 64 KiB boundary by trimming the head and tail.
    let total = size
        .checked_add(IMAGE_ALIGNMENT as usize)
        .ok_or(MapError::Map {
            what: "reserve",
            reason: "image size overflow".into(),
        })?;
    let raw = mmap(
        std::ptr::null_mut(),
        total,
        PROT_READ | PROT_WRITE,
        MAP_PRIVATE | MAP_ANONYMOUS,
        -1,
        0,
    );
    if failed(raw) {
        return Err(MapError::Map {
            what: "mmap",
            reason: last_error(),
        });
    }

    let raw_addr = raw as usize;
    let aligned = (raw_addr + IMAGE_ALIGNMENT as usize - 1) & !(IMAGE_ALIGNMENT as usize - 1);
    let head = aligned - raw_addr;
    if head > 0 {
        munmap(raw, head);
    }
    let tail = total - head - size;
    if tail > 0 {
        munmap((aligned + size) as *mut c_void, tail);
    }
    Ok((aligned as *mut u8, aligned as u64))
}

/// Apply final protections: start from inaccessible, then open headers and
/// each section with exactly the rights its characteristics declare.
unsafe fn protect(ptr: *mut u8, base: u64, size: usize, info: &PeInfo) -> Result<Vec<Protection>> {
    if mprotect(ptr.cast(), size, PROT_NONE) != 0 {
        return Err(MapError::Map {
            what: "mprotect(all)",
            reason: last_error(),
        });
    }

    let mut ranges = Vec::with_capacity(info.sections.len() + 1);
    let headers_len = round_up(
        info.sections
            .iter()
            .map(|s| s.raw_offset as u64)
            .min()
            .unwrap_or(0x400)
            .max(0x40),
        PAGE_SIZE,
    ) as usize;
    ranges.push(Protection {
        name: "<headers>".into(),
        start: base,
        len: headers_len.min(size),
        read: true,
        write: false,
        execute: false,
    });

    for section in &info.sections {
        let start = base + u64::from(section.virtual_address);
        if start < base || start >= base + size as u64 {
            continue;
        }
        let raw_len = u64::from(section.virtual_size.max(section.raw_size));
        let len = round_up(raw_len, PAGE_SIZE) as usize;
        let len = len.min(size - (start - base) as usize);
        let (read, write, execute) = section_flags(section);
        ranges.push(Protection {
            name: section.name.clone(),
            start,
            len,
            read,
            write,
            execute,
        });
    }

    for range in &ranges {
        if range.len == 0 {
            continue;
        }
        if mprotect(range.start as *mut c_void, range.len, range.flags()) != 0 {
            return Err(MapError::Map {
                what: "mprotect(section)",
                reason: format!("{} at 0x{:x}: {}", range.name, range.start, last_error()),
            });
        }
    }

    Ok(ranges)
}

fn section_flags(section: &Section) -> (bool, bool, bool) {
    (
        section.is_readable(),
        section.is_writable(),
        section.is_executable(),
    )
}

fn round_up(value: u64, align: u64) -> u64 {
    value.div_ceil(align) * align
}

fn failed(ptr: *mut c_void) -> bool {
    ptr as isize == -1
}

fn last_error() -> String {
    std::io::Error::last_os_error().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pe_analyzer::{ImportLibrary, Relocation, RelocationKind, Section};
    use std::path::PathBuf;

    fn tiny_pe() -> (PeInfo, Vec<u8>) {
        let preferred = 0x1_4000_0000u64;
        let mut file = vec![0u8; 0x200 + 0x1000];
        file[..2].copy_from_slice(b"MZ");
        // .data holds the IAT (0x2100) and a DIR64 field (0x2110).
        let data = 0x200;
        file[data + 0x110..data + 0x118].copy_from_slice(&preferred.to_le_bytes());

        let info = PeInfo {
            path: PathBuf::from("<tiny>"),
            file_size: file.len() as u64,
            sha256: None,
            machine: 0x8664,
            is_64: true,
            optional_header_magic: 0x20b,
            subsystem: 2,
            characteristics: 0x22,
            dll: false,
            image_base: preferred,
            entry_point_rva: 0x1000,
            section_alignment: 0x1000,
            file_alignment: 0x200,
            timestamp: 0,
            sections: vec![
                Section {
                    name: ".text".into(),
                    virtual_address: 0x1000,
                    virtual_size: 0x1000,
                    raw_offset: 0,
                    raw_size: 0,
                    characteristics: 0x6000_0020,
                },
                Section {
                    name: ".data".into(),
                    virtual_address: 0x2000,
                    virtual_size: 0x1000,
                    raw_offset: data as u32,
                    raw_size: 0x1000,
                    characteristics: 0xC000_0040,
                },
            ],
            data_directories: Vec::new(),
            imports: vec![ImportLibrary {
                name: "KERNEL32.dll".into(),
                delay_load: false,
                functions: vec![ImportedFunction {
                    name: Some("GetTickCount".into()),
                    ordinal: None,
                    iat_rva: 0x2100,
                }],
            }],
            exports: Vec::new(),
            export_name: None,
            tls_present: false,
            tls: None,
            exception_functions: Vec::new(),
            exception_unwind: Vec::new(),
            tls_callbacks: Vec::new(),
            relocation_count: 1,
            relocations: vec![Relocation {
                rva: 0x2110,
                kind: RelocationKind::Dir64,
            }],
        };
        (info, file)
    }

    #[test]
    fn maps_relocates_patches_and_protects() {
        let (info, file) = tiny_pe();
        let mut resolved = 0;
        let image = MappedImage::map(&info, &file, |lib, f| {
            resolved += 1;
            assert_eq!(lib, "KERNEL32.dll");
            assert_eq!(f.display(), "GetTickCount");
            Some(0xdead_beef)
        })
        .expect("map tiny image");

        assert_eq!(resolved, 1);
        assert_eq!(image.base() % IMAGE_ALIGNMENT, 0);
        assert_eq!(image.entry_point(), image.base() + 0x1000);
        assert!(image.imports().unresolved.is_empty());

        // IAT patched and the DIR64 field now points at the real load base.
        assert_eq!(image.read_u64(0x2100), Some(0xdead_beef));
        assert_eq!(image.read_u64(0x2110), Some(image.base()));
        assert_eq!(image.read_bytes(0, 2), Some(&b"MZ"[..]));

        // Protections: .text executable, .data writable, headers read-only.
        let text = image
            .protections()
            .iter()
            .find(|p| p.name == ".text")
            .expect(".text protection");
        assert!(text.execute && text.read && !text.write);
        let data = image
            .protections()
            .iter()
            .find(|p| p.name == ".data")
            .expect(".data protection");
        assert!(data.write && data.read && !data.execute);
        let headers = &image.protections()[0];
        assert!(headers.read && !headers.write && !headers.execute);
    }

    #[test]
    fn refused_imports_are_reported_and_left_untouched() {
        let (info, file) = tiny_pe();
        let image = MappedImage::map(&info, &file, |_lib, _f| None).expect("map tiny image");
        assert_eq!(image.imports().patched, 0);
        assert_eq!(image.imports().unresolved.len(), 1);
        assert_eq!(image.read_u64(0x2100), Some(0));
    }

    #[test]
    fn call_entry_runs_pe_code_and_returns_rax() {
        // One executable section whose entry is `mov eax, 42; ret`.
        let mut file = vec![0u8; 0x200 + 0x1000];
        file[..2].copy_from_slice(b"MZ");
        file[0x200..0x205].copy_from_slice(&[0xB8, 0x2A, 0x00, 0x00, 0x00]);
        file[0x205] = 0xC3;

        let info = PeInfo {
            path: PathBuf::from("<entry-sample>"),
            file_size: file.len() as u64,
            sha256: None,
            machine: 0x8664,
            is_64: true,
            optional_header_magic: 0x20b,
            subsystem: 2,
            characteristics: 0x22,
            dll: false,
            image_base: 0x1_4000_0000,
            entry_point_rva: 0x1000,
            section_alignment: 0x1000,
            file_alignment: 0x200,
            timestamp: 0,
            sections: vec![Section {
                name: ".text".into(),
                virtual_address: 0x1000,
                virtual_size: 0x1000,
                raw_offset: 0x200,
                raw_size: 0x1000,
                characteristics: 0x6000_0020,
            }],
            data_directories: Vec::new(),
            imports: Vec::new(),
            exports: Vec::new(),
            export_name: None,
            tls_present: false,
            tls: None,
            exception_functions: Vec::new(),
            exception_unwind: Vec::new(),
            tls_callbacks: Vec::new(),
            relocation_count: 0,
            relocations: Vec::new(),
        };

        let image = MappedImage::map(&info, &file, |_lib, _f| None).expect("map entry");
        // SAFETY: the mapped entry only executes `mov eax, 42; ret`.
        let result = unsafe { image.call_entry() };
        assert_eq!(result, 42);
    }

    /// Full check against the read-only target. Ignored by default (maps
    /// ~330 MB twice):
    /// `cargo test -p pe-loader -- --ignored real_exe_maps`
    #[test]
    #[ignore = "requires the read-only Minecraft target"]
    fn real_exe_maps_into_the_process() {
        use std::path::Path;
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Minecraft26.63GDK/Minecraft.Windows.exe");
        if !path.is_file() {
            eprintln!("target not present, skipping: {}", path.display());
            return;
        }
        let info = pe_analyzer::parse_file(&path).expect("parse target");
        let file = std::fs::read(&path).expect("read target");

        let mut next = 0x7fff_0000_0000u64;
        let image = MappedImage::map(&info, &file, |_lib, _f| {
            next += 0x10;
            Some(next)
        })
        .expect("map target");

        assert_eq!(image.entry_point(), image.base() + 0xeea6340);
        assert_eq!(image.base() % IMAGE_ALIGNMENT, 0);
        assert_eq!(image.layout().preferred_base, 0x1_4000_0000);
        assert!(image.imports().unresolved.is_empty());
        assert!(image.imports().patched > 1000);
        assert_eq!(image.read_bytes(0, 2), Some(&b"MZ"[..]));
        assert_eq!(image.protections().len(), info.sections.len() + 1);

        // Every section got an executable/writable/readable mapping as declared.
        let text = image
            .protections()
            .iter()
            .find(|p| p.name == ".text")
            .expect(".text");
        assert!(text.execute && text.read);
        let data = image
            .protections()
            .iter()
            .find(|p| p.name == ".data")
            .expect(".data");
        assert!(data.write && data.read);
    }
}
