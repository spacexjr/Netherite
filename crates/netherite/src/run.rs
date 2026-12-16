//! `netherite-run` — map the original PE into this process and stop at the
//! entry point.
//!
//! This is the phase 6 milestone: the untouched `Minecraft.Windows.exe` is
//! parsed, laid out, relocated for the address the kernel gives it, and its IAT
//! is examined. Nothing is executed yet because a Windows PE needs a TEB/PEB
//! and a complete kernel32/GDK import table; every unresolved import is
//! reported instead of being replaced by a fake address.
//!
//! Usage: `netherite-run [--game-dir DIR] [--all-imports]`

use pe_loader::{ImportStubs, MappedImage};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use win32_runtime::NativeImports;

mod segv;

extern "C" {
    fn mprotect(addr: usize, len: usize, prot: i32) -> i32;
}
fn libc_mprotect(addr: usize, len: usize, prot: i32) {
    unsafe { mprotect(addr, len, prot); }
}

const GAME_MARKER: &str = "Minecraft.Windows.exe";
const GAME_DIR_ENV: &str = "NETHERITE_GAME_DIR";
const DEFAULT_TARGET: &str = "./Minecraft26.63GDK";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        usage();
        return;
    }
    let all_imports = args.iter().any(|a| a == "--all-imports");
    let no_stubs = args.iter().any(|a| a == "--no-stubs");
    let enter = args.iter().any(|a| a == "--enter");
    let explicit = flag_value(&args, "--game-dir");

    let Some(dir) = resolve_game_dir(explicit.as_deref()) else {
        eprintln!(
            "could not find a game folder containing {GAME_MARKER}.\n\
             Tried --game-dir, ${GAME_DIR_ENV}, the executable directory, the \
             current directory and {DEFAULT_TARGET}."
        );
        std::process::exit(1);
    };
    if enter && no_stubs {
        eprintln!("refusing --enter with --no-stubs: unresolved imports would be executed");
        std::process::exit(2);
    }
    let exe = dir.join(GAME_MARKER);

    println!("netherite-run — map the original PE, stop before execution\n");
    println!("target: {}", exe.display());

    let info = match pe_analyzer::parse_file(&exe) {
        Ok(info) => info,
        Err(e) => {
            eprintln!("cannot parse {}: {e}", exe.display());
            std::process::exit(1);
        }
    };
    let file = match std::fs::read(&exe) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("cannot read {}: {e}", exe.display());
            std::process::exit(1);
        }
    };

    println!(
        "parsed: {} {} ({} bytes, {} sections, {} imported functions from {} libraries)",
        info.machine_name(),
        info.subsystem_name(),
        info.file_size,
        info.sections.len(),
        info.total_imported_functions(),
        info.imports.len()
    );

    // Build one explicit-failure stub per import. A patched slot never points
    // at a fake success: calling it logs the symbol and aborts.
    let stubs = if no_stubs {
        None
    } else {
        match ImportStubs::build(&info) {
            Ok(stubs) => Some(stubs),
            Err(e) => {
                eprintln!("cannot build import stubs: {e}");
                std::process::exit(1);
            }
        }
    };

    let native = NativeImports::new();
    let mut implemented = 0usize;
    let mut trapped = 0usize;
    let mapped = match MappedImage::map(&info, &file, |library, function| {
        // A real implementation wins over the explicit-failure stub.
        let library_lower = library.to_ascii_lowercase();
        // Handle libraryloader api-set DLLs: when LoadLibraryA/W is requested
        // from api-ms-win-core-libraryloader-*, use the runtime's own
        // LoadLibraryA/W implementation so the PE can continue loading DLLs.
        if library_lower.starts_with("api-ms-win-core-libraryloader-") {
            if let Some(symbol) = function.name.as_deref() {
                if symbol == "LoadLibraryA" || symbol == "LoadLibraryW" {
                    eprintln!(
                        "[run.rs resolver] libraryloader LoadLibrary, attempting native.resolve"
                    );
                    // Fall through to native.resolve which handles libraryloader
                    // after our fix to NativeImports::resolve in win32-runtime
                    if let Some(address) = native.resolve(library, symbol) {
                        implemented += 1;
                        eprintln!(
                            "[run.rs resolver] native.resolve returned Some({:#x})",
                            address
                        );
                        return Some(address);
                    }
                }
            }
        }
        if let Some(symbol) = function.name.as_deref() {
            eprintln!(
                "[run.rs resolver] about to call native.resolve, symbol={}",
                symbol
            );
            if let Some(address) = native.resolve(library, symbol) {
                implemented += 1;
                eprintln!(
                    "[run.rs resolver] native.resolve returned Some({:#x})",
                    address
                );
                return Some(address);
            } else {
                eprintln!("[run.rs resolver] native.resolve returned None");
            }
        } else if let Some(ordinal) = function.ordinal {
            // Ordinal-only imports (e.g. `WS2_32.dll!#8`) have no name; resolve
            // them through the dedicated ordinal table.
            if let Some(address) = native.resolve_ordinal(library, ordinal) {
                implemented += 1;
                return Some(address);
            }
        } else {
            eprintln!("[run.rs resolver] function.name is None");
        }
        let stub = stubs
            .as_ref()
            .and_then(|stubs| stubs.resolve(library, function));
        if stub.is_some() {
            trapped += 1;
        }
        stub
    }) {
        Ok(mapped) => mapped,
        Err(e) => {
            eprintln!("mapping failed: {e}");
            std::process::exit(1);
        }
    };

    println!("\n## Mapping\n");
    println!("preferred base: 0x{:x}", mapped.layout().preferred_base);
    println!("mapped base:    0x{:x}", mapped.base());
    println!(
        "relocated:      {}",
        if mapped.was_relocated() { "yes" } else { "no" }
    );
    println!("image size:     {} bytes", mapped.size());
    println!(
        "entry point:    0x{:x} (RVA 0x{:x})",
        mapped.entry_point(),
        mapped.layout().entry_point_rva
    );

    println!("\n## Section protections\n");
    println!("| range | name | bytes | flags |");
    println!("|---|---|---|---|");
    for protection in mapped.protections() {
        println!(
            "| 0x{:x} | {} | {} | {} |",
            protection.start,
            protection.name,
            protection.len,
            flags(protection)
        );
    }

    println!("\n## Imports\n");
    println!(
        "patched: {}  unresolved: {}",
        mapped.imports().patched,
        mapped.imports().unresolved.len()
    );
    if let Some(stubs) = &stubs {
        println!(
            "trap stubs: {} (implemented: {}, delay-load: {})",
            trapped,
            implemented,
            stubs.delay_load_count()
        );
        if implemented > 0 {
            let names: Vec<&str> = native.symbols().collect();
            println!("real implementations: {}", names.join(", "));
        }
        println!(
            "every remaining patched slot points to a stub that prints \
             `UNIMPLEMENTED import <library>!<symbol>` and aborts on the first call"
        );
    }

    if !mapped.imports().unresolved.is_empty() {
        let mut by_library: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for missing in &mapped.imports().unresolved {
            by_library
                .entry(missing.library.as_str())
                .or_default()
                .push(missing.symbol.as_str());
        }
        println!("\n| library | unresolved | first symbols |");
        println!("|---|---|---|");
        for (library, symbols) in &by_library {
            let shown: Vec<&str> = if all_imports {
                symbols.clone()
            } else {
                symbols.iter().take(3).copied().collect()
            };
            println!(
                "| {} | {} | {}{} |",
                library,
                symbols.len(),
                shown.join(", "),
                if !all_imports && symbols.len() > shown.len() {
                    ", …"
                } else {
                    ""
                }
            );
        }
    }

    println!(
        "\nexecution not attempted: the Windows runtime (kernel32, CRT, GDK) \
         and the TEB/PEB are not implemented yet.\n\
         The image is mapped, relocated and protected; jumping to 0x{:x} is the \
         next phase (see docs/limitations.md).",
        mapped.entry_point()
    );

    if enter {
        // The original app expects its working directory to be the install
        // folder (relative paths such as `.data/bootstrap.json`).
        let _ = std::env::set_current_dir(&dir);
        println!("\n## Entering (experimental)\n");
        println!(
            "calling entry point 0x{:x}; the first unimplemented import will \
             print its symbol and abort",
            mapped.entry_point()
        );
        let _ = std::io::stdout().flush();
        win32_runtime::argv::set_command_line(&exe.to_string_lossy());
        win32_runtime::library::set_main_module(mapped.base() as usize);
        segv::install(mapped.base());
        match win32_runtime::teb::install(mapped.base()) {
            Ok(teb) => println!("TEB installed at 0x{teb:x} (gs base)"),
            Err(e) => {
                eprintln!("cannot install TEB/PEB: {e}");
                std::process::exit(1);
            }
        }
        if let Some(tls) = &info.tls {
            let preferred = info.image_base;
            let rva_of = |va: u64| {
                va.checked_sub(preferred)
                    .and_then(|rva| u32::try_from(rva).ok())
            };
            let initial = match (
                rva_of(tls.start_address_of_raw_data),
                rva_of(tls.end_address_of_raw_data),
            ) {
                (Some(start), Some(end)) if end >= start => {
                    match mapped.read_bytes(start, (end - start) as usize) {
                        Some(bytes) => bytes.to_vec(),
                        None => {
                            eprintln!("TLS template range is outside the mapped image");
                            std::process::exit(1);
                        }
                    }
                }
                _ => Vec::new(),
            };
            let index_address =
                rva_of(tls.address_of_index).map(|rva| mapped.base() + u64::from(rva));
            let callbacks: Vec<u64> = info
                .tls_callbacks
                .iter()
                .map(|rva| mapped.base() + u64::from(*rva))
                .collect();
            match win32_runtime::tls::install(
                mapped.base(),
                &initial,
                tls.size_of_zero_fill as usize,
                index_address,
                &callbacks,
            ) {
                Ok(()) => println!(
                    "TLS installed: {} template bytes, {} zero-fill, {} callback(s)",
                    initial.len(),
                    tls.size_of_zero_fill,
                    callbacks.len()
                ),
                Err(e) => {
                    eprintln!("cannot install TLS: {e}");
                    std::process::exit(1);
                }
            }
        }
        // SAFETY: imports are patched with explicit-failure stubs, so any
        // Windows dependency fails loudly instead of jumping to garbage.

        let code = unsafe { mapped.call_entry() };
        println!("entry point returned {code} (0x{code:x})");
    }
}

