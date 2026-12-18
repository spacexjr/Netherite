//! Explicit-failure stubs for every imported symbol.
//!
//! The loader cannot honestly resolve `KERNEL32!CreateFiber` or
//! `MSVCP140!…` to anything yet. Instead of leaving the IAT empty (which would
//! crash on a wild jump) or pointing it at a fake success, this module builds
//! one tiny x86-64 stub per import:
//!
//! ```text
//! mov rdi, <StubRecord*>   ; 48 BF imm64
//! mov rax, <handler>       ; 48 B8 imm64
//! jmp rax                  ; FF E0
//! ```
//!
//! When the Windows code calls that slot, the handler prints
//! `UNIMPLEMENTED import <library>!<symbol>` with the call count and aborts.
//! It never returns a fabricated `S_OK`. `rcx/rdx/r8/r9` and the stack are
//! preserved; only the non-volatile `rdi` is clobbered, which is safe because
//! the handler does not return.
//!
//! The table must stay alive for as long as the image can execute.
//!
//! provenance: reimplemented — evidence: `MISSING.md` §2/§3,
//! `analysis/reports/exe-xbl-thunks.tsv`, AMD64 calling convention.

use pe_analyzer::{ImportedFunction, PeInfo};
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

const PAGE_SIZE: usize = 0x1000;
/// Bytes per stub: 10 + 10 + 2, rounded up for alignment.
const STUB_STRIDE: usize = 32;

const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const PROT_EXEC: i32 = 4;
const MAP_PRIVATE: i32 = 0x02;
const MAP_ANONYMOUS: i32 = 0x20;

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

/// Data each generated stub passes to the shared handler.
#[repr(C)]
struct StubRecord {
    library: *const c_char,
    symbol: *const c_char,
    calls: AtomicU64,
    delay_load: bool,
}

#[derive(Debug)]
pub enum StubError {
    Map { what: &'static str, reason: String },
    Overflow(String),
}

impl fmt::Display for StubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StubError::Map { what, reason } => write!(f, "{what}: {reason}"),
            StubError::Overflow(m) => write!(f, "stub table overflow: {m}"),
        }
    }
}

impl std::error::Error for StubError {}

pub type Result<T> = std::result::Result<T, StubError>;

/// Executable table of explicit-failure import stubs.
pub struct ImportStubs {
    code: *mut u8,
    code_len: usize,
    /// Owns the C strings `records` point into. Kept alive with the table.
    _names: Vec<CString>,
    records: Vec<StubRecord>,
    /// IAT RVA → index into `code` / `records`.
    by_iat: HashMap<u32, usize>,
}

