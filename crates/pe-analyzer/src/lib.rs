//! Minimal, dependency-free PE/COFF reader.
//!
//! Scope: headers, sections, data directories, imports (classic + delay),
//! exports and relocation counts. Everything is bounds-checked against the
//! file buffer; malformed input produces an explicit error, never a panic.
//!
//! provenance: reimplemented from the public PE/COFF specification
//! (Microsoft PE format documentation). Not derived from the target binary.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

pub mod unwind;

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum PeError {
    Io(std::io::Error),
    /// The file is readable but is not a PE image.
    NotPe(&'static str),
    /// A structure points outside the file buffer.
    OutOfBounds {
        what: &'static str,
        offset: usize,
        len: usize,
        file_len: usize,
    },
    /// A structure is internally inconsistent.
    Malformed(String),
}

impl fmt::Display for PeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PeError::Io(e) => write!(f, "I/O error: {e}"),
            PeError::NotPe(msg) => write!(f, "not a PE image: {msg}"),
            PeError::OutOfBounds {
                what,
                offset,
                len,
                file_len,
            } => write!(
                f,
                "out of bounds reading {what} at {offset:#x} (len {len}, file {file_len})"
            ),
            PeError::Malformed(msg) => write!(f, "malformed PE: {msg}"),
        }
    }
}

impl std::error::Error for PeError {}

impl From<std::io::Error> for PeError {
    fn from(value: std::io::Error) -> Self {
        PeError::Io(value)
    }
}

pub type Result<T> = std::result::Result<T, PeError>;

// ---------------------------------------------------------------------------
// Data model
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Section {
    pub name: String,
    pub virtual_address: u32,
    pub virtual_size: u32,
    pub raw_offset: u32,
    pub raw_size: u32,
    pub characteristics: u32,
}

impl Section {
    pub fn is_executable(&self) -> bool {
        self.characteristics & 0x2000_0000 != 0
    }
    pub fn is_writable(&self) -> bool {
        self.characteristics & 0x8000_0000 != 0
    }
    pub fn is_readable(&self) -> bool {
        self.characteristics & 0x4000_0000 != 0
    }
    pub fn contains_rva(&self, rva: u32) -> bool {
        rva >= self.virtual_address
            && (rva - self.virtual_address) < self.virtual_size.max(self.raw_size)
    }
}

#[derive(Debug, Clone)]
pub struct ImportedFunction {
    pub name: Option<String>,
    pub ordinal: Option<u16>,
    /// RVA of the IAT slot the loader must patch with the resolved address.
    /// Zero only when the PE has no usable FirstThunk for the descriptor.
    pub iat_rva: u32,
}

/// Base relocation types used by x86-64 PE images (IMAGE_REL_BASED_*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocationKind {
    Absolute,
    High,
    Low,
    HighLow,
    HighAdj,
    Dir64,
    /// Type not handled by the port (must be reported, never guessed).
    Other(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relocation {
    /// RVA of the 16/32/64-bit field to patch.
    pub rva: u32,
    pub kind: RelocationKind,
}

impl ImportedFunction {
    pub fn display(&self) -> String {
        match (&self.name, self.ordinal) {
            (Some(n), _) => n.clone(),
            (None, Some(o)) => format!("#{o}"),
            (None, None) => "<unknown>".to_string(),
        }
    }
}

/// Decoded `IMAGE_TLS_DIRECTORY` (addresses are preferred-base VAs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsDirectory {
    pub start_address_of_raw_data: u64,
    pub end_address_of_raw_data: u64,
    pub address_of_index: u64,
    pub address_of_callbacks: u64,
    pub size_of_zero_fill: u32,
    pub characteristics: u32,
}

#[derive(Debug, Clone)]
pub struct ImportLibrary {
    pub name: String,
    pub delay_load: bool,
    pub functions: Vec<ImportedFunction>,
}

#[derive(Debug, Clone)]
pub struct ExportSymbol {
    pub name: Option<String>,
    pub ordinal: u32,
    pub rva: u32,
    pub forwarder: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct FunctionRange {
    pub begin: u32,
    pub end: u32,
}

#[derive(Debug, Clone)]
pub struct DataDirectory {
    pub index: usize,
    pub virtual_address: u32,
    pub size: u32,
}

#[derive(Debug, Clone)]
pub struct PeInfo {
    pub path: PathBuf,
    pub file_size: u64,
    pub sha256: Option<String>,
    /// COFF machine type (0x8664 = AMD64, 0x14c = i386, ...).
    pub machine: u16,
    pub is_64: bool,
    pub optional_header_magic: u16,
    pub subsystem: u16,
    pub characteristics: u16,
    pub dll: bool,
    pub image_base: u64,
    pub entry_point_rva: u32,
    pub section_alignment: u32,
    pub file_alignment: u32,
    pub timestamp: u32,
    pub sections: Vec<Section>,
    pub data_directories: Vec<DataDirectory>,
    pub imports: Vec<ImportLibrary>,
    pub exports: Vec<ExportSymbol>,
    pub export_name: Option<String>,
    pub tls_present: bool,
    /// Raw TLS directory when the image has one.
    pub tls: Option<TlsDirectory>,
    /// Function boundaries from the x64 exception directory (`.pdata`).
    /// These are authoritative unwind records, not heuristic code discovery.
    pub exception_functions: Vec<FunctionRange>,
    /// Decoded x64 RUNTIME_FUNCTION and UNWIND_INFO metadata. Parsing only;
    /// executing Windows unwind handlers remains the runtime's responsibility.
    pub exception_unwind: Vec<unwind::RuntimeFunction>,
    /// TLS callback RVAs resolved from the TLS directory.
    pub tls_callbacks: Vec<u32>,
    /// Number of base-relocation blocks in `.reloc`.
    pub relocation_count: u32,
    /// Every base-relocation entry, in file order.
    pub relocations: Vec<Relocation>,
}

impl PeInfo {
    pub fn imported_libraries(&self) -> Vec<String> {
        self.imports.iter().map(|i| i.name.clone()).collect()
    }

