//! Dependency graph + portability classification (A–F) for PE modules.
//!
//! The classification is heuristic and evidence-backed: each bucket has an
//! explicit rationale string so a reviewer can challenge it. It never claims a
//! module is "compatible" — only where it should start.

use pe_analyzer::PeInfo;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    /// A — already has a Linux equivalent.
    Compatible,
    /// B — reimplementable in Rust.
    Reimplementable,
    /// C — needs C/C++ for ABI / third-party integration.
    NativeCpp,
    /// D — depends on GDK runtime semantics.
    Gdk,
    /// E — external Microsoft/Xbox service.
    ExternalService,
    /// F — not portable / technical blocker, needs investigation.
    Unportable,
}

impl Category {
    pub fn letter(self) -> char {
        match self {
            Category::Compatible => 'A',
            Category::Reimplementable => 'B',
            Category::NativeCpp => 'C',
            Category::Gdk => 'D',
            Category::ExternalService => 'E',
            Category::Unportable => 'F',
        }
    }
}

#[derive(Debug, Clone)]
pub struct LibClass {
    pub library: String,
    pub category: Category,
    pub rationale: String,
}

/// Classify a library module by filename. Order matters: more specific first.
pub fn classify(name: &str) -> LibClass {
    let n = name.to_ascii_lowercase();
    let (category, rationale) = if n.contains("xbox.services")
        || n.starts_with("playfab")
        || n.contains("playfabmultiplayer")
    {
        (
            Category::ExternalService,
            "talks to Microsoft/Xbox/PlayFab online services; needs official API access",
        )
    } else if n.starts_with("xgame")
        || n.starts_with("xtaskqueue")
        || n.starts_with("xuser")
        || n.starts_with("xstore")
        || n.starts_with("xgamesave")
        || n.starts_with("xgameinvite")
        || n.starts_with("xnetworking")
        || n.contains("libhttpclient.gdk")
        || n == "xcurl.dll"
        || n == "xcurl"
        || n.contains("xal")
        || n.contains("xbl")
        || n.contains("gameinput")
        || n.contains("microsoft.internal.frameworkudk")
    {
        (
            Category::Gdk,
            "GDK/Xbox runtime surface; semantics must be reconstructed",
        )
    } else if n.starts_with("api-ms-win-")
        || matches!(
            n.as_str(),
            "kernel32.dll"
                | "user32.dll"
                | "gdi32.dll"
                | "shell32.dll"
                | "shlwapi.dll"
                | "oleaut32.dll"
                | "crypt32.dll"
                | "bcrypt.dll"
                | "iphlpapi.dll"
                | "ws2_32.dll"
                | "wtsapi32.dll"
                | "imm32.dll"
                | "dwmapi.dll"
        )
    {
        (
            Category::Compatible,
            "Win32/api-set surface with well-known Linux equivalents (to be mapped)",
        )
    } else if n.starts_with("lib")
        || matches!(
            n.as_str(),
            "zlib1.dll"
                | "v8_zlib.dll"
                | "libwinpthread-1.dll"
                | "libgcc_s_seh-1.dll"
                | "libstdc++-6.dll"
        )
    {
        (
            Category::Compatible,
            "bundled open-source runtime (MinGW/MSYS2); native Linux build exists",
        )
    } else if n.contains("cohtml")
        || n.contains("v8")
        || n.contains("microsoft.ui")
        || n.contains("microsoft.directmanipulation")
        || n.contains("microsoft.graphics")
        || n.contains("microsoft.inputstatemanager")
        || n.contains("microsoft.windows.applicationmodel")
        || n.contains("microsoft.windowsappruntime")
        || n.contains("winuiedit")
        || n.contains("wuceffectsi")
        || n.contains("dwmcore")
        || n.contains("dwmscene")
        || n.contains("coremessaging")
        || n.contains("dcompi")
        || n.contains("renoin")
        || n.contains("webview2")
        || n.contains("marshal")
        || n.contains("mrm")
        || n.contains("werhandler")
        || n.contains("mallocredirect")
        || n.contains("pushnotifications")
        || n.contains("mediadecoders")
    {
        (
            Category::NativeCpp,
            "COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work",
        )
    } else if n.contains("fmod") {
        (
            Category::NativeCpp,
            "third-party C++ audio engine; decide between port and native reimplementation",
        )
    } else if n.contains("nvngx") || n.contains("dlss") {
        (
            Category::Unportable,
            "vendor GPU upscaler; optional, needs investigation for Linux",
        )
    } else {
        (
            Category::Reimplementable,
            "no known direct Linux equivalent; candidate for Rust reconstruction",
        )
    };
    LibClass {
        library: name.to_string(),
        category,
        rationale: rationale.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub functions: usize,
    pub delay_load: bool,
}

#[derive(Debug, Clone)]
pub struct Graph {
    /// module name -> imported library names
    pub edges: Vec<Edge>,
    /// imports that do not correspond to a file shipped in the package
    pub unresolved: BTreeSet<String>,
    /// reverse dependency counts
    pub fan_in: BTreeMap<String, usize>,
}

pub fn build_graph(modules: &[PeInfo]) -> Graph {
    let available: BTreeSet<String> = modules
        .iter()
        .map(|m| file_name(&m.path).to_ascii_lowercase())
        .collect();
    let mut edges = Vec::new();
    let mut unresolved = BTreeSet::new();
    let mut fan_in: BTreeMap<String, usize> = BTreeMap::new();
    for m in modules {
        let from = file_name(&m.path);
        for imp in &m.imports {
            if imp.name.trim().is_empty() {
                continue;
            }
            let to = imp.name.to_ascii_lowercase();
            edges.push(Edge {
                from: from.clone(),
                to: to.clone(),
                functions: imp.functions.len(),
                delay_load: imp.delay_load,
            });
            if available.contains(&to) {
                *fan_in.entry(to).or_insert(0) += 1;
            } else {
                unresolved.insert(to);
            }
        }
    }
    Graph {
        edges,
        unresolved,
        fan_in,
    }
}

pub fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Coarse priority: lower number = investigate sooner.
pub fn priority(info: &PeInfo) -> u32 {
    let mut score = 100u32;
    let n = file_name(&info.path).to_ascii_lowercase();
    if n.ends_with(".exe") {
        score = 0;
    } else if n.contains("xgame")
        || n.contains("xuser")
        || n.contains("xtaskqueue")
        || n.contains("xstore")
        || n.contains("xcurl")
        || n.contains("libhttpclient.gdk")
    {
        score = 10;
    } else if n.contains("fmod") || n.contains("cohtml") || n.contains("v8") {
        score = 20;
    } else if n.contains("microsoft.ui") || n.contains("microsoft.ui.xaml") {
        score = 30;
    } else if n.starts_with("lib") {
        score = 40;
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn info(name: &str) -> PeInfo {
        // Reuse the parser against the synthetic image, then rename.
        let bytes = synthetic();
        let mut p = pe_analyzer::parse_bytes(PathBuf::from(name), &bytes).unwrap();
        p.path = PathBuf::from(name);
        p
    }

    // Minimal PE copied from pe-analyzer tests (kept local to avoid exposing
    // test fixtures across crates).
    fn synthetic() -> Vec<u8> {
        let mut b = vec![0u8; 0x2400];
        b[0..2].copy_from_slice(b"MZ");
        b[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        b[0x40..0x44].copy_from_slice(b"PE\0\0");
        let coff = 0x44;
        b[coff..coff + 2].copy_from_slice(&0x8664u16.to_le_bytes());
        b[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
        b[coff + 16..coff + 18].copy_from_slice(&0xf0u16.to_le_bytes());
        let opt = coff + 20;
        b[opt..opt + 2].copy_from_slice(&0x20bu16.to_le_bytes());
        b[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes());
        let dirs = opt + 112;
        b[dirs + 8..dirs + 12].copy_from_slice(&0x2100u32.to_le_bytes());
        b[dirs + 12..dirs + 16].copy_from_slice(&0x40u32.to_le_bytes());
        let sec = opt + 0xf0;
        b[sec..sec + 5].copy_from_slice(b".text");
        b[sec + 8..sec + 12].copy_from_slice(&0x2200u32.to_le_bytes());
        b[sec + 12..sec + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        b[sec + 16..sec + 20].copy_from_slice(&0x2200u32.to_le_bytes());
        b[sec + 20..sec + 24].copy_from_slice(&0x200u32.to_le_bytes());
        let fo = |rva: usize| 0x200 + (rva - 0x1000);
        let im = fo(0x2100);
        b[im..im + 4].copy_from_slice(&0x2130u32.to_le_bytes());
        b[im + 12..im + 16].copy_from_slice(&0x2120u32.to_le_bytes());
        b[im + 16..im + 20].copy_from_slice(&0x2140u32.to_le_bytes());
        b[fo(0x2120)..fo(0x2120) + 12].copy_from_slice(b"KERNEL32.dll");
        b[fo(0x2130)..fo(0x2130) + 8].copy_from_slice(&0u64.to_le_bytes());
        b
    }

    #[test]
    fn classifies_gdk_and_system() {
        assert_eq!(classify("XGameRuntime.dll").category, Category::Gdk);
        assert_eq!(classify("KERNEL32.dll").category, Category::Compatible);
        assert_eq!(
            classify("Microsoft.Xbox.Services.C.Thunks.dll").category,
            Category::ExternalService
        );
        assert_eq!(classify("fmod.dll").category, Category::NativeCpp);
        assert_eq!(classify("libcurl-4.dll").category, Category::Compatible);
    }

    #[test]
    fn builds_edges() {
        let m = info("Minecraft.Windows.exe");
        let g = build_graph(&[m]);
        assert_eq!(g.edges.len(), 1);
        assert_eq!(g.edges[0].to, "kernel32.dll");
        assert!(g.unresolved.contains("kernel32.dll"));
    }
}