impl ImportStubs {
    /// Build a stub for every import with a usable IAT slot.
    ///
    /// Zero imports produce an empty table (no allocation).
    pub fn build(info: &PeInfo) -> Result<Self> {
        let mut names: Vec<CString> = Vec::new();
        let mut by_iat: HashMap<u32, usize> = HashMap::new();
        let mut slots: Vec<(u32, usize, bool)> = Vec::new();

        for library in &info.imports {
            for function in &library.functions {
                if function.iat_rva == 0 {
                    continue;
                }
                let index = slots.len();
                names.push(c_string(&library.name));
                names.push(c_string(&function.display()));
                slots.push((function.iat_rva, index, library.delay_load));
                by_iat.insert(function.iat_rva, index);
            }
        }

        if slots.is_empty() {
            return Ok(Self {
                code: std::ptr::null_mut(),
                code_len: 0,
                _names: names,
                records: Vec::new(),
                by_iat,
            });
        }

        let len = slots
            .len()
            .checked_mul(STUB_STRIDE)
            .ok_or_else(|| StubError::Overflow("stub count × stride".into()))?;
        let code_len = len.div_ceil(PAGE_SIZE) * PAGE_SIZE;

        // SAFETY: anonymous private mapping; failure is checked for MAP_FAILED.
        let code = unsafe {
            mmap(
                std::ptr::null_mut(),
                code_len,
                PROT_READ | PROT_WRITE,
                MAP_PRIVATE | MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if code as isize == -1 {
            return Err(StubError::Map {
                what: "mmap(stubs)",
                reason: std::io::Error::last_os_error().to_string(),
            });
        }

        // Names are complete and never mutated again, so the pointers below
        // stay valid for the lifetime of the table.
        let mut records: Vec<StubRecord> = Vec::with_capacity(slots.len());
        for (index, (_, slot_index, delay_load)) in slots.iter().enumerate() {
            debug_assert_eq!(index, *slot_index);
            records.push(StubRecord {
                library: names[index * 2].as_ptr(),
                symbol: names[index * 2 + 1].as_ptr(),
                calls: AtomicU64::new(0),
                delay_load: *delay_load,
            });
        }

        for (index, record) in records.iter().enumerate() {
            // SAFETY: `index` is inside the mapping and each slot is written
            // exactly once before the region becomes read-only.
            unsafe {
                write_stub(
                    code.cast::<u8>().add(index * STUB_STRIDE),
                    record as *const StubRecord as u64,
                    unimplemented_import as *const () as u64,
                );
            }
        }

        // SAFETY: the mapping was just filled and is no longer written.
        if unsafe { mprotect(code.cast(), code_len, PROT_READ | PROT_EXEC) } != 0 {
            let reason = std::io::Error::last_os_error().to_string();
            // SAFETY: `code` is the mapping created above.
            unsafe { munmap(code.cast(), code_len) };
            return Err(StubError::Map {
                what: "mprotect(stubs)",
                reason,
            });
        }

        Ok(Self {
            code: code.cast(),
            code_len,
            _names: names,
            records,
            by_iat,
        })
    }

    /// Resolver for [`crate::MappedImage::map`].
    pub fn resolve(&self, _library: &str, function: &ImportedFunction) -> Option<u64> {
        let index = *self.by_iat.get(&function.iat_rva)?;
        Some(self.address(index))
    }

    /// Absolute address of stub `index`.
    pub fn address(&self, index: usize) -> u64 {
        self.code as u64 + (index * STUB_STRIDE) as u64
    }

    /// Number of stubs generated.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// How many stubs belong to delay-loaded libraries.
    pub fn delay_load_count(&self) -> usize {
        self.records.iter().filter(|r| r.delay_load).count()
    }

    /// Calls observed for one stub (useful in tests/diagnostics).
    pub fn call_count(&self, index: usize) -> Option<u64> {
        self.records
            .get(index)
            .map(|r| r.calls.load(Ordering::Relaxed))
    }

    /// `(library, symbol, delay_load)` for one stub.
    pub fn describe(&self, index: usize) -> Option<(&str, &str, bool)> {
        let record = self.records.get(index)?;
        let library = unsafe { CStr::from_ptr(record.library) }.to_str().ok()?;
        let symbol = unsafe { CStr::from_ptr(record.symbol) }.to_str().ok()?;
        Some((library, symbol, record.delay_load))
    }
}

impl Drop for ImportStubs {
    fn drop(&mut self) {
        if !self.code.is_null() && self.code_len > 0 {
            // SAFETY: the range was returned by `mmap` and is owned here.
            unsafe {
                munmap(self.code.cast(), self.code_len);
            }
        }
    }
}

/// `mov rdi, imm64; mov rax, imm64; jmp rax`, padded with `int3`.
///
/// # Safety
///
/// `out` must point to at least [`STUB_STRIDE`] writable bytes.
unsafe fn write_stub(out: *mut u8, record: u64, handler: u64) {
    let mut bytes = [0xCCu8; STUB_STRIDE];
    bytes[0] = 0x48;
    bytes[1] = 0xBF; // mov rdi, imm64
    bytes[2..10].copy_from_slice(&record.to_le_bytes());
    bytes[10] = 0x48;
    bytes[11] = 0xB8; // mov rax, imm64
    bytes[12..20].copy_from_slice(&handler.to_le_bytes());
    bytes[20] = 0xFF;
    bytes[21] = 0xE0; // jmp rax
                      // SAFETY: caller guaranteed `out` has STUB_STRIDE writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, STUB_STRIDE);
    }
}

/// Shared handler: report the missing API and abort.
extern "C" fn unimplemented_import(record: *const StubRecord) -> ! {
    // SAFETY: stubs only ever pass pointers to records owned by a live table.
    let record = unsafe { &*record };
    let calls = record.calls.fetch_add(1, Ordering::Relaxed) + 1;
    // SAFETY: the pointers come from live `CString`s owned by the table.
    let library = unsafe { CStr::from_ptr(record.library) }.to_string_lossy();
    let symbol = unsafe { CStr::from_ptr(record.symbol) }.to_string_lossy();
    let kind = if record.delay_load {
        " (delay-load)"
    } else {
        ""
    };
    eprintln!("[netherite] UNIMPLEMENTED import {library}!{symbol}{kind} (call #{calls})");
    eprintln!("[netherite] refusing to return a fabricated success; aborting");
    let _ = std::io::Write::flush(&mut std::io::stderr());
    std::process::abort();
}

fn c_string(value: &str) -> CString {
    CString::new(value)
        .unwrap_or_else(|_| CString::new(value.replace('\0', "?")).expect("sanitized string"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MappedImage;
    use pe_analyzer::{ImportLibrary, Section};
    use std::path::PathBuf;

    fn sample_info() -> PeInfo {
        PeInfo {
            path: PathBuf::from("<stub-sample>"),
            file_size: 0x400,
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
                raw_offset: 0,
                raw_size: 0,
                characteristics: 0x6000_0020,
            }],
            data_directories: Vec::new(),
            imports: vec![
                ImportLibrary {
                    name: "KERNEL32.dll".into(),
                    delay_load: false,
                    functions: vec![ImportedFunction {
                        name: Some("GetTickCount".into()),
                        ordinal: None,
                        iat_rva: 0x1100,
                    }],
                },
                ImportLibrary {
                    name: "WS2_32.dll".into(),
                    delay_load: true,
                    functions: vec![ImportedFunction {
                        name: None,
                        ordinal: Some(116),
                        iat_rva: 0x1108,
                    }],
                },
            ],
            exports: Vec::new(),
            export_name: None,
            tls_present: false,
            tls: None,
            exception_functions: Vec::new(),
            exception_unwind: Vec::new(),
            tls_callbacks: Vec::new(),
            relocation_count: 0,
            relocations: Vec::new(),
        }
    }

    fn file_bytes() -> Vec<u8> {
        let mut file = vec![0u8; 0x400];
        file[..2].copy_from_slice(b"MZ");
        file
    }

    #[test]
    fn builds_one_stub_per_import_and_patches_the_iat() {
        let info = sample_info();
        let stubs = ImportStubs::build(&info).expect("build stubs");
        assert_eq!(stubs.len(), 2);
        assert_eq!(stubs.delay_load_count(), 1);
        assert_eq!(
            stubs.describe(0),
            Some(("KERNEL32.dll", "GetTickCount", false))
        );
        assert_eq!(stubs.describe(1), Some(("WS2_32.dll", "#116", true)));

        let first = stubs
            .resolve("KERNEL32.dll", &info.imports[0].functions[0])
            .unwrap();
        let second = stubs
            .resolve("WS2_32.dll", &info.imports[1].functions[0])
            .unwrap();
        assert_ne!(first, second);
        assert_eq!(first, stubs.address(0));

        // Generated code: mov rdi, imm64 / mov rax, imm64 / jmp rax.
        // SAFETY: the stub address points into the live executable mapping.
        let code = unsafe { std::slice::from_raw_parts(first as *const u8, 22) };
        assert_eq!(&code[0..2], &[0x48, 0xBF]);
        assert_eq!(&code[10..12], &[0x48, 0xB8]);
        assert_eq!(&code[20..22], &[0xFF, 0xE0]);

        let image = MappedImage::map(&info, &file_bytes(), |lib, f| stubs.resolve(lib, f))
            .expect("map with stubs");
        assert_eq!(image.imports().unresolved.len(), 0);
        assert_eq!(image.imports().patched, 2);
        assert_eq!(image.read_u64(0x1100), Some(first));
        assert_eq!(image.read_u64(0x1108), Some(second));
    }

    #[test]
    fn unknown_iat_slot_returns_none() {
        let info = sample_info();
        let stubs = ImportStubs::build(&info).expect("build stubs");
        let unknown = ImportedFunction {
            name: Some("NotImported".into()),
            ordinal: None,
            iat_rva: 0x9999,
        };
        assert_eq!(stubs.resolve("KERNEL32.dll", &unknown), None);
    }

    /// Child process: calls the stub and must die on SIGABRT.
    #[test]
    #[ignore = "spawned by calling_a_stub_aborts_and_names_the_symbol"]
    fn child_calls_stub_and_aborts() {
        let info = sample_info();
        let stubs = ImportStubs::build(&info).expect("build stubs");
        let address = stubs
            .resolve("KERNEL32.dll", &info.imports[0].functions[0])
            .unwrap();
        // SAFETY: the address is an executable stub that never returns.
        let stub: extern "C" fn() = unsafe { std::mem::transmute(address) };
        stub();
    }

    #[test]
    fn calling_a_stub_aborts_and_names_the_symbol() {
        let exe = std::env::current_exe().expect("test binary path");
        let output = std::process::Command::new(exe)
            .args([
                "--exact",
                "stubs::tests::child_calls_stub_and_aborts",
                "--ignored",
                "--nocapture",
            ])
            .output()
            .expect("spawn child test");

        assert!(!output.status.success(), "child must not succeed");
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(output.status.signal(), Some(6), "child must die on SIGABRT");
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("UNIMPLEMENTED import KERNEL32.dll!GetTickCount"),
            "missing diagnostic, stderr was:\n{stderr}"
        );
    }
}
