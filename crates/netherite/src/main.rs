//! `netherite` CLI — Phase 1/3 prototype.
//!
//! Commands: doctor, analyze [--deep], report, build, test, launch.
//! No external crates: only std + the in-repo analyzers.

use dependency_analyzer::{build_graph, classify, file_name, priority, Category};
use pe_analyzer::{parse_file, PeInfo};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

mod saves;

/// Development checkout location, used only when no real game folder is found.
const DEFAULT_TARGET: &str = "./Minecraft26.63GDK";
const ANALYSIS_DIR: &str = "analysis";
/// The original game executable identifies a Minecraft GDK installation.
const GAME_MARKER: &str = "Minecraft.Windows.exe";
/// Environment override for the game folder (same value as `--game-dir`).
const GAME_DIR_ENV: &str = "NETHERITE_GAME_DIR";
/// Name of the port binary once installed inside the game folder.
const GAME_BINARY: &str = "netherite";
/// Prefix of the port's own shared libraries that sit next to the binary and
/// are resolved through `$ORIGIN`. Original Windows DLLs are never loaded.
const PORT_LIB_PREFIX: &str = "libnetherite_";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let game_dir_arg = flag_value(&args, "--game-dir");
    let code = match args.first().map(String::as_str) {
        Some("doctor") => doctor(game_dir_arg.as_deref()),
        Some("analyze") => {
            let deep = args.iter().any(|a| a == "--deep");
            let path = args
                .iter()
                .skip(1)
                .find(|a| !a.starts_with("--") && !is_flag_value(&args, a))
                .cloned();
            match path.or(game_dir_arg) {
                Some(p) => analyze(Path::new(&p), deep),
                None => {
                    eprintln!("{}", no_game_dir_message());
                    1
                }
            }
        }
        Some("saves") => saves_cmd(game_dir_arg.as_deref(), &args),
        Some("login") => auth_login(game_dir_arg.as_deref()),
        Some("logout") => auth_logout(game_dir_arg.as_deref()),
        Some("refresh") => auth_refresh(game_dir_arg.as_deref()),
        Some("session") => auth_session(game_dir_arg.as_deref()),
        Some("accounts") => auth_accounts(game_dir_arg.as_deref(), &args),
        Some("report") => report(),
        Some("config") => config_cmd(game_dir_arg.as_deref(), &args),
        Some("version") => version_cmd(game_dir_arg.as_deref(), &args),
        Some("release") => release_cmd(game_dir_arg.as_deref(), &args),
        Some("build") => build(),
        Some("test") => test(),
        Some("launch") => launch(game_dir_arg.as_deref()),
        Some("help") | Some("-h") | Some("--help") | None => {
            usage();
            0
        }
        Some(other) => {
            eprintln!("unknown command: {other}\n");
            usage();
            2
        }
    };
    std::process::exit(code);
}

fn usage() {
    println!(
        "netherite — native Linux port tooling for Minecraft 26.63 GDK\n\n\
         USAGE:\n  netherite <COMMAND> [ARGS]\n\n\
         The game folder is discovered automatically (the directory containing\n\
         Minecraft.Windows.exe), in this order: --game-dir, $NETHERITE_GAME_DIR,\n\
         the directory of this executable, the current directory, ./Minecraft26.63GDK.\n\n\
         COMMANDS:\n\
           doctor [--game-dir DIR]    Check toolchain, Ghidra, dependencies and the game folder\n\
           analyze [--deep] [DIR]     Parse PE/COFF modules and write reports\n\
           saves [--init] [--create]  Show/initialize GAME_DIR/saves.json\n           login                      Authenticate Microsoft/Xbox/Minecraft\n           logout                     Remove the active account locally\n           refresh                    Refresh Microsoft/Xbox/Minecraft tokens\n           session                    Validate/refresh the active Minecraft session\n           accounts [--current]       List accounts or show active account\n           accounts --use XUID        Select an account as active\n           report                     Show the current compatibility summary\n\
           config [validate]          Show/validate Netherite.toml\n\
           version [set V] [sync|release]  Show/set/sync/version-release metadata\n\
           release [--output PATH]    Generate dist/release.json metadata\n\
           build                      Build native components / check dist\n\
           test                       Run the workspace test suite\n\
           launch [--game-dir DIR]    Run dist/netherite (or <game-dir>/netherite)\n"
    );
}

// ---------------------------------------------------------------------------
// Microsoft / Xbox account management
// ---------------------------------------------------------------------------

fn auth_game_dir(explicit: Option<&str>) -> Option<PathBuf> {
    if let Some(dir) = explicit {
        return Some(PathBuf::from(dir));
    }
    if let Some(dir) = std::env::var_os(GAME_DIR_ENV) {
        return Some(PathBuf::from(dir));
    }
    resolve_game_dir(None).or_else(|| Some(PathBuf::from(".")))
}

fn auth_login(explicit: Option<&str>) -> i32 {
    let Some(dir) = auth_game_dir(explicit) else {
        eprintln!("GAME_DIR não encontrado");
        return 1;
    };
    let client_id = xbox_auth::configured_client_id();
    let tenant = xbox_auth::configured_authority();
    println!(
        "Autenticação Microsoft/Xbox para GAME_DIR: {}",
        dir.display()
    );
    match xbox_auth::login_and_store(&dir, &client_id, &tenant) {
        Ok(a) => {
            println!(
                "Login concluído: {} (XUID {})",
                a.gamertag.as_deref().unwrap_or("gamertag indisponível"),
                a.xuid
            );
            println!(
                "Perfil Minecraft: {}",
                a.minecraft_profile_name
                    .as_deref()
                    .unwrap_or("indisponível")
            );
            println!(
                "Entitlements Minecraft: {} item(ns).",
                a.entitlements.as_ref().map_or(0, Vec::len)
            );
            0
        }
        Err(e) => {
            eprintln!("Falha na autenticação: {e}");
            1
        }
    }
}

fn auth_logout(explicit: Option<&str>) -> i32 {
    let dir = auth_game_dir(explicit).unwrap_or_else(|| PathBuf::from("."));
    match xbox_auth::logout_active(&dir) {
        Ok(()) => {
            println!("Conta ativa removida localmente; demais contas preservadas. Tokens não foram revogados remotamente.");
            0
        }
        Err(e) => {
            eprintln!("Logout falhou: {e}");
            1
        }
    }
}