    pub fn machine_name(&self) -> &'static str {
        machine_name(self.machine)
    }

    pub fn subsystem_name(&self) -> &'static str {
        match self.subsystem {
            1 => "NATIVE",
            2 => "WINDOWS_GUI",
            3 => "WINDOWS_CUI",
            9 => "WINDOWS_CE_GUI",
            10 => "EFI_APPLICATION",
            16 => "WINDOWS_BOOT_APPLICATION",
            _ => "UNKNOWN",
        }
    }

    pub fn total_imported_functions(&self) -> usize {
        self.imports.iter().map(|i| i.functions.len()).sum()
    }
}

pub fn machine_name(machine: u16) -> &'static str {
    match machine {
        0x0000 => "UNKNOWN",
        0x014c => "I386",
        0x8664 => "AMD64",
        0x01c0 => "ARM",
        0xaa64 => "ARM64",
        0x0200 => "IA64",
        0x01c4 => "ARMNT",
        0x5032 => "RISCV32",
        0x5064 => "RISCV64",
        _ => "OTHER",
    }
}

// ---------------------------------------------------------------------------
// Bounds-checked primitives
// ---------------------------------------------------------------------------

fn need(bytes: &[u8], offset: usize, len: usize, what: &'static str) -> Result<()> {
    if offset
        .checked_add(len)
        .map_or(true, |end| end > bytes.len())
    {
        return Err(PeError::OutOfBounds {
            what,
            offset,
            len,
            file_len: bytes.len(),
        });
    }
    Ok(())
}

fn u16_at(bytes: &[u8], offset: usize, what: &'static str) -> Result<u16> {
    need(bytes, offset, 2, what)?;
    Ok(u16::from_le_bytes([bytes[offset], bytes[offset + 1]]))
}

fn u32_at(bytes: &[u8], offset: usize, what: &'static str) -> Result<u32> {
    need(bytes, offset, 4, what)?;
    Ok(u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ]))
}

fn u64_at(bytes: &[u8], offset: usize, what: &'static str) -> Result<u64> {
    need(bytes, offset, 8, what)?;
    let mut b = [0u8; 8];
    b.copy_from_slice(&bytes[offset..offset + 8]);
    Ok(u64::from_le_bytes(b))
}

fn c_string(bytes: &[u8], offset: usize, what: &'static str) -> Result<String> {
    if offset >= bytes.len() {
        return Err(PeError::OutOfBounds {
            what,
            offset,
            len: 1,
            file_len: bytes.len(),
        });
    }
    let end = bytes[offset..]
        .iter()
        .position(|&b| b == 0)
        .map(|p| offset + p)
        .ok_or(PeError::Malformed(format!(
            "unterminated string for {what}"
        )))?;
    Ok(String::from_utf8_lossy(&bytes[offset..end]).into_owned())
}

// ---------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------

pub fn sha256_of(path: &Path) -> Option<String> {
    // Uses the system utility so the crate stays dependency-free. Missing
    // sha256sum is reported as `None`, never silently assumed.
    let out = std::process::Command::new("sha256sum")
        .arg(path)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace().next().map(|s| s.to_string())
}

pub fn parse_file(path: &Path) -> Result<PeInfo> {
    let bytes = fs::read(path)?;
    let file_size = bytes.len() as u64;
    let mut info = parse_bytes(path.to_path_buf(), &bytes)?;
    info.file_size = file_size;
    info.sha256 = sha256_of(path);
    Ok(info)
}

