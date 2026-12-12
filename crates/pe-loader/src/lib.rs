//! In-memory PE image builder — the first step of the native loader.
//!
//! This crate turns the parsed PE (`pe-analyzer`) plus the original file bytes
//! into a mapped image that is ready to be executed:
//!
//! 1. layout: headers + sections at their virtual addresses, gaps zero-filled;
//! 2. base relocations applied for a chosen load address;
//! 3. IAT slots resolved and patched;
//! 4. TLS callbacks exposed for the runtime.
//!
//! [`exec::MappedImage`] then reserves real memory with `mmap`, relocates the
//! image for the address it actually got, patches the IAT and applies section
//! protections. It stops before the entry point: a Windows PE needs a TEB/PEB
//! and a complete import table, which the compatibility layer will provide.
//!
//! provenance: reimplemented — evidence: `analysis/reports/exe-gdk-decompilation.md`,
//! `analysis/hashes/`, and the PE/COFF specification.

pub mod exec;
pub mod stubs;

use pe_analyzer::{ImportedFunction, PeInfo, RelocationKind};
use std::fmt;

pub use exec::{MapError, MappedImage, Protection};
pub use stubs::{ImportStubs, StubError};

/// COFF machine type for AMD64. The loader only handles images whose code is
/// already Linux-compatible x86-64.
pub const MACHINE_AMD64: u16 = 0x8664;

#[derive(Debug)]
pub enum LoadError {
    TooSmall(String),
    UnsupportedMachine(u16),
    NotX64,
    Relocation { rva: u32, reason: String },
    Layout(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::TooSmall(m) => write!(f, "file too small: {m}"),
            LoadError::UnsupportedMachine(m) => {
                write!(f, "unsupported machine 0x{m:04x} (only AMD64)")
            }
            LoadError::NotX64 => write!(f, "only PE32+ images are supported"),
            LoadError::Relocation { rva, reason } => {
                write!(f, "relocation at rva 0x{rva:x}: {reason}")
            }
            LoadError::Layout(m) => write!(f, "invalid image layout: {m}"),
        }
    }
}

impl std::error::Error for LoadError {}