fn auth_refresh(explicit: Option<&str>) -> i32 {
    let dir = auth_game_dir(explicit).unwrap_or_else(|| PathBuf::from("."));
    match xbox_auth::refresh_active_account(&dir, &xbox_auth::configured_client_id()) {
        Ok(account) => {
            println!(
                "Tokens renovados para {} (XUID {}).",
                account
                    .gamertag
                    .as_deref()
                    .unwrap_or("gamertag indisponível"),
                account.xuid
            );
            0
        }
        Err(error) => {
            eprintln!("Não foi possível renovar a sessão: {error}");
            1
        }
    }
}

fn auth_session(explicit: Option<&str>) -> i32 {
    let dir = auth_game_dir(explicit).unwrap_or_else(|| PathBuf::from("."));
    match xbox_auth::ensure_minecraft_session(&dir, &xbox_auth::configured_client_id()) {
        Ok(account) => {
            println!(
                "Sessão Minecraft válida: {} (XUID {}).",
                account
                    .minecraft_profile_name
                    .as_deref()
                    .unwrap_or("perfil sem nome"),
                account.xuid
            );
            println!(
                "Entitlements Minecraft: {} item(ns).",
                account.entitlements.as_ref().map_or(0, Vec::len)
            );
            0
        }
        Err(error) => {
            eprintln!("Sessão Minecraft indisponível: {error}");
            1
        }
    }
}

fn auth_accounts(explicit: Option<&str>, args: &[String]) -> i32 {
    let dir = auth_game_dir(explicit).unwrap_or_else(|| PathBuf::from("."));
    if let Some(xuid) = flag_value(args, "--use") {
        return match xbox_auth::select_account(&dir, &xuid) {
            Ok(account) => {
                println!(
                    "Conta ativa: {} (XUID {}).",
                    account
                        .gamertag
                        .as_deref()
                        .unwrap_or("gamertag indisponível"),
                    account.xuid
                );
                0
            }
            Err(error) => {
                eprintln!("Não foi possível selecionar a conta: {error}");
                1
            }
        };
    }
    match xbox_auth::account_summaries(&dir) {
        Ok(accounts) => {
            if args.iter().any(|arg| arg == "--current") {
                match accounts.iter().find(|account| account.active) {
                    Some(account) => {
                        println!(
                            "Conta ativa: {} (XUID {}).",
                            account
                                .gamertag
                                .as_deref()
                                .unwrap_or("gamertag indisponível"),
                            account.xuid
                        );
                        println!(
                            "Perfil Minecraft: {}",
                            account
                                .minecraft_profile_name
                                .as_deref()
                                .unwrap_or("indisponível")
                        );
                        println!(
                            "Entitlement Minecraft: {}",
                            if account.minecraft_owned {
                                "presente"
                            } else {
                                "não confirmado"
                            }
                        );
                    }
                    None => {
                        println!("Nenhuma conta ativa.");
                        return 1;
                    }
                }
            } else if accounts.is_empty() {
                println!("Nenhuma conta registrada.");
            } else {
                for account in accounts {
                    println!(
                        "{} {} — XUID {} — Minecraft: {}",
                        if account.active { "*" } else { " " },
                        account
                            .gamertag
                            .as_deref()
                            .unwrap_or("gamertag indisponível"),
                        account.xuid,
                        account
                            .minecraft_profile_name
                            .as_deref()
                            .unwrap_or("sem perfil")
                    );
                }
            }
            0
        }
        Err(error) => {
            eprintln!("Não foi possível ler account.json: {error}");
            1
        }
    }
}

// ---------------------------------------------------------------------------
// configuration / version
// ---------------------------------------------------------------------------

fn project_root() -> std::path::PathBuf {
    // Walk up from cwd to find Netherite.toml.
    let mut dir = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    loop {
        if dir.join("Netherite.toml").is_file() {
            return dir;
        }
        if !dir.pop() {
            return std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        }
    }
}