pub fn parse_bytes(path: PathBuf, bytes: &[u8]) -> Result<PeInfo> {
    need(bytes, 0, 2, "DOS signature")?;
    if &bytes[0..2] != b"MZ" {
        return Err(PeError::NotPe("missing MZ signature"));
    }
    let e_lfanew = u32_at(bytes, 0x3c, "e_lfanew")? as usize;
    need(bytes, e_lfanew, 4, "NT signature")?;
    if &bytes[e_lfanew..e_lfanew + 4] != b"PE\0\0" {
        return Err(PeError::NotPe("missing PE signature"));
    }

    let coff = e_lfanew + 4;
    let machine = u16_at(bytes, coff, "COFF.Machine")?;
    let number_of_sections = u16_at(bytes, coff + 2, "COFF.NumberOfSections")? as usize;
    let timestamp = u32_at(bytes, coff + 4, "COFF.TimeDateStamp")?;
    let size_of_optional = u16_at(bytes, coff + 16, "COFF.SizeOfOptionalHeader")? as usize;
    let characteristics = u16_at(bytes, coff + 18, "COFF.Characteristics")?;

    let opt = coff + 20;
    need(bytes, opt, size_of_optional.max(2), "optional header")?;
    let magic = u16_at(bytes, opt, "OptionalHeader.Magic")?;
    let is_64 = match magic {
        0x10b => false,
        0x20b => true,
        other => {
            return Err(PeError::Malformed(format!(
                "unsupported optional header magic {other:#x}"
            )))
        }
    };

    let entry_point_rva = u32_at(bytes, opt + 16, "AddressOfEntryPoint")?;
    let image_base = if is_64 {
        u64_at(bytes, opt + 24, "ImageBase")?
    } else {
        u32_at(bytes, opt + 28, "ImageBase")? as u64
    };
    let section_alignment = u32_at(bytes, opt + 32, "SectionAlignment")?;
    let file_alignment = u32_at(bytes, opt + 36, "FileAlignment")?;
    let subsystem = u16_at(bytes, opt + 68, "Subsystem")?;
    let number_of_rva_and_sizes = u32_at(
        bytes,
        opt + if is_64 { 108 } else { 92 },
        "NumberOfRvaAndSizes",
    )? as usize;
    let dirs_off = opt + if is_64 { 112 } else { 96 };

    let mut data_directories = Vec::new();
    for i in 0..number_of_rva_and_sizes.min(16) {
        let off = dirs_off + i * 8;
        let va = u32_at(bytes, off, "DataDirectory.VirtualAddress")?;
        let size = u32_at(bytes, off + 4, "DataDirectory.Size")?;
        if va != 0 || size != 0 {
            data_directories.push(DataDirectory {
                index: i,
                virtual_address: va,
                size,
            });
        }
    }

    let section_table = opt + size_of_optional;
    let mut sections = Vec::with_capacity(number_of_sections);
    for i in 0..number_of_sections {
        let off = section_table + i * 40;
        need(bytes, off, 40, "section header")?;
        let raw_name = &bytes[off..off + 8];
        let name_end = raw_name.iter().position(|&b| b == 0).unwrap_or(8);
        let name = String::from_utf8_lossy(&raw_name[..name_end]).into_owned();
        sections.push(Section {
            name,
            virtual_size: u32_at(bytes, off + 8, "Section.VirtualSize")?,
            virtual_address: u32_at(bytes, off + 12, "Section.VirtualAddress")?,
            raw_size: u32_at(bytes, off + 16, "Section.SizeOfRawData")?,
            raw_offset: u32_at(bytes, off + 20, "Section.PointerToRawData")?,
            characteristics: u32_at(bytes, off + 36, "Section.Characteristics")?,
        });
    }

    let rva_to_offset = |rva: u32| -> Option<usize> {
        for s in &sections {
            let span = s.virtual_size.max(s.raw_size);
            if rva >= s.virtual_address && (rva - s.virtual_address) < span {
                let delta = (rva - s.virtual_address) as usize;
                if delta >= s.raw_size as usize {
                    return None; // inside virtual-only tail
                }
                return Some(s.raw_offset as usize + delta);
            }
        }
        None
    };

    let dir = |idx: usize| -> Option<(u32, u32)> {
        data_directories
            .iter()
            .find(|d| d.index == idx)
            .map(|d| (d.virtual_address, d.size))
    };

    let mut imports = Vec::new();
    if let Some((rva, size)) = dir(1) {
        if size > 0 {
            parse_imports(bytes, rva, size, is_64, &rva_to_offset, false, &mut imports)?;
        }
    }
    if let Some((rva, size)) = dir(13) {
        if size > 0 {
            parse_delay_imports(
                bytes,
                rva,
                size,
                is_64,
                image_base,
                &rva_to_offset,
                &mut imports,
            )?;
        }
    }

    let mut exports = Vec::new();
    let mut export_name = None;
    if let Some((rva, size)) = dir(0) {
        if size > 0 {
            let (name, syms) = parse_exports(bytes, rva, &rva_to_offset)?;
            export_name = name;
            exports = syms;
        }
    }

    let tls_present = dir(9).is_some();

    // Decode the x64 exception directory and every referenced UNWIND_INFO.
    // This validates metadata only; it does not execute unwind opcodes/handlers.
    let exception_unwind = if is_64 {
        match dir(3) {
            Some((rva, size)) if size != 0 => {
                unwind::parse_exception_directory(bytes, rva, size, &rva_to_offset)
                    .map_err(PeError::Malformed)?
            }
            _ => Vec::new(),
        }
    } else {
        Vec::new()
    };
    let exception_functions = exception_unwind
        .iter()
        .map(|entry| FunctionRange {
            begin: entry.begin_address,
            end: entry.end_address,
        })
        .collect();

    // TLS callbacks: pointer array in the TLS directory's AddressOfCallBacks.
    let mut tls = None;
    let mut tls_callbacks = Vec::new();
    if let Some((rva, _)) = dir(9) {
        if let Some(off) = rva_to_offset(rva) {
            let address_of_callbacks = if is_64 {
                u64_at(bytes, off + 24, "TLS.AddressOfCallBacks")?
            } else {
                u32_at(bytes, off + 12, "TLS.AddressOfCallBacks")? as u64
            };
            tls = Some(TlsDirectory {
                start_address_of_raw_data: if is_64 {
                    u64_at(bytes, off, "TLS.StartAddressOfRawData")?
                } else {
                    u32_at(bytes, off, "TLS.StartAddressOfRawData")? as u64
                },
                end_address_of_raw_data: if is_64 {
                    u64_at(bytes, off + 8, "TLS.EndAddressOfRawData")?
                } else {
                    u32_at(bytes, off + 4, "TLS.EndAddressOfRawData")? as u64
                },
                address_of_index: if is_64 {
                    u64_at(bytes, off + 16, "TLS.AddressOfIndex")?
                } else {
                    u32_at(bytes, off + 8, "TLS.AddressOfIndex")? as u64
                },
                address_of_callbacks,
                size_of_zero_fill: if is_64 {
                    u32_at(bytes, off + 32, "TLS.SizeOfZeroFill")?
                } else {
                    u32_at(bytes, off + 16, "TLS.SizeOfZeroFill")?
                },
                characteristics: if is_64 {
                    u32_at(bytes, off + 36, "TLS.Characteristics")?
                } else {
                    u32_at(bytes, off + 20, "TLS.Characteristics")?
                },
            });
            let callbacks_va = address_of_callbacks;
            let va_to_rva = |va: u64| -> Option<u32> {
                va.checked_sub(image_base)
                    .and_then(|r| u32::try_from(r).ok())
            };
            if let Some(cb_rva) = va_to_rva(callbacks_va) {
                if let Some(cb_off) = rva_to_offset(cb_rva) {
                    for i in 0..64 {
                        let o = cb_off + i * if is_64 { 8 } else { 4 };
                        if o + 4 > bytes.len() {
                            break;
                        }
                        let cb = if is_64 {
                            u64_at(bytes, o, "TLS callback")?
                        } else {
                            u32_at(bytes, o, "TLS callback")? as u64
                        };
                        if cb == 0 {
                            break;
                        }
                        if let Some(cb_rva) = va_to_rva(cb) {
                            tls_callbacks.push(cb_rva);
                        }
                    }
                }
            }
        }
    }
    let (relocation_count, relocations) = match dir(5) {
        Some((rva, size)) if size >= 8 => match rva_to_offset(rva) {
            Some(mut cursor) => {
                let end = (cursor + size as usize).min(bytes.len());
                let mut blocks = 0u32;
                let mut entries = Vec::new();
                while cursor + 8 <= end {
                    let page_rva = u32_at(bytes, cursor, "Reloc.PageRVA")?;
                    let block_size = u32_at(bytes, cursor + 4, "Reloc.BlockSize")? as usize;
                    if block_size < 8 || cursor + block_size > end {
                        // A malformed block must stop the walk, not be guessed.
                        break;
                    }
                    blocks += 1;
                    let count = (block_size - 8) / 2;
                    entries.reserve(count);
                    for i in 0..count {
                        let raw = u16_at(bytes, cursor + 8 + i * 2, "Reloc.Entry")?;
                        let kind = match raw >> 12 {
                            0 => RelocationKind::Absolute,
                            1 => RelocationKind::High,
                            2 => RelocationKind::Low,
                            3 => RelocationKind::HighLow,
                            4 => RelocationKind::HighAdj,
                            10 => RelocationKind::Dir64,
                            other => RelocationKind::Other(other as u8),
                        };
                        entries.push(Relocation {
                            rva: page_rva + u32::from(raw & 0x0fff),
                            kind,
                        });
                    }
                    cursor += block_size;
                }
                (blocks, entries)
            }
            None => (0, Vec::new()),
        },
        _ => (0, Vec::new()),
    };

    Ok(PeInfo {
        path,
        file_size: bytes.len() as u64,
        sha256: None,
        machine,
        is_64,
        optional_header_magic: magic,
        subsystem,
        characteristics,
        dll: characteristics & 0x2000 != 0,
        image_base,
        entry_point_rva,
        section_alignment,
        file_alignment,
        timestamp,
        sections,
        data_directories,
        imports,
        exports,
        export_name,
        tls_present,
        tls,
        exception_functions,
        exception_unwind,
        tls_callbacks,
        relocation_count,
        relocations,
    })
}