fn flags(protection: &pe_loader::Protection) -> String {
    let mut out = String::with_capacity(3);
    out.push(if protection.read { 'r' } else { '-' });
    out.push(if protection.write { 'w' } else { '-' });
    out.push(if protection.execute { 'x' } else { '-' });
    out
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .filter(|v| !v.starts_with("--"))
        .cloned()
}

fn resolve_game_dir(explicit: Option<&str>) -> Option<PathBuf> {
    if let Some(dir) = explicit {
        let path = PathBuf::from(dir);
        return path.join(GAME_MARKER).is_file().then_some(path);
    }
    if let Some(dir) = std::env::var_os(GAME_DIR_ENV) {
        let path = PathBuf::from(dir);
        if path.join(GAME_MARKER).is_file() {
            return Some(path);
        }
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        if dir.join(GAME_MARKER).is_file() {
            return Some(dir);
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join(GAME_MARKER).is_file() {
            return Some(cwd);
        }
    }
    let default = PathBuf::from(DEFAULT_TARGET);
    default.join(GAME_MARKER).is_file().then_some(default)
}

fn usage() {
    println!(
        "netherite-run — map the original Minecraft PE and stop at the entry point\n\n\
         USAGE:\n  netherite-run [--game-dir DIR] [--all-imports] [--no-stubs] [--enter]\n\n\
         OPTIONS:\n\
           --game-dir DIR   Folder containing {GAME_MARKER}\n\
           --all-imports    List every unresolved symbol instead of the first 3\n\
           --no-stubs       Do not patch imports with explicit-failure stubs\n\
           --enter          Call the entry point (experimental; the first\n\
                            unimplemented import aborts)\n\
           -h, --help       Show this help\n\n\
         By default every import is patched with a stub that logs the symbol\n\
         and aborts if called; no slot receives a fabricated success.\n\n\
         The folder is discovered from --game-dir, ${GAME_DIR_ENV}, the\n\
         executable directory, the current directory, then {DEFAULT_TARGET}."
    );
}