fn config_cmd(_game_dir: Option<&str>, args: &[String]) -> i32 {
    let root = project_root();
    if args.iter().any(|a| a == "validate" || a == "--validate") {
        match config::load(&root) {
            Ok(cfg) => {
                println!("configuration valid");
                println!("  project: {} {}", cfg.project.name, cfg.project.version);
                println!("  build: {} ({})", cfg.build.profile, cfg.build.target);
                println!("  gdk: {}", cfg.paths.gdk);
                0
            }
            Err(e) => {
                eprintln!("configuration invalid: {e}");
                1
            }
        }
    } else {
        match config::load(&root) {
            Ok(cfg) => {
                println!("{}", toml::to_string_pretty(&cfg).unwrap_or_default());
                0
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        }
    }
}

fn version_cmd(_game_dir: Option<&str>, args: &[String]) -> i32 {
    let root = project_root();
    if let Some(v) = flag_value(args, "set") {
        // Update Netherite.toml version.
        let path = root.join("Netherite.toml");
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        let mut cfg: config::Config = match toml::from_str(&text) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        cfg.project.version = v.clone();
        let out = match toml::to_string_pretty(&cfg) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        if std::fs::write(&path, out).is_err() {
            eprintln!("failed to write {}", path.display());
            return 1;
        }
        println!("version set to {v}");
        if args.iter().any(|a| a == "--sync") {
            if let Err(e) = config::sync_resource_pack_version(&root, &v) {
                eprintln!("sync failed: {e}");
                return 1;
            }
            println!("resource pack synced");
        }
        return 0;
    }
    if args.iter().any(|a| a == "release" || a == "--release") {
        let git = git_commit();
        let out = flag_value(args, "--output").or_else(|| flag_value(args, "-o"));
        let out_path = out.as_deref().map(std::path::Path::new);
        match config::write_release_metadata(&root, out_path, git.as_deref()) {
            Ok(p) => {
                println!("release metadata written: {}", p.display());
                return 0;
            }
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    }
    if args.iter().any(|a| a == "sync" || a == "--sync") {
        let cfg = match config::load(&root) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        if let Err(e) = config::sync_resource_pack_version(&root, &cfg.project.version) {
            eprintln!("{e}");
            return 1;
        }
        println!("resource pack synced to {}", cfg.project.version);
        return 0;
    }
    // show
    match config::load(&root) {
        Ok(cfg) => {
            println!("{}", cfg.project.version);
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

// ---------------------------------------------------------------------------
// release metadata
// ---------------------------------------------------------------------------

fn release_cmd(_game_dir: Option<&str>, args: &[String]) -> i32 {
    let root = project_root();
    let git = git_commit();
    let out = flag_value(args, "--output").or_else(|| flag_value(args, "-o"));
    let out_path = out.as_deref().map(std::path::Path::new);
    match config::write_release_metadata(&root, out_path, git.as_deref()) {
        Ok(p) => {
            println!("release metadata written: {}", p.display());
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

fn git_commit() -> Option<String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

// ---------------------------------------------------------------------------
// game folder discovery
// ---------------------------------------------------------------------------

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .filter(|v| !v.starts_with("--"))
        .cloned()
}

fn is_flag_value(args: &[String], candidate: &str) -> bool {
    args.iter()
        .enumerate()
        .any(|(i, a)| a.starts_with("--") && args.get(i + 1).is_some_and(|v| v == candidate))
}

fn is_game_dir(path: &Path) -> bool {
    path.join(GAME_MARKER).is_file()
}

/// Locate the game installation. The port binary lives *inside* the game
/// folder next to the untouched original files, so the executable's own
/// directory is the primary signal. Nothing is ever written to that folder.
fn resolve_game_dir(explicit: Option<&str>) -> Option<PathBuf> {
    if let Some(dir) = explicit {
        let p = PathBuf::from(dir);
        return p.is_dir().then_some(p);
    }
    if let Some(dir) = std::env::var_os(GAME_DIR_ENV) {
        let p = PathBuf::from(dir);
        if p.is_dir() {
            return Some(p);
        }
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .filter(|d| is_game_dir(d))
    {
        return Some(dir);
    }
    if let Ok(cwd) = std::env::current_dir() {
        if is_game_dir(&cwd) {
            return Some(cwd);
        }
        let dev = cwd.join("Minecraft26.63GDK");
        if is_game_dir(&dev) {
            return Some(dev);
        }
    }
    None
}

/// Shared libraries belonging to the port, installed next to the binary.
/// Matches `libnetherite_*.so*` and ignores the original Windows DLLs.
fn companion_libs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(PORT_LIB_PREFIX) && n.contains(".so"))
        })
        .collect();
    out.sort();
    out
}

fn no_game_dir_message() -> String {
    format!(
        "game folder not found.\n\
         Put the `{GAME_BINARY}` binary next to `{GAME_MARKER}`, or pass\n\
         `--game-dir DIR` / set ${GAME_DIR_ENV}.\n\
         The original game files are never modified."
    )
}

// ---------------------------------------------------------------------------
// doctor
// ---------------------------------------------------------------------------

struct Tool {
    name: &'static str,
    required: bool,
}

fn doctor(game_dir: Option<&str>) -> i32 {
    println!("netherite doctor\n");
    let tools = [
        Tool {
            name: "cargo",
            required: true,
        },
        Tool {
            name: "rustc",
            required: true,
        },
        Tool {
            name: "gcc",
            required: false,
        },
        Tool {
            name: "clang",
            required: false,
        },
        Tool {
            name: "cmake",
            required: false,
        },
        Tool {
            name: "python3",
            required: false,
        },
        Tool {
            name: "java",
            required: false,
        },
        Tool {
            name: "readelf",
            required: false,
        },
        Tool {
            name: "objdump",
            required: false,
        },
        Tool {
            name: "nm",
            required: false,
        },
        Tool {
            name: "strings",
            required: false,
        },
        Tool {
            name: "xxd",
            required: false,
        },
        Tool {
            name: "file",
            required: false,
        },
        Tool {
            name: "sha256sum",
            required: true,
        },
        Tool {
            name: "patchelf",
            required: false,
        },
        Tool {
            name: "r2",
            required: false,
        },
        Tool {
            name: "rizin",
            required: false,
        },
        Tool {
            name: "llvm-objdump",
            required: false,
        },
        Tool {
            name: "llvm-readobj",
            required: false,
        },
    ];

    let mut missing_required = 0;
    for t in &tools {
        match which(t.name) {
            Some(p) => println!("  [ok]      {:<14} {}", t.name, p.display()),
            None => {
                let mark = if t.required { "MISSING*" } else { "missing " };
                if t.required {
                    missing_required += 1;
                }
                println!("  [{mark}] {:<14} not found", t.name);
            }
        }
    }

    println!();
    let ghidra = Path::new("/opt/ghidra");
    if ghidra.is_dir() {
        println!("  [ok]      ghidra         {}", ghidra.display());
    } else {
        println!("  [missing ] ghidra         /opt/ghidra not present");
    }
    let headless = Path::new("/opt/ghidra/support/analyzeHeadless");
    println!(
        "  [{}] analyzeHeadless {}",
        if headless.is_file() { "ok" } else { "missing" },
        headless.display()
    );

    println!("\n  REA: available through the harness MCP server `rea` (not a PATH binary).");

    match resolve_game_dir(game_dir) {
        Some(dir) => {
            let (exe, dll, bytes) = count_binaries(&dir);
            println!("\n  game folder: {}", dir.display());
            println!("  target inventory: {exe} exe, {dll} dll, {} bytes", bytes);
            let port = dir.join(GAME_BINARY);
            println!(
                "  port binary: {}",
                if port.is_file() {
                    format!("present ({})", port.display())
                } else {
                    format!("not installed yet ({} is missing)", port.display())
                }
            );
            let cfg = saves::discover(&dir);
            let cfg_state = match saves::load(&dir) {
                Ok(c) => format!("present (version {})", c.version),
                Err(saves::SavesError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                    "missing (run: netherite saves --init)".to_string()
                }
                Err(e) => format!("invalid: {e}"),
            };
            println!("  saves config: {} [{cfg_state}]", cfg.display());
            let libs = companion_libs(&dir);
            println!(
                "  companion libs ({}*.so): {}",
                PORT_LIB_PREFIX,
                if libs.is_empty() {
                    "none".to_string()
                } else {
                    libs.iter()
                        .map(|p| p.file_name().unwrap_or_default().to_string_lossy())
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            );
        }
        None => println!("\n  game folder: NOT FOUND\n  {}", no_game_dir_message()),
    }

    if missing_required > 0 {
        println!("\nresult: {missing_required} required tool(s) missing");
        1
    } else {
        println!("\nresult: required toolchain present");
        0
    }
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// analyze
// ---------------------------------------------------------------------------

fn analyze(target: &Path, deep: bool) -> i32 {
    if !target.is_dir() {
        eprintln!("error: target directory not found: {}", target.display());
        return 1;
    }
    println!("netherite analyze — {}", target.display());
    if !deep {
        println!("(use --deep for the GDK surface scan)\n");
    }

    let binaries = list_binaries(target);
    if binaries.is_empty() {
        eprintln!("error: no .exe/.dll files found in {}", target.display());
        return 1;
    }
    println!("found {} PE module(s)\n", binaries.len());

    for dir in [
        "reports",
        "imports",
        "exports",
        "dependencies",
        "hashes",
        "functions",
        "structures",
    ] {
        let _ = fs::create_dir_all(Path::new(ANALYSIS_DIR).join(dir));
    }

    let mut parsed: Vec<PeInfo> = Vec::new();
    let mut failures: Vec<(String, String)> = Vec::new();
    for path in &binaries {
        match parse_file(path) {
            Ok(info) => {
                let name = file_name(path);
                write_module_artifacts(&info);
                println!(
                    "  {:<42} {:>5} imports  {:>4} exports  {}",
                    truncate(&name, 42),
                    info.imports.len(),
                    info.exports.len(),
                    info.machine_name()
                );
                parsed.push(info);
            }
            Err(e) => {
                let name = file_name(path);
                eprintln!("  {:<42} ERROR: {e}", truncate(&name, 42));
                failures.push((name, e.to_string()));
            }
        }
    }

    let graph = build_graph(&parsed);
    write_graph(&graph, &parsed);
    write_hashes(&parsed);
    write_summary(target, &parsed, &graph, &failures);

    if deep {
        write_deep_scan(target, &parsed);
    }

    println!(
        "\nwrote reports to {ANALYSIS_DIR}/reports/ ({} module(s), {} failure(s))",
        parsed.len(),
        failures.len()
    );
    if deep {
        println!("deep scan: {ANALYSIS_DIR}/reports/gdk-surface.md");
    }
    if failures.is_empty() {
        0
    } else {
        1
    }
}

fn list_binaries(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let is_bin = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("exe") || e.eq_ignore_ascii_case("dll"))
                .unwrap_or(false);
            if is_bin {
                out.push(path);
            }
        }
    }
    out.sort_by(|a, b| {
        file_name(a)
            .to_ascii_lowercase()
            .cmp(&file_name(b).to_ascii_lowercase())
    });
    out
}

fn count_binaries(dir: &Path) -> (usize, usize, u64) {
    let mut exe = 0;
    let mut dll = 0;
    let mut bytes = 0u64;
    for p in list_binaries(dir) {
        if p.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("exe"))
            .unwrap_or(false)
        {
            exe += 1;
        } else {
            dll += 1;
        }
        bytes += fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    }
    (exe, dll, bytes)
}

fn write_module_artifacts(info: &PeInfo) {
    let name = file_name(&info.path);
    let stem = sanitize(&name);

    let mut imports = String::new();
    for lib in &info.imports {
        let tag = if lib.delay_load { " (delay)" } else { "" };
        imports.push_str(&format!("{} {}{}\n", lib.name, lib.functions.len(), tag));
        for f in &lib.functions {
            imports.push_str(&format!("\t{}\n", f.display()));
        }
    }
    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("imports")
            .join(format!("{stem}.imports.txt")),
        imports,
    );

    let mut exports = String::new();
    if let Some(n) = &info.export_name {
        exports.push_str(&format!("module: {n}\n"));
    }
    for e in &info.exports {
        match (&e.name, &e.forwarder) {
            (Some(n), Some(f)) => exports.push_str(&format!("{n} @{} -> {f}\n", e.ordinal)),
            (Some(n), None) => exports.push_str(&format!("{n} @{} rva {:#x}\n", e.ordinal, e.rva)),
            (None, _) => exports.push_str(&format!("@{} rva {:#x}\n", e.ordinal, e.rva)),
        }
    }
    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("exports")
            .join(format!("{stem}.exports.txt")),
        exports,
    );

    let deps = serde_like_deps(info);
    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("dependencies")
            .join(format!("{stem}.deps.json")),
        deps,
    );

    if !info.exception_functions.is_empty() {
        let path = Path::new(ANALYSIS_DIR)
            .join("functions")
            .join(format!("{stem}.pdata.tsv"));
        if let Ok(file) = fs::File::create(&path) {
            use std::io::Write;
            let mut w = std::io::BufWriter::new(file);
            let _ = writeln!(w, "# begin_rva\tend_rva\tsize");
            for r in &info.exception_functions {
                let _ = writeln!(
                    w,
                    "{:#x}\t{:#x}\t{}",
                    r.begin,
                    r.end,
                    r.end.saturating_sub(r.begin)
                );
            }
        }
    }

    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("reports")
            .join(format!("{stem}.md")),
        module_report(info),
    );
}