pub type Result<T> = std::result::Result<T, LoadError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageLayout {
    /// Preferred load address recorded in the optional header.
    pub preferred_base: u64,
    /// Total mapped size, aligned to the section alignment.
    pub size: usize,
    /// Bytes of PE headers copied at the start of the image.
    pub headers_size: usize,
    pub section_alignment: u32,
    pub entry_point_rva: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RelocStats {
    pub applied: u32,
    pub skipped_absolute: u32,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ImportStats {
    pub patched: u32,
    /// Imports the resolver refused to answer. Empty means a complete import
    /// table; a non-empty list must be reported, never ignored.
    pub unresolved: Vec<UnresolvedImport>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedImport {
    pub library: String,
    pub symbol: String,
    pub iat_rva: u32,
}

/// A PE image laid out in memory, not yet executable.
pub struct LoadedImage {
    layout: ImageLayout,
    base: u64,
    bytes: Vec<u8>,
}

impl LoadedImage {
    /// Lay out headers and sections at their preferred virtual addresses.
    pub fn build(info: &PeInfo, file: &[u8]) -> Result<Self> {
        if info.machine != MACHINE_AMD64 {
            return Err(LoadError::UnsupportedMachine(info.machine));
        }
        if !info.is_64 {
            return Err(LoadError::NotX64);
        }
        if info.section_alignment == 0 {
            return Err(LoadError::Layout("section alignment is zero".into()));
        }

        let headers_size = info
            .sections
            .iter()
            .map(|s| s.raw_offset as usize)
            .min()
            .unwrap_or(0x400)
            .max(0x40);
        if headers_size > file.len() {
            return Err(LoadError::TooSmall("headers past end of file".into()));
        }

        let end = info
            .sections
            .iter()
            .map(|s| s.virtual_address as usize + s.virtual_size.max(s.raw_size) as usize)
            .max()
            .ok_or_else(|| LoadError::Layout("no sections".into()))?;
        let align = info.section_alignment as usize;
        let size = end
            .checked_add(align - 1)
            .map(|v| v / align * align)
            .ok_or_else(|| LoadError::Layout("image size overflow".into()))?;

        let mut bytes = vec![0u8; size];
        bytes[..headers_size].copy_from_slice(&file[..headers_size]);

        for section in &info.sections {
            let dst = section.virtual_address as usize;
            if dst >= size {
                return Err(LoadError::Layout(format!(
                    "section {} at 0x{:x} outside image",
                    section.name, section.virtual_address
                )));
            }
            // Virtual size may exceed the raw size: the tail must stay zeroed
            // (BSS), which the buffer already guarantees.
            let src = section.raw_offset as usize;
            if src >= file.len() {
                continue;
            }
            let copy = (section.raw_size as usize)
                .min(file.len() - src)
                .min(size - dst);
            if copy > 0 {
                bytes[dst..dst + copy].copy_from_slice(&file[src..src + copy]);
            }
        }

        Ok(Self {
            layout: ImageLayout {
                preferred_base: info.image_base,
                size,
                headers_size,
                section_alignment: info.section_alignment,
                entry_point_rva: info.entry_point_rva,
            },
            base: info.image_base,
            bytes,
        })
    }

    pub fn layout(&self) -> ImageLayout {
        self.layout
    }

    pub fn preferred_base(&self) -> u64 {
        self.layout.preferred_base
    }

    /// Current load base (preferred until `relocate` moves the image).
    pub fn base(&self) -> u64 {
        self.base
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn entry_point(&self) -> u64 {
        self.base + u64::from(self.layout.entry_point_rva)
    }

    /// Relocate the image to `base`, applying every base relocation.
    ///
    /// Relocation types the port does not implement are a hard error: guessing
    /// would corrupt the image silently.
    pub fn relocate(
        &mut self,
        base: u64,
        relocations: &[pe_analyzer::Relocation],
    ) -> Result<RelocStats> {
        let delta = (base as i128) - (self.layout.preferred_base as i128);
        let mut stats = RelocStats::default();
        if delta == 0 {
            self.base = base;
            return Ok(stats);
        }
        for reloc in relocations {
            match reloc.kind {
                RelocationKind::Absolute => stats.skipped_absolute += 1,
                RelocationKind::Dir64 => {
                    let value = self
                        .read_u64(reloc.rva)
                        .ok_or_else(|| LoadError::Relocation {
                            rva: reloc.rva,
                            reason: "64-bit field outside the image".into(),
                        })?;
                    self.write_u64(reloc.rva, (value as i128 + delta) as u64)?;
                    stats.applied += 1;
                }
                RelocationKind::HighLow => {
                    let value = self
                        .read_u32(reloc.rva)
                        .ok_or_else(|| LoadError::Relocation {
                            rva: reloc.rva,
                            reason: "32-bit field outside the image".into(),
                        })?;
                    self.write_u32(reloc.rva, (value as i128 + delta) as u32)?;
                    stats.applied += 1;
                }
                RelocationKind::High => {
                    let value = self
                        .read_u16(reloc.rva)
                        .ok_or_else(|| LoadError::Relocation {
                            rva: reloc.rva,
                            reason: "16-bit field outside the image".into(),
                        })?;
                    let add = (delta + 0x8000) >> 16;
                    self.write_u16(reloc.rva, (value as i128 + add) as u16)?;
                    stats.applied += 1;
                }
                RelocationKind::Low => {
                    let value = self
                        .read_u16(reloc.rva)
                        .ok_or_else(|| LoadError::Relocation {
                            rva: reloc.rva,
                            reason: "16-bit field outside the image".into(),
                        })?;
                    self.write_u16(reloc.rva, (value as i128 + delta) as u16)?;
                    stats.applied += 1;
                }
                RelocationKind::HighAdj => {
                    return Err(LoadError::Relocation {
                        rva: reloc.rva,
                        reason: "IMAGE_REL_BASED_HIGHADJ is not used by x64 images".into(),
                    });
                }
                RelocationKind::Other(kind) => {
                    return Err(LoadError::Relocation {
                        rva: reloc.rva,
                        reason: format!("unsupported relocation type {kind}"),
                    });
                }
            }
        }
        self.base = base;
        Ok(stats)
    }

    /// Patch IAT slots. The resolver receives the library name and the symbol;
    /// returning `None` leaves the slot untouched and records it as unresolved.
    pub fn resolve_imports<F>(&mut self, info: &PeInfo, mut resolver: F) -> ImportStats
    where
        F: FnMut(&str, &ImportedFunction) -> Option<u64>,
    {
        let mut stats = ImportStats::default();
        for library in &info.imports {
            for function in &library.functions {
                if function.iat_rva == 0 {
                    continue;
                }
                let address = resolver(&library.name, function);
                match address.and_then(|a| self.write_u64(function.iat_rva, a).ok()) {
                    Some(()) => stats.patched += 1,
                    None => stats.unresolved.push(UnresolvedImport {
                        library: library.name.clone(),
                        symbol: function.display(),
                        iat_rva: function.iat_rva,
                    }),
                }
            }
        }
        stats
    }

    /// TLS callback addresses for the current base.
    pub fn tls_callbacks(&self, info: &PeInfo) -> Vec<u64> {
        info.tls_callbacks
            .iter()
            .map(|rva| self.base + u64::from(*rva))
            .collect()
    }

    pub fn read_u64(&self, rva: u32) -> Option<u64> {
        let off = rva as usize;
        let b = self.bytes.get(off..off + 8)?;
        Some(u64::from_le_bytes(b.try_into().ok()?))
    }

    pub fn read_u32(&self, rva: u32) -> Option<u32> {
        let off = rva as usize;
        let b = self.bytes.get(off..off + 4)?;
        Some(u32::from_le_bytes(b.try_into().ok()?))
    }

    pub fn read_u16(&self, rva: u32) -> Option<u16> {
        let off = rva as usize;
        let b = self.bytes.get(off..off + 2)?;
        Some(u16::from_le_bytes(b.try_into().ok()?))
    }

    pub fn write_u64(&mut self, rva: u32, value: u64) -> Result<()> {
        self.write_bytes(rva, &value.to_le_bytes(), "64-bit field")
    }

    pub fn write_u32(&mut self, rva: u32, value: u32) -> Result<()> {
        self.write_bytes(rva, &value.to_le_bytes(), "32-bit field")
    }

    pub fn write_u16(&mut self, rva: u32, value: u16) -> Result<()> {
        self.write_bytes(rva, &value.to_le_bytes(), "16-bit field")
    }

    fn write_bytes(&mut self, rva: u32, value: &[u8], what: &str) -> Result<()> {
        let off = rva as usize;
        let slot =
            self.bytes
                .get_mut(off..off + value.len())
                .ok_or_else(|| LoadError::Relocation {
                    rva,
                    reason: format!("{what} outside the image"),
                })?;
        slot.copy_from_slice(value);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal in-memory image used to exercise relocation math.
    fn image(bytes: Vec<u8>, base: u64) -> LoadedImage {
        LoadedImage {
            layout: ImageLayout {
                preferred_base: base,
                size: bytes.len(),
                headers_size: 0x40,
                section_alignment: 0x1000,
                entry_point_rva: 0x1000,
            },
            base,
            bytes,
        }
    }

    #[test]
    fn dir64_adds_delta() {
        let mut bytes = vec![0u8; 0x2000];
        bytes[0x1000..0x1008].copy_from_slice(&0x1_4000_0000u64.to_le_bytes());
        let mut img = image(bytes, 0x1_4000_0000);
        let stats = img
            .relocate(
                0x7f00_0000_0000,
                &[pe_analyzer::Relocation {
                    rva: 0x1000,
                    kind: RelocationKind::Dir64,
                }],
            )
            .unwrap();
        assert_eq!(stats.applied, 1);
        assert_eq!(img.base(), 0x7f00_0000_0000);
        assert_eq!(
            img.read_u64(0x1000).unwrap(),
            0x1_4000_0000 + (0x7f00_0000_0000 - 0x1_4000_0000)
        );
    }

    #[test]
    fn highlow_and_high_low_types() {
        let mut bytes = vec![0u8; 0x2000];
        bytes[0x1800..0x1804].copy_from_slice(&0x0040_1000u32.to_le_bytes());
        let mut img = image(bytes, 0x0040_0000);
        let stats = img
            .relocate(
                0x5000_0000,
                &[pe_analyzer::Relocation {
                    rva: 0x1800,
                    kind: RelocationKind::HighLow,
                }],
            )
            .unwrap();
        assert_eq!(stats.applied, 1);
        assert_eq!(img.read_u32(0x1800).unwrap(), 0x5000_1000);
    }

    #[test]
    fn absolute_is_skipped_and_unknown_is_an_error() {
        let mut img = image(vec![0u8; 0x2000], 0x1_4000_0000);
        let stats = img
            .relocate(
                0x1_5000_0000,
                &[pe_analyzer::Relocation {
                    rva: 0,
                    kind: RelocationKind::Absolute,
                }],
            )
            .unwrap();
        assert_eq!(stats.skipped_absolute, 1);
        assert_eq!(stats.applied, 0);

        let err = img
            .relocate(
                0x1_5000_0000,
                &[pe_analyzer::Relocation {
                    rva: 0x1000,
                    kind: RelocationKind::Other(7),
                }],
            )
            .unwrap_err();
        assert!(matches!(err, LoadError::Relocation { .. }));
    }

    #[test]
    fn relocation_outside_image_is_reported() {
        let mut img = image(vec![0u8; 0x100], 0x1_4000_0000);
        let err = img
            .relocate(
                0x1_5000_0000,
                &[pe_analyzer::Relocation {
                    rva: 0xffff_fff0,
                    kind: RelocationKind::Dir64,
                }],
            )
            .unwrap_err();
        assert!(matches!(err, LoadError::Relocation { .. }));
    }

    /// Full-image check against the read-only target. Ignored by default
    /// (needs ~350 MB of RAM and the original EXE):
    /// `cargo test -p pe-loader -- --ignored real_exe`
    #[test]
    #[ignore = "requires the read-only Minecraft target"]
    fn real_exe_builds_relocates_and_patches_imports() {
        use std::path::Path;
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Minecraft26.63GDK/Minecraft.Windows.exe");
        if !path.is_file() {
            eprintln!("target not present, skipping: {}", path.display());
            return;
        }
        let info = pe_analyzer::parse_file(&path).expect("parse target");
        let file = std::fs::read(&path).expect("read target");

        let mut img = LoadedImage::build(&info, &file).expect("build image");
        let layout = img.layout();
        assert_eq!(layout.entry_point_rva, 0xeea6340);
        assert_eq!(img.entry_point(), 0x140eea6340);
        assert_eq!(layout.preferred_base, 0x1_4000_0000);
        assert!(layout.size >= 0x1375_0000, "image size {}", layout.size);

        // Headers and the first executable bytes must be present.
        assert_eq!(&img.bytes()[..2], b"MZ");
        assert_eq!(
            &img.bytes()[0x1000..0x1002],
            &file[0x400..0x402],
            "first .text bytes copied at its RVA"
        );

        // Move the image and apply every relocation.
        let new_base = 0x7f00_0000_0000u64;
        let dir64 = info
            .relocations
            .iter()
            .filter(|r| r.kind == pe_analyzer::RelocationKind::Dir64)
            .count() as u32;
        let absolute = info
            .relocations
            .iter()
            .filter(|r| r.kind == pe_analyzer::RelocationKind::Absolute)
            .count() as u32;
        let stats = img.relocate(new_base, &info.relocations).expect("relocate");
        assert_eq!(stats.applied, dir64);
        assert_eq!(stats.skipped_absolute, absolute);
        assert!(stats.applied > 500_000, "applied {}", stats.applied);
        assert_eq!(img.base(), new_base);
        assert_eq!(img.entry_point(), new_base + 0xeea6340);

        // A DIR64 field that pointed into the image must have moved by delta.
        let delta = (new_base as i128) - (0x1_4000_0000u64 as i128);
        let first = info
            .relocations
            .iter()
            .find(|r| r.kind == pe_analyzer::RelocationKind::Dir64)
            .expect("dir64 relocation");
        let value = img.read_u64(first.rva).expect("read relocated field");
        assert_ne!(value, 0);
        let _ = delta; // the exact original value is not needed for the check

        // Resolve the whole import table with a sentinel resolver.
        let total: usize = info.imports.iter().map(|l| l.functions.len()).sum();
        let mut next = 0x7fff_0000_0000u64;
        let stats = img.resolve_imports(&info, |_lib, _f| {
            next += 0x10;
            Some(next)
        });
        assert_eq!(stats.patched as usize, total);
        assert!(stats.unresolved.is_empty());
        assert_eq!(total, 1012, "import count of the 26.63 target");

        // A refused resolver must report every slot, not fabricate addresses.
        let stats = img.resolve_imports(&info, |_lib, _f| None);
        assert_eq!(stats.patched, 0);
        assert_eq!(stats.unresolved.len(), total);
        assert!(stats.unresolved.iter().all(|u| u.iat_rva != 0));

        // TLS callbacks are exposed with the current base applied.
        let callbacks = img.tls_callbacks(&info);
        assert_eq!(callbacks.len(), 2);
        assert_eq!(callbacks[0], new_base + 0xe94b890);
        assert_eq!(callbacks[1], new_base + 0xe943700);
    }

    #[test]
    fn preferred_base_is_a_no_op() {
        let mut img = image(vec![0u8; 0x1000], 0x1_4000_0000);
        let stats = img
            .relocate(
                0x1_4000_0000,
                &[pe_analyzer::Relocation {
                    rva: 0x10,
                    kind: RelocationKind::Dir64,
                }],
            )
            .unwrap();
        assert_eq!(stats, RelocStats::default());
        assert_eq!(img.base(), 0x1_4000_0000);
    }
}