fn parse_imports<F>(
    bytes: &[u8],
    dir_rva: u32,
    dir_size: u32,
    is_64: bool,
    rva_to_offset: &F,
    delay: bool,
    out: &mut Vec<ImportLibrary>,
) -> Result<()>
where
    F: Fn(u32) -> Option<usize>,
{
    let base = match rva_to_offset(dir_rva) {
        Some(o) => o,
        None => return Ok(()),
    };
    let max_descriptors = (dir_size as usize / 20).max(1) + 1;
    let mut cursor = base;
    for _ in 0..max_descriptors {
        need(bytes, cursor, 20, "import descriptor")?;
        let original_first_thunk = u32_at(bytes, cursor, "Import.OriginalFirstThunk")?;
        let name_rva = u32_at(bytes, cursor + 12, "Import.Name")?;
        let first_thunk = u32_at(bytes, cursor + 16, "Import.FirstThunk")?;
        if original_first_thunk == 0 && name_rva == 0 && first_thunk == 0 {
            break;
        }
        let name_off = match rva_to_offset(name_rva) {
            Some(o) => o,
            None => {
                cursor += 20;
                continue;
            }
        };
        let lib_name = c_string(bytes, name_off, "import library name")?;
        if !is_plausible_module_name(&lib_name) {
            // A corrupted/misaligned descriptor: stop rather than fabricate.
            break;
        }
        let thunk_rva = if original_first_thunk != 0 {
            original_first_thunk
        } else {
            first_thunk
        };
        // FirstThunk is the IAT itself; fall back to the ILT only when absent.
        let iat_base = if first_thunk != 0 {
            first_thunk
        } else {
            thunk_rva
        };
        let mut functions = Vec::new();
        if let Some(thunk_base) = rva_to_offset(thunk_rva) {
            let step = if is_64 { 8 } else { 4 };
            let mut t = thunk_base;
            let mut slot = iat_base;
            // Hard cap: a descriptor cannot reasonably have more thunks than
            // the remaining file bytes / step.
            let cap = bytes.len().saturating_sub(t) / step;
            for _ in 0..cap {
                let (value, by_ordinal) = if is_64 {
                    let v = u64_at(bytes, t, "import thunk")?;
                    (v as u32, v & (1u64 << 63) != 0)
                } else {
                    let v = u32_at(bytes, t, "import thunk")?;
                    (v, v & 0x8000_0000 != 0)
                };
                if value == 0 {
                    break;
                }
                if by_ordinal {
                    functions.push(ImportedFunction {
                        name: None,
                        ordinal: Some((value & 0xffff) as u16),
                        iat_rva: slot,
                    });
                } else if let Some(name_off) = rva_to_offset(value) {
                    // skip 2-byte hint
                    functions.push(ImportedFunction {
                        name: Some(c_string(bytes, name_off + 2, "import name")?),
                        ordinal: None,
                        iat_rva: slot,
                    });
                }
                t += step;
                slot = slot.saturating_add(step as u32);
            }
        }
        out.push(ImportLibrary {
            name: lib_name,
            delay_load: delay,
            functions,
        });
        cursor += 20;
    }
    Ok(())
}