fn module_report(info: &PeInfo) -> String {
    let name = file_name(&info.path);
    let mut s = String::new();
    s.push_str(&format!("# {name}\n\n"));
    s.push_str("## Identity\n\n");
    s.push_str(&format!("- path: `{}`\n", info.path.display()));
    s.push_str(&format!("- size: {} bytes\n", info.file_size));
    s.push_str(&format!(
        "- sha256: `{}`\n",
        info.sha256.as_deref().unwrap_or("unavailable")
    ));
    s.push_str(&format!(
        "- format: PE32{} / {} / {}\n",
        if info.is_64 { "+" } else { "" },
        info.machine_name(),
        if info.dll { "DLL" } else { "EXE" }
    ));
    s.push_str(&format!("- subsystem: {}\n", info.subsystem_name()));
    s.push_str(&format!("- image base: {:#x}\n", info.image_base));
    s.push_str(&format!("- entry point RVA: {:#x}\n", info.entry_point_rva));
    s.push_str(&format!(
        "- alignment: section {:#x}, file {:#x}\n",
        info.section_alignment, info.file_alignment
    ));
    s.push_str(&format!("- timestamp: {}\n", info.timestamp));
    s.push_str(&format!("- TLS: {}\n", info.tls_present));
    if !info.tls_callbacks.is_empty() {
        let cbs: Vec<String> = info
            .tls_callbacks
            .iter()
            .map(|r| format!("{r:#x}"))
            .collect();
        s.push_str(&format!("- TLS callbacks: {}\n", cbs.join(", ")));
    }
    s.push_str(&format!(
        "- x64 exception-directory functions: {}\n",
        info.exception_functions.len()
    ));
    s.push_str(&format!("- relocation blocks: {}\n", info.relocation_count));

    s.push_str("\n## Sections\n\n| name | RVA | vsize | raw off | raw size | flags |\n|---|---|---|---|---|---|\n");
    for sec in &info.sections {
        let mut flags = Vec::new();
        if sec.is_executable() {
            flags.push("X");
        }
        if sec.is_readable() {
            flags.push("R");
        }
        if sec.is_writable() {
            flags.push("W");
        }
        s.push_str(&format!(
            "| {} | {:#x} | {:#x} | {:#x} | {:#x} | {} |\n",
            sec.name,
            sec.virtual_address,
            sec.virtual_size,
            sec.raw_offset,
            sec.raw_size,
            flags.join("")
        ));
    }

    s.push_str("\n## Imports\n\n");
    if info.imports.is_empty() {
        s.push_str("_none_\n");
    } else {
        s.push_str("| library | functions | delay |\n|---|---|---|\n");
        for lib in &info.imports {
            s.push_str(&format!(
                "| {} | {} | {} |\n",
                lib.name,
                lib.functions.len(),
                if lib.delay_load { "yes" } else { "no" }
            ));
        }
        let notable: Vec<&str> = info
            .imports
            .iter()
            .flat_map(|l| l.functions.iter())
            .filter_map(|f| f.name.as_deref())
            .filter(|n| looks_notable(n))
            .take(80)
            .collect();
        if !notable.is_empty() {
            s.push_str("\nNotable imported symbols:\n\n");
            for n in notable {
                s.push_str(&format!("- `{n}`\n"));
            }
        }
    }

    s.push_str("\n## Exports\n\n");
    if info.exports.is_empty() {
        s.push_str("_none_\n");
    } else {
        for e in info.exports.iter().take(200) {
            s.push_str(&format!(
                "- {} @{} rva {:#x}{}\n",
                e.name.as_deref().unwrap_or("<ordinal-only>"),
                e.ordinal,
                e.rva,
                e.forwarder
                    .as_ref()
                    .map(|f| format!(" -> {f}"))
                    .unwrap_or_default()
            ));
        }
    }

    let class = classify(&name);
    s.push_str("\n## Portability\n\n");
    s.push_str(&format!(
        "- category: **{}** ({:?})\n",
        class.category.letter(),
        class.category
    ));
    s.push_str(&format!("- rationale: {}\n", class.rationale));
    s.push_str(&format!("- priority: {}\n", priority(info)));
    s.push_str(
        "\n## Status\n\n- analysis: parsed\n- implementation: not started\n- validation: none\n",
    );
    s
}

fn looks_notable(name: &str) -> bool {
    const NEEDLES: &[&str] = &[
        "XGame",
        "XTaskQueue",
        "XUser",
        "XStore",
        "XGameSave",
        "XGameInvite",
        "XNetworking",
        "Xbl",
        "Xal",
        "PlayFab",
        "GameInput",
        "D3D",
        "DXGI",
        "CreateDXGIFactory",
        "D3D11CreateDevice",
        "CoCreateInstance",
        "Direct3D",
        "XInput",
        "fmod",
        "FMOD",
    ];
    NEEDLES.iter().any(|n| name.contains(n))
}

fn serde_like_deps(info: &PeInfo) -> String {
    let mut s = String::from("{\n");
    s.push_str(&format!(
        "  \"module\": {},\n",
        json_str(&file_name(&info.path))
    ));
    s.push_str("  \"imports\": [\n");
    for (i, lib) in info.imports.iter().enumerate() {
        let comma = if i + 1 == info.imports.len() { "" } else { "," };
        s.push_str(&format!(
            "    {{ \"library\": {}, \"functions\": {}, \"delay_load\": {} }}{}\n",
            json_str(&lib.name),
            lib.functions.len(),
            lib.delay_load,
            comma
        ));
    }
    s.push_str("  ],\n");
    s.push_str(&format!("  \"exports\": {}\n", info.exports.len()));
    s.push_str("}\n");
    s
}

fn write_graph(graph: &dependency_analyzer::Graph, modules: &[PeInfo]) {
    let mut s = String::from("{\n  \"edges\": [\n");
    for (i, e) in graph.edges.iter().enumerate() {
        let comma = if i + 1 == graph.edges.len() { "" } else { "," };
        s.push_str(&format!(
            "    {{ \"from\": {}, \"to\": {}, \"functions\": {}, \"delay_load\": {} }}{}\n",
            json_str(&e.from),
            json_str(&e.to),
            e.functions,
            e.delay_load,
            comma
        ));
    }
    s.push_str("  ],\n  \"unresolved\": [\n");
    for (i, u) in graph.unresolved.iter().enumerate() {
        let comma = if i + 1 == graph.unresolved.len() {
            ""
        } else {
            ","
        };
        s.push_str(&format!("    {}{}\n", json_str(u), comma));
    }
    s.push_str("  ],\n  \"fan_in\": {\n");
    for (i, (k, v)) in graph.fan_in.iter().enumerate() {
        let comma = if i + 1 == graph.fan_in.len() { "" } else { "," };
        s.push_str(&format!("    {}: {}{}\n", json_str(k), v, comma));
    }
    s.push_str("  }\n}\n");
    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("dependencies")
            .join("graph.json"),
        s,
    );
    write_module_classes(modules);
}

fn write_module_classes(modules: &[PeInfo]) {
    let mut s = String::from("module,category,rationale,priority\n");
    let mut sorted: Vec<&PeInfo> = modules.iter().collect();
    sorted.sort_by_key(|m| (priority(m), file_name(&m.path).to_ascii_lowercase()));
    for m in sorted {
        let name = file_name(&m.path);
        let c = classify(&name);
        s.push_str(&format!(
            "\"{}\",{},\"{}\",{}\n",
            name,
            c.category.letter(),
            c.rationale.replace('"', "'"),
            priority(m)
        ));
    }
    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("dependencies")
            .join("classes.csv"),
        s,
    );
}

fn write_hashes(modules: &[PeInfo]) {
    let mut s = String::new();
    for m in modules {
        s.push_str(&format!(
            "{}  {}\n",
            m.sha256.as_deref().unwrap_or("unavailable"),
            m.path.display()
        ));
    }
    let stamp = epoch();
    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("hashes")
            .join(format!("sha256-binaries-{stamp}.txt")),
        s,
    );
}