fn is_plausible_module_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= 260
        && name.chars().all(|c| c.is_ascii_graphic() || c == ' ')
}

/// IMAGE_DELAYLOAD_DESCRIPTOR is 32 bytes (unlike the 20-byte classic one) and
/// stores DllName at offset 4. Attributes bit 0 selects RVA- vs VA-based fields.
fn parse_delay_imports<F>(
    bytes: &[u8],
    dir_rva: u32,
    dir_size: u32,
    is_64: bool,
    image_base: u64,
    rva_to_offset: &F,
    out: &mut Vec<ImportLibrary>,
) -> Result<()>
where
    F: Fn(u32) -> Option<usize>,
{
    let base = match rva_to_offset(dir_rva) {
        Some(o) => o,
        None => return Ok(()),
    };
    let max_descriptors = (dir_size as usize / 32).max(1) + 1;
    let mut cursor = base;
    for _ in 0..max_descriptors {
        need(bytes, cursor, 32, "delay import descriptor")?;
        let attributes = u32_at(bytes, cursor, "Delay.Attributes")?;
        let name_field = u32_at(bytes, cursor + 4, "Delay.DllName")?;
        let iat_field = u32_at(bytes, cursor + 12, "Delay.IAT")?;
        let int_field = u32_at(bytes, cursor + 16, "Delay.INT")?;
        if name_field == 0 && iat_field == 0 && int_field == 0 {
            break;
        }
        let rva_based = attributes & 1 != 0;
        let to_rva = |v: u32| -> Option<u32> {
            if rva_based {
                Some(v)
            } else {
                (v as u64)
                    .checked_sub(image_base)
                    .and_then(|r| u32::try_from(r).ok())
            }
        };
        let Some(name_rva) = to_rva(name_field) else {
            cursor += 32;
            continue;
        };
        let Some(name_off) = rva_to_offset(name_rva) else {
            cursor += 32;
            continue;
        };
        let lib_name = c_string(bytes, name_off, "delay import library name")?;
        if !is_plausible_module_name(&lib_name) {
            break;
        }
        let thunk_rva = to_rva(if int_field != 0 { int_field } else { iat_field });
        let iat_base = to_rva(iat_field).or(thunk_rva).unwrap_or(0);
        let mut functions = Vec::new();
        if let Some(thunk_rva) = thunk_rva {
            if let Some(thunk_base) = rva_to_offset(thunk_rva) {
                let step = if is_64 { 8 } else { 4 };
                let mut t = thunk_base;
                let mut slot = iat_base;
                let cap = bytes.len().saturating_sub(t) / step;
                for _ in 0..cap {
                    let (value, by_ordinal) = if is_64 {
                        let v = u64_at(bytes, t, "delay import thunk")?;
                        (v, v & (1u64 << 63) != 0 || v & 0x8000_0000 != 0)
                    } else {
                        let v = u32_at(bytes, t, "delay import thunk")?;
                        (v as u64, v & 0x8000_0000 != 0)
                    };
                    if value == 0 {
                        break;
                    }
                    if by_ordinal {
                        functions.push(ImportedFunction {
                            name: None,
                            ordinal: Some((value & 0xffff) as u16),
                            iat_rva: slot,
                        });
                    } else if let Some(off) = rva_to_offset(value as u32) {
                        // In delay descriptors the thunk points at a
                        // hint/name RVA, so skip the 2-byte hint.
                        functions.push(ImportedFunction {
                            name: Some(c_string(bytes, off + 2, "delay import name")?),
                            ordinal: None,
                            iat_rva: slot,
                        });
                    }
                    t += step;
                    slot = slot.saturating_add(step as u32);
                }
            }
        }
        out.push(ImportLibrary {
            name: lib_name,
            delay_load: true,
            functions,
        });
        cursor += 32;
    }
    Ok(())
}