fn write_summary(
    target: &Path,
    modules: &[PeInfo],
    graph: &dependency_analyzer::Graph,
    failures: &[(String, String)],
) {
    let (exe, dll, _) = count_binaries(target);
    let mut by_cat: BTreeMap<char, usize> = BTreeMap::new();
    let mut total_functions = 0usize;
    let mut total_ranges = 0usize;
    for m in modules {
        let c = classify(&file_name(&m.path));
        *by_cat.entry(c.category.letter()).or_insert(0) += 1;
        total_functions += m.total_imported_functions();
        total_ranges += m.exception_functions.len();
    }

    let mut json = String::from("{\n");
    json.push_str(&format!(
        "  \"target\": {},\n",
        json_str(&target.display().to_string())
    ));
    json.push_str(&format!("  \"generated_unix\": {},\n", epoch()));
    json.push_str(&format!("  \"exe\": {exe},\n  \"dll\": {dll},\n"));
    json.push_str(&format!("  \"parsed\": {},\n", modules.len()));
    json.push_str(&format!("  \"failures\": {},\n", failures.len()));
    json.push_str(&format!("  \"imported_functions\": {total_functions},\n"));
    json.push_str(&format!("  \"exception_functions\": {total_ranges},\n"));
    json.push_str(&format!("  \"edges\": {},\n", graph.edges.len()));
    json.push_str(&format!("  \"unresolved\": {},\n", graph.unresolved.len()));
    json.push_str("  \"categories\": {");
    let cats: Vec<String> = by_cat
        .iter()
        .map(|(k, v)| format!("\"{k}\": {v}"))
        .collect();
    json.push_str(&cats.join(", "));
    json.push_str("},\n  \"failures_detail\": [");
    let detail: Vec<String> = failures
        .iter()
        .map(|(n, e)| {
            format!(
                "{{ \"module\": {}, \"error\": {} }}",
                json_str(n),
                json_str(e)
            )
        })
        .collect();
    json.push_str(&detail.join(", "));
    json.push_str("]\n}\n");
    let _ = fs::write(
        Path::new(ANALYSIS_DIR).join("reports").join("summary.json"),
        &json,
    );

    let mut md = String::from("# Netherite — analysis summary\n\n");
    md.push_str(&format!("- target: `{}`\n", target.display()));
    md.push_str(&format!("- executables: {exe}\n- DLLs: {dll}\n"));
    md.push_str(&format!("- parsed modules: {}\n", modules.len()));
    md.push_str(&format!("- parse failures: {}\n", failures.len()));
    md.push_str(&format!("- imported functions: {total_functions}\n"));
    md.push_str(&format!(
        "- x64 exception-directory functions: {total_ranges}\n"
    ));
    md.push_str(&format!("- dependency edges: {}\n", graph.edges.len()));
    md.push_str(&format!(
        "- unresolved imports: {}\n\n",
        graph.unresolved.len()
    ));
    md.push_str("## Classification\n\n| category | modules |\n|---|---|\n");
    let labels = [
        ('A', "A — compatible"),
        ('B', "B — reimplementable"),
        ('C', "C — native C/C++"),
        ('D', "D — GDK dependent"),
        ('E', "E — external service"),
        ('F', "F — unportable/blocked"),
    ];
    for (k, label) in labels {
        md.push_str(&format!("| {label} | {} |\n", by_cat.get(&k).unwrap_or(&0)));
    }
    md.push_str("\n## Next analysis targets (by priority)\n\n");
    let mut sorted: Vec<&PeInfo> = modules.iter().collect();
    sorted.sort_by_key(|m| (priority(m), file_name(&m.path).to_ascii_lowercase()));
    for m in sorted.iter().take(15) {
        md.push_str(&format!(
            "- `{}` — priority {}, category {}\n",
            file_name(&m.path),
            priority(m),
            classify(&file_name(&m.path)).category.letter()
        ));
    }
    if !failures.is_empty() {
        md.push_str("\n## Failures\n\n");
        for (n, e) in failures {
            md.push_str(&format!("- `{n}`: {e}\n"));
        }
    }
    let _ = fs::write(
        Path::new(ANALYSIS_DIR).join("reports").join("summary.md"),
        md,
    );
}

// ---------------------------------------------------------------------------
// deep scan
// ---------------------------------------------------------------------------

const GDK_TOKENS: &[&str] = &[
    "XGameRuntime",
    "XGameActivation",
    "XTaskQueue",
    "XUser",
    "XStore",
    "XGameSave",
    "XGameInvite",
    "XNetworking",
    "Xbl",
    "Xal",
    "PlayFab",
    "GameInput",
    "D3D11CreateDevice",
    "D3D12CreateDevice",
    "CreateDXGIFactory",
    "IDXGIFactory",
    "ID3D11Device",
    "ID3D12Device",
    "Vulkan",
    "XInput",
    "Direct3D",
    "FMOD",
    "fmod",
];

fn write_deep_scan(target: &Path, modules: &[PeInfo]) {
    let exe = modules
        .iter()
        .find(|m| file_name(&m.path).to_ascii_lowercase().ends_with(".exe"));
    let Some(exe) = exe else {
        return;
    };
    println!(
        "\ndeep scan: {} ({} bytes)",
        file_name(&exe.path),
        exe.file_size
    );
    let bytes = match fs::read(&exe.path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("deep scan failed: {e}");
            return;
        }
    };
    let counts = count_tokens(&bytes, GDK_TOKENS);

    let mut md = String::from("# GDK / graphics surface scan\n\n");
    md.push_str(&format!(
        "Target: `{}` ({} bytes, sha256 `{}`)\n\n",
        exe.path.display(),
        exe.file_size,
        exe.sha256.as_deref().unwrap_or("unavailable")
    ));
    md.push_str("Search for ASCII token occurrences. This is a presence/absence signal, not proof of a call site; confirm with Ghidra/REA.\n\n");
    md.push_str("> This file is generated and overwritten by `netherite analyze --deep`.\n> Manual evidence lives in `gdk-surface-evidence.md`.\n\n");
    md.push_str(&format!(
        "\nException-directory functions: {}\n",
        exe.exception_functions.len()
    ));
    md.push_str(&format!("TLS callbacks: {:?}\n\n", exe.tls_callbacks));
    md.push_str("| token | occurrences |\n|---|---|\n");
    for (tok, n) in &counts {
        md.push_str(&format!("| `{tok}` | {n} |\n"));
    }

    md.push_str("\n## Ghidra import plan\n\n");
    md.push_str("```bash\n");
    for name in ["Minecraft.Windows.exe", "libHttpClient.GDK.dll", "fmod.dll"] {
        md.push_str(&format!(
            "/opt/ghidra/support/analyzeHeadless \"$PWD/analysis/ghidra\" netherite \\\n  -import \"$PWD/{}/{name}\" \\\n  -scriptPath \"$PWD/scripts/ghidra\" -postScript ExportFunctions.java\n",
            target.display()
        ));
    }
    md.push_str("```\n\n");
    md.push_str("## Observed component signals\n\n");
    for (tok, n) in &counts {
        if *n > 0 {
            let verdict = match tok.as_str() {
                "Vulkan" => "graphics: native Linux target referenced in binary",
                "XGameRuntime" | "XTaskQueue" | "XUser" | "XStore" | "XGameSave"
                | "XGameInvite" | "XNetworking" => "GDK runtime surface present",
                "Xbl" | "Xal" | "PlayFab" => "Xbox/PlayFab service surface present",
                "GameInput" => "input API surface present",
                "D3D11CreateDevice" | "D3D12CreateDevice" | "CreateDXGIFactory"
                | "IDXGIFactory" | "ID3D11Device" | "ID3D12Device" | "Direct3D" => {
                    "Direct3D/DXGI surface present"
                }
                _ => "audio/other surface present",
            };
            md.push_str(&format!("- `{tok}` × {n} — {verdict}\n"));
        }
    }
    let _ = fs::write(
        Path::new(ANALYSIS_DIR)
            .join("reports")
            .join("gdk-surface.md"),
        md,
    );
}