fn parse_exports<F>(
    bytes: &[u8],
    dir_rva: u32,
    rva_to_offset: &F,
) -> Result<(Option<String>, Vec<ExportSymbol>)>
where
    F: Fn(u32) -> Option<usize>,
{
    let base = match rva_to_offset(dir_rva) {
        Some(o) => o,
        None => return Ok((None, Vec::new())),
    };
    need(bytes, base, 40, "export directory")?;
    let name_rva = u32_at(bytes, base + 12, "Export.Name")?;
    let ordinal_base = u32_at(bytes, base + 16, "Export.Base")?;
    let number_of_functions = u32_at(bytes, base + 20, "Export.NumberOfFunctions")? as usize;
    let number_of_names = u32_at(bytes, base + 24, "Export.NumberOfNames")? as usize;
    let funcs_rva = u32_at(bytes, base + 28, "Export.AddressOfFunctions")?;
    let names_rva = u32_at(bytes, base + 32, "Export.AddressOfNames")?;
    let ords_rva = u32_at(bytes, base + 36, "Export.AddressOfNameOrdinals")?;

    let dll_name = rva_to_offset(name_rva)
        .map(|o| c_string(bytes, o, "export module name"))
        .transpose()?;

    // Map name-index -> export-index.
    let mut name_by_index: std::collections::BTreeMap<usize, String> =
        std::collections::BTreeMap::new();
    if number_of_names > 0 {
        if let (Some(names_off), Some(ords_off)) =
            (rva_to_offset(names_rva), rva_to_offset(ords_rva))
        {
            for i in 0..number_of_names {
                let n_rva = u32_at(bytes, names_off + i * 4, "Export.NameRva")?;
                let idx = u16_at(bytes, ords_off + i * 2, "Export.NameOrdinal")? as usize;
                if let Some(n_off) = rva_to_offset(n_rva) {
                    if let Ok(name) = c_string(bytes, n_off, "export name") {
                        name_by_index.insert(idx, name);
                    }
                }
            }
        }
    }

    let mut symbols = Vec::new();
    if let Some(funcs_off) = rva_to_offset(funcs_rva) {
        for i in 0..number_of_functions {
            let rva = u32_at(bytes, funcs_off + i * 4, "Export.FunctionRva")?;
            if rva == 0 {
                continue;
            }
            let forwarder = if rva >= dir_rva && rva < dir_rva.saturating_add(0x1000) {
                rva_to_offset(rva)
                    .map(|o| c_string(bytes, o, "export forwarder"))
                    .transpose()?
            } else {
                None
            };
            symbols.push(ExportSymbol {
                name: name_by_index.get(&i).cloned(),
                ordinal: ordinal_base + i as u32,
                rva,
                forwarder,
            });
        }
    }
    Ok((dll_name, symbols))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a tiny, valid PE32+ image with one section, one import
    /// (`KERNEL32.dll!ExitProcess`) and one export (`Demo`).
    fn synthetic_pe64() -> Vec<u8> {
        let mut b = vec![0u8; 0x2400];
        b[0..2].copy_from_slice(b"MZ");
        b[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        b[0x40..0x44].copy_from_slice(b"PE\0\0");

        let coff = 0x44;
        b[coff..coff + 2].copy_from_slice(&0x8664u16.to_le_bytes());
        b[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
        b[coff + 16..coff + 18].copy_from_slice(&0xf0u16.to_le_bytes());
        b[coff + 18..coff + 20].copy_from_slice(&0x2022u16.to_le_bytes()); // DLL | EXECUTABLE | LAA

        let opt = coff + 20;
        b[opt..opt + 2].copy_from_slice(&0x20bu16.to_le_bytes());
        b[opt + 16..opt + 20].copy_from_slice(&0x1000u32.to_le_bytes()); // entry
        b[opt + 24..opt + 32].copy_from_slice(&0x1_4000_0000u64.to_le_bytes());
        b[opt + 32..opt + 36].copy_from_slice(&0x1000u32.to_le_bytes());
        b[opt + 36..opt + 40].copy_from_slice(&0x200u32.to_le_bytes());
        b[opt + 68..opt + 70].copy_from_slice(&2u16.to_le_bytes()); // GUI
        b[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes());

        let dirs = opt + 112;
        // export dir (index 0) -> rva 0x2000, size 0x100
        b[dirs..dirs + 4].copy_from_slice(&0x2000u32.to_le_bytes());
        b[dirs + 4..dirs + 8].copy_from_slice(&0x100u32.to_le_bytes());
        // import dir (index 1) -> rva 0x2100, size 0x40
        b[dirs + 8..dirs + 12].copy_from_slice(&0x2100u32.to_le_bytes());
        b[dirs + 12..dirs + 16].copy_from_slice(&0x40u32.to_le_bytes());

        // section table: 1 section, rva 0x1000, raw off 0x200, raw size 0x600
        let sec = opt + 0xf0;
        b[sec..sec + 5].copy_from_slice(b".text");
        b[sec + 8..sec + 12].copy_from_slice(&0x2200u32.to_le_bytes()); // vsize
        b[sec + 12..sec + 16].copy_from_slice(&0x1000u32.to_le_bytes()); // va
        b[sec + 16..sec + 20].copy_from_slice(&0x2200u32.to_le_bytes()); // raw size
        b[sec + 20..sec + 24].copy_from_slice(&0x200u32.to_le_bytes()); // raw off
        b[sec + 36..sec + 40].copy_from_slice(&0x6000_0020u32.to_le_bytes());

        // file offset of rva X = 0x200 + (X - 0x1000)
        let fo = |rva: usize| 0x200 + (rva - 0x1000);

        // Export directory at 0x2000
        let ex = fo(0x2000);
        b[ex + 12..ex + 16].copy_from_slice(&0x2080u32.to_le_bytes()); // name rva
        b[ex + 16..ex + 20].copy_from_slice(&1u32.to_le_bytes()); // base
        b[ex + 20..ex + 24].copy_from_slice(&1u32.to_le_bytes()); // funcs
        b[ex + 24..ex + 28].copy_from_slice(&1u32.to_le_bytes()); // names
        b[ex + 28..ex + 32].copy_from_slice(&0x2090u32.to_le_bytes()); // funcs rva
        b[ex + 32..ex + 36].copy_from_slice(&0x20a0u32.to_le_bytes()); // names rva
        b[ex + 36..ex + 40].copy_from_slice(&0x20b0u32.to_le_bytes()); // ords rva
        b[fo(0x2080)..fo(0x2080) + 8].copy_from_slice(b"Demo.dll");
        b[fo(0x2090)..fo(0x2090) + 4].copy_from_slice(&0x1000u32.to_le_bytes());
        b[fo(0x20a0)..fo(0x20a0) + 4].copy_from_slice(&0x20c0u32.to_le_bytes());
        b[fo(0x20b0)..fo(0x20b0) + 2].copy_from_slice(&0u16.to_le_bytes());
        b[fo(0x20c0)..fo(0x20c0) + 4].copy_from_slice(b"Demo");

        // Import descriptor at 0x2100, zero terminator at 0x2114
        let im = fo(0x2100);
        b[im..im + 4].copy_from_slice(&0x2130u32.to_le_bytes()); // OFT
        b[im + 12..im + 16].copy_from_slice(&0x2120u32.to_le_bytes()); // name
        b[im + 16..im + 20].copy_from_slice(&0x2140u32.to_le_bytes()); // FT
        b[fo(0x2120)..fo(0x2120) + 12].copy_from_slice(b"KERNEL32.dll");
        // thunk at 0x2130 -> hint/name at 0x2150
        b[fo(0x2130)..fo(0x2130) + 8].copy_from_slice(&0x2150u64.to_le_bytes());
        b[fo(0x2138)..fo(0x2138) + 8].copy_from_slice(&0u64.to_le_bytes());
        b[fo(0x2150)..fo(0x2150) + 2].copy_from_slice(&0u16.to_le_bytes());
        b[fo(0x2152)..fo(0x2152) + 11].copy_from_slice(b"ExitProcess");
        b
    }

    /// Integration check against the read-only target. Ignored by default
    /// because it parses a 323 MB binary; run with:
    /// `cargo test -p pe-analyzer -- --ignored real_exe`
    #[test]
    #[ignore = "requires the read-only Minecraft target"]
    fn real_exe_exposes_iat_slots_and_relocations() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Minecraft26.63GDK/Minecraft.Windows.exe");
        if !path.is_file() {
            eprintln!("target not present, skipping: {}", path.display());
            return;
        }
        let info = parse_file(&path).expect("parse target");
        let functions: Vec<&ImportedFunction> = info
            .imports
            .iter()
            .flat_map(|l| l.functions.iter())
            .collect();
        // The EXE itself imports 1012 functions (the 14.697 figure covers all
        // 89 modules analysed together).
        assert!(
            functions.len() > 1_000,
            "expected the full import surface, got {}",
            functions.len()
        );
        assert!(
            functions.iter().all(|f| f.iat_rva != 0),
            "every imported function must have an IAT slot"
        );
        // Measured on the 26.63 target: 2444 blocks, 502.706 entries.
        assert!(info.relocation_count > 2_000, "relocation blocks");
        assert!(
            info.relocations.len() > 500_000,
            "relocation entries: {}",
            info.relocations.len()
        );
        assert!(
            info.relocations
                .iter()
                .any(|r| r.kind == RelocationKind::Dir64),
            "an x86-64 image must contain DIR64 relocations"
        );
        // Every relocation must land inside a mapped section.
        assert!(info
            .relocations
            .iter()
            .filter(|r| r.kind != RelocationKind::Absolute)
            .all(|r| info.sections.iter().any(|s| s.contains_rva(r.rva))));
    }

    #[test]
    fn parses_synthetic_pe64() {
        let info = parse_bytes(PathBuf::from("demo.dll"), &synthetic_pe64()).unwrap();
        assert_eq!(info.machine, 0x8664);
        assert!(info.is_64);
        assert!(info.dll);
        assert_eq!(info.machine_name(), "AMD64");
        assert_eq!(info.subsystem_name(), "WINDOWS_GUI");
        assert_eq!(info.sections.len(), 1);
        assert_eq!(info.entry_point_rva, 0x1000);
        assert_eq!(info.export_name.as_deref(), Some("Demo.dll"));
        assert_eq!(info.exports.len(), 1);
        assert_eq!(info.exports[0].name.as_deref(), Some("Demo"));
        assert_eq!(info.imports.len(), 1);
        assert_eq!(info.imports[0].name, "KERNEL32.dll");
        assert_eq!(
            info.imports[0].functions[0].name.as_deref(),
            Some("ExitProcess")
        );
    }

    #[test]
    fn rejects_non_pe() {
        let err = parse_bytes(PathBuf::from("x"), b"not a pe file").unwrap_err();
        assert!(matches!(err, PeError::NotPe(_)));
    }

    #[test]
    fn rejects_truncated_headers() {
        let err = parse_bytes(PathBuf::from("x"), b"MZ").unwrap_err();
        assert!(matches!(err, PeError::OutOfBounds { .. }));
    }

    #[test]
    fn ordinal_import_is_represented() {
        let mut b = synthetic_pe64();
        // Make the first thunk an ordinal import (bit 63 set, ordinal 42).
        let fo = |rva: usize| 0x200 + (rva - 0x1000);
        let t = fo(0x2130);
        b[t..t + 8].copy_from_slice(&(0x8000_0000_0000_002au64).to_le_bytes());
        let info = parse_bytes(PathBuf::from("demo.dll"), &b).unwrap();
        assert_eq!(info.imports[0].functions[0].ordinal, Some(42));
        assert!(info.imports[0].functions[0].name.is_none());
    }

    #[test]
    fn parses_pdata_and_tls_callbacks() {
        let mut b = synthetic_pe64();
        let dirs = 0x58 + 112;
        let fo = |rva: usize| 0x200 + (rva - 0x1000);
        // Exception directory (index 3) with two RUNTIME_FUNCTION entries.
        b[dirs + 24..dirs + 28].copy_from_slice(&0x2200u32.to_le_bytes());
        b[dirs + 28..dirs + 32].copy_from_slice(&0x18u32.to_le_bytes());
        for (i, (begin, end)) in [(0x1000u32, 0x1100u32), (0x1100, 0x1200)]
            .iter()
            .enumerate()
        {
            let e = fo(0x2200) + i * 12;
            b[e..e + 4].copy_from_slice(&begin.to_le_bytes());
            b[e + 4..e + 8].copy_from_slice(&end.to_le_bytes());
            b[e + 8..e + 12].copy_from_slice(&0x2230u32.to_le_bytes());
        }
        // Version 1 UNWIND_INFO, with no prologue codes or handler.
        b[fo(0x2230)] = 1;
        // TLS directory (index 9), callbacks array at 0x2260.
        b[dirs + 72..dirs + 76].copy_from_slice(&0x2240u32.to_le_bytes());
        b[dirs + 76..dirs + 80].copy_from_slice(&0x28u32.to_le_bytes());
        let tls = fo(0x2240);
        b[tls + 24..tls + 32].copy_from_slice(&(0x1_4000_0000u64 + 0x2260).to_le_bytes());
        let cb = fo(0x2260);
        b[cb..cb + 8].copy_from_slice(&(0x1_4000_0000u64 + 0x1000).to_le_bytes());

        let info = parse_bytes(PathBuf::from("demo.dll"), &b).unwrap();
        assert_eq!(info.exception_functions.len(), 2);
        assert_eq!(info.exception_functions[0].begin, 0x1000);
        assert_eq!(info.exception_functions[1].end, 0x1200);
        assert_eq!(info.exception_unwind.len(), 2);
        assert_eq!(info.exception_unwind[0].unwind_info.version, 1);
        assert!(info.exception_unwind[0].unwind_info.codes.is_empty());
        assert_eq!(info.tls_callbacks, vec![0x1000]);
    }

    #[test]
    fn section_lookup_and_flags() {
        let info = parse_bytes(PathBuf::from("demo.dll"), &synthetic_pe64()).unwrap();
        let s = &info.sections[0];
        assert!(s.contains_rva(0x1000));
        assert!(s.contains_rva(0x15ff));
        assert!(s.contains_rva(0x2000));
        assert!(!s.contains_rva(0x3300));
        assert!(s.is_executable());
        assert!(s.is_readable());
    }
}