fn count_tokens(hay: &[u8], tokens: &[&str]) -> Vec<(String, usize)> {
    // Index patterns by first byte so the scan does one table lookup per byte
    // instead of comparing against every pattern.
    let mut by_first: Vec<Vec<usize>> = vec![Vec::new(); 256];
    let pats: Vec<&[u8]> = tokens.iter().map(|t| t.as_bytes()).collect();
    for (idx, pat) in pats.iter().enumerate() {
        if let Some(&first) = pat.first() {
            by_first[first as usize].push(idx);
        }
    }
    let mut counts = vec![0usize; tokens.len()];
    for (i, &b) in hay.iter().enumerate() {
        let candidates = &by_first[b as usize];
        if candidates.is_empty() {
            continue;
        }
        for &idx in candidates {
            let pat = pats[idx];
            if hay.len() - i >= pat.len() && &hay[i..i + pat.len()] == pat {
                counts[idx] += 1;
            }
        }
    }
    tokens
        .iter()
        .zip(counts)
        .map(|(t, n)| (t.to_string(), n))
        .collect()
}

// ---------------------------------------------------------------------------
// saves
// ---------------------------------------------------------------------------

fn saves_cmd(game_dir: Option<&str>, args: &[String]) -> i32 {
    let Some(dir) = resolve_game_dir(game_dir) else {
        eprintln!("{}", no_game_dir_message());
        return 1;
    };
    let path = saves::discover(&dir);

    if args.iter().any(|a| a == "--init") {
        match saves::init(&dir) {
            Ok(written) => {
                println!("wrote {}", written.display());
                println!("edit the paths, then run `netherite saves --create` to create them");
                0
            }
            Err(e) => {
                eprintln!("{e}");
                1
            }
        }
    } else {
        let config = match saves::load(&dir) {
            Ok(c) => c,
            Err(saves::SavesError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                eprintln!(
                    "no saves config at {}\nnothing was written. run `netherite saves --init` to create it.",
                    path.display()
                );
                return 1;
            }
            Err(e) => {
                eprintln!("{}: {e}", path.display());
                return 1;
            }
        };

        println!(
            "config: {} (version {})",
            config.source.display(),
            config.version
        );
        println!(
            "options: preserve_original={} create_missing_directories={} backup_before_migration={}",
            config.options.preserve_original,
            config.options.create_missing_directories,
            config.options.backup_before_migration
        );
        println!();
        for (key, value) in config.resolved_paths() {
            let state = if value.is_dir() { "ok" } else { "missing" };
            println!("  {key:<15} {} [{state}]", value.display());
        }

        if args.iter().any(|a| a == "--create") {
            match saves::create_dirs(&config) {
                Ok(created) if created.is_empty() => println!("\nall directories already exist"),
                Ok(created) => {
                    println!("\ncreated {} director(y/ies):", created.len());
                    for p in created {
                        println!("  {}", p.display());
                    }
                }
                Err(e) => {
                    eprintln!("\n{e}");
                    return 1;
                }
            }
        }
        0
    }
}

// ---------------------------------------------------------------------------
// report / build / test / launch
// ---------------------------------------------------------------------------

fn report() -> i32 {
    let path = Path::new(ANALYSIS_DIR).join("reports").join("summary.md");
    let mut exit = 0;
    match fs::read_to_string(&path) {
        Ok(text) => print!("{text}"),
        Err(_) => {
            eprintln!(
                "no report yet: {} is missing\nrun: netherite analyze {}",
                path.display(),
                DEFAULT_TARGET
            );
            exit = 1;
        }
    }

    print_gdk_interfaces();
    print_api_catalog();
    exit
}

/// Print the recovered `xgameruntime.dll` interfaces and their vtable slots.
fn print_gdk_interfaces() {
    println!("\n## GDK interfaces (recovered)\n");
    println!(
        "{} IIDs, {} thunks — source: analysis/reports/exe-xbl-thunks.tsv\n",
        gdk_runtime::iid_stats().len(),
        gdk_runtime::total_thunks()
    );
    println!("| IID | thunks | vtable slots |");
    println!("|---|---|---|");
    for stats in gdk_runtime::iid_stats() {
        let slots: Vec<String> = stats
            .vtable_slots
            .iter()
            .map(|slot| format!("0x{slot:02x}"))
            .collect();
        println!(
            "| `{}` | {} | {} |",
            stats.iid,
            stats.thunk_count,
            slots.join(", ")
        );
    }
    println!(
        "\nNo interface vtable is implemented yet, so QueryApiImpl answers \
         REGDB_E_CLASSNOTREG for every IID."
    );

    println!("\n### Measured slot ABI\n");
    println!("| IID | slot | thunk | args | returns |");
    println!("|---|---|---|---|---|");
    for abi in gdk_runtime::SLOT_ABI {
        let returns = match abi.returns {
            gdk_runtime::AbiReturn::Void => "void",
            gdk_runtime::AbiReturn::HResult => "HRESULT",
            gdk_runtime::AbiReturn::Bool => "bool",
        };
        println!(
            "| `{}` | 0x{:02x} | 0x{:x} | {} | {} |",
            abi.iid, abi.slot, abi.thunk, abi.arity, returns
        );
    }

    println!("\n### Confirmed methods (IID + vtable slot)\n");
    println!("| API | IID | slot | evidence |");
    println!("|---|---|---|---|");
    for method in gdk_runtime::KNOWN_METHODS {
        println!(
            "| `{}` | `{}` | 0x{:02x} | {} |",
            method.name, method.iid, method.slot, method.evidence
        );
    }

    println!("\n### Candidate methods (inferred, not implemented)\n");
    println!("| API (inferred) | IID | slot | confidence | rationale |");
    println!("|---|---|---|---|---|");
    for candidate in gdk_runtime::CANDIDATE_METHODS {
        let confidence = match candidate.confidence {
            gdk_runtime::Confidence::Medium => "medium",
            gdk_runtime::Confidence::Low => "low",
        };
        println!(
            "| `{}` | `{}` | 0x{:02x} | {} | {} |",
            candidate.name, candidate.iid, candidate.slot, confidence, candidate.rationale
        );
    }
}

/// Print the API catalog with evidence-backed statuses.
fn print_api_catalog() {
    let db = api_database::bundled_catalog();
    println!("\n## API catalog ({} entries)\n", db.len());
    println!("| API | status | class | evidence |");
    println!("|---|---|---|---|");
    for entry in db.entries() {
        println!(
            "| `{}` | {} | {} | {} |",
            entry.name,
            entry.status.label(),
            entry.dll_class.letter(),
            entry.evidence
        );
    }
}

fn build() -> i32 {
    println!("netherite build\n");
    let mut ok = true;
    let native = Path::new("native").join("CMakeLists.txt");
    if native.is_file() {
        println!("  building native components...");
        let status = Command::new("cmake")
            .args(["-S", "native", "-B", "build/native"])
            .status();
        if !matches!(status, Ok(s) if s.success()) {
            ok = false;
        }
    } else {
        println!("  native/CMakeLists.txt not present — skipping native build");
    }
    let profile = config::load(&project_root())
        .map(|c| c.build.profile)
        .unwrap_or_else(|_| "dev".to_string());
    println!("  checking workspace (profile {})...", profile);
    let status = Command::new("cargo")
        .args(["build", "--workspace", "--profile", &profile])
        .status();
    if !matches!(status, Ok(s) if s.success()) {
        ok = false;
    }
    let dist = Path::new("dist").join(GAME_BINARY);
    if dist.is_file() {
        println!("  dist/{}: present", GAME_BINARY);
        println!(
            "  install: copy {} next to Minecraft.Windows.exe",
            dist.display()
        );
    } else {
        println!(
            "  dist/{}: not built yet (expected at this phase)",
            GAME_BINARY
        );
    }
    if ok {
        0
    } else {
        1
    }
}

fn test() -> i32 {
    println!("netherite test — cargo test --workspace\n");
    match Command::new("cargo").args(["test", "--workspace"]).status() {
        Ok(s) if s.success() => 0,
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("failed to run cargo: {e}");
            1
        }
    }
}

fn launch(game_dir: Option<&str>) -> i32 {
    // The installed layout is a single self-contained ELF inside the game
    // folder. In a development checkout the freshly built binary lives in
    // dist/ instead; both are tried, the game folder first.
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(dir) = resolve_game_dir(game_dir) {
        candidates.push(dir.join(GAME_BINARY));
    }
    candidates.push(Path::new("dist").join(GAME_BINARY));

    let Some(binary) = candidates.iter().find(|p| p.is_file()) else {
        eprintln!(
            "{} binary is not available yet.\nLooked at: {}\nThis is expected: the ELF is produced in phase 6, after the GDK runtime and graphics/audio/input layers exist.",
            GAME_BINARY,
            candidates
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
        return 1;
    };

    // Never execute the tool itself if it happens to be the resolved path.
    if std::env::current_exe()
        .ok()
        .and_then(|e| fs::canonicalize(e).ok())
        .zip(fs::canonicalize(binary).ok())
        .is_some_and(|(a, b)| a == b)
    {
        eprintln!(
            "refusing to launch the tooling binary itself ({}); build the port first",
            binary.display()
        );
        return 1;
    }

    // The port discovers its own game folder from its location, so run it
    // with a stable working directory and let it do the rest.
    let mut cmd = Command::new(binary);
    if let Some(dir) = resolve_game_dir(game_dir) {
        cmd.current_dir(dir);
    }
    match cmd.status() {
        Ok(s) => s.code().unwrap_or(0),
        Err(e) => {
            eprintln!("failed to launch {}: {e}", binary.display());
            1
        }
    }
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

fn epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[allow(dead_code)]
fn _category_order(c: Category) -> char {
    c.letter()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_game_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "netherite-test-{tag}-{}-{}",
            std::process::id(),
            epoch()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn detects_game_folder_by_marker() {
        let dir = temp_game_dir("marker");
        assert!(!is_game_dir(&dir));
        fs::write(dir.join(GAME_MARKER), b"MZ").expect("write marker");
        assert!(is_game_dir(&dir));
        assert_eq!(
            resolve_game_dir(Some(dir.to_str().unwrap())),
            Some(dir.clone())
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn explicit_missing_dir_is_not_accepted() {
        let missing = std::env::temp_dir().join("netherite-test-does-not-exist");
        let _ = fs::remove_dir_all(&missing);
        assert_eq!(resolve_game_dir(Some(missing.to_str().unwrap())), None);
    }

    #[test]
    fn companion_libs_only_match_the_port_prefix() {
        let dir = temp_game_dir("libs");
        fs::write(dir.join(GAME_MARKER), b"MZ").expect("marker");
        fs::write(dir.join("fmod.dll"), b"MZ").expect("original dll");
        fs::write(dir.join("libnetherite_taskqueue.so"), b"\x7fELF").expect("port lib");
        fs::write(dir.join("libnetherite_gdk.so.1"), b"\x7fELF").expect("port lib versioned");
        let libs = companion_libs(&dir);
        let names: Vec<String> = libs
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec![
                "libnetherite_gdk.so.1".to_string(),
                "libnetherite_taskqueue.so".to_string()
            ]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn flag_value_skips_other_flags() {
        let args: Vec<String> = ["doctor", "--game-dir", "/games/mc"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            flag_value(&args, "--game-dir").as_deref(),
            Some("/games/mc")
        );
        assert!(is_flag_value(&args, "/games/mc"));
        assert!(!is_flag_value(&args, "doctor"));
    }
}
