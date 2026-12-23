<!-- Header -->
<div align="center">

  <img src="assets/netherite.png" alt="Netherite" width="144">

  # Netherite

  **Native Minecraft Bedrock on Linux.**

  Porting **Minecraft 26.63 GDK** (Windows PE32+) to **Linux ELF64**,
  preserving the original game — without Wine or Proton at runtime.

  <p>
    <img src="https://img.shields.io/badge/language-Rust-orange?logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/platform-Linux-5577aa?logo=linux&logoColor=white" alt="Linux">
    <img src="https://img.shields.io/badge/target-x86__64-777777" alt="x86-64">
    <img src="https://img.shields.io/badge/status-in%20development-yellow" alt="In development">
  </p>

  [Overview](#-overview) ·
  [Architecture](#-how-it-works) ·
  [Progress](#-progress) ·
  [Usage](#-usage) ·
  [Contributing](#-contributing)

  **Languages:** [Português (Brasil)](README.md) · **English**

</div>

---

> [!IMPORTANT]
> **This project is under active development.** The loader maps the PE executable, runs the entry point past the old `cnd_wait` hang, and the spin loop in `FUN_14009b320` (RVA `0x9b320`) was neutralized on 2026-12-23. The current crash is in `0x1400a0c83` (`FUN_1400a0c60`, `*param_1 = *param_2` with null `param_1`). Graphics, the GDK runtime, and several APIs are still being implemented.

## Overview

Netherite aims to run **the original Minecraft Bedrock game** on Linux. The goal is not to recreate the engine, translate the game, or rely on a compatibility layer: it is to load the original Windows executable and provide Linux implementations of the APIs it needs.

**Project principles**
- **Fidelity:** preserve the original game's code, algorithms, and behavior.
- **Native execution:** produce a Linux ELF64 executable, without Wine/Proton at runtime.
- **Transparency:** every API must have a proven implementation or fail explicitly — never return false success.
- **Additive installation:** original Minecraft files remain untouched; Netherite only adds and manages its own files.

The operational contract is documented in [`AGENTS.md`](AGENTS.md). Read it before contributing.

## How it works

Netherite combines a custom PE loader with native libraries that progressively replace the APIs expected by the game.

| Layer | Responsibility |
|---|---|
| **PE loader** | Map the executable, apply relocations, resolve imports, and prepare TLS. |
| **GDK runtime** | Expose Xbox/GDK interfaces and methods through IIDs and vtables. |
| **Compatibility APIs** | Implement the required Win32, Xbox, and other dependencies. |
| **Linux backend** | Integrate graphics, audio, input, and window systems. |

The final goal includes Vulkan, PipeWire/PulseAudio/ALSA, evdev/gamepad, and Wayland/X11. These subsystems are not complete yet.

## Progress

### Target analysis

<div align="center">

| Metric | Result |
|:--|--:|
| Modules analyzed | **89** |
| Parsing failures | **0** |
| Imported functions | **14,697** |
| Dependency edges | **1,301** |
| Unresolved imports | **180** |
| Procedures identified in the EXE | **1,051,502** |
| Strings identified in the EXE | **95,365** |

</div>

- Target: 1 executable and 88 DLLs.
- Custom PE/COFF parser: headers, sections, regular and delay-loaded imports, exports, TLS, `.pdata`, and relocations.
- Ghidra 12.1.4 used for reverse engineering.
- Per-binary reports, dependency graph, A–F classification, and hashes are available in [`analysis/`](analysis/).

### Workspace crates

| Crate | Purpose |
|---|---|
| `pe-analyzer` | PE/COFF parsing and executable analysis. |
| `pe-loader` | Image builder and in-memory PE preparation. |
| `dependency-analyzer` | Dependency graph and analysis. |
| `api-database` | Evidence-backed API catalog. |
| `gdk-runtime` | IID catalog and `QueryApiImpl` entry point. |
| `task-queue` | Task queue with a worker thread. |
| `xbox-auth` | Microsoft/Xbox authentication and account management. |
| `netherite` | CLI and project integration. |

### Key finding: the GDK boundary

The executable does not directly implement Xbox APIs. It statically embeds the GDK *loader shim* and loads `xgameruntime.dll` at runtime, resolving six symbols:

| Symbol | Role |
|---|---|
| `QueryApiImpl` | Provides interfaces by IID. |
| `InitializeApiImpl`, `Ex`, `Ex2` | Runtime initialization. |
| `XErrorReport` | Official error reporting. |
| `UninitializeApiImpl` | Runtime shutdown. |

The analysis identified 82 calls to the `Xbl*` thunk dispatcher. This suggests the core unit of implementation is **IID + vtable method**, rather than simply every function found in the binary.

Evidence and details: [GDK decompilation report](analysis/reports/exe-gdk-decompilation.md).

## Additive installation

The planned layout places the `netherite` ELF and project libraries inside the game directory. **No original game file is replaced, edited, or removed.**

```text
<game folder>/
├── Minecraft.Windows.exe   # original — untouched
├── *.dll                   # original — untouched
├── netherite               # Netherite ELF64
├── libnetherite_*.so       # libraries added by the project
├── saves.json              # optional configuration
├── account.json            # accounts and credentials, when authenticated
└── ...
```

- The game directory is resolved in this order: `--game-dir` → `$NETHERITE_GAME_DIR` → executable directory → CWD → `./Minecraft26.63GDK`.
- Project libraries are resolved through `$ORIGIN`.
- Updates and uninstallation must only modify files identified as belonging to Netherite.
- Unknown files and original Minecraft files must be preserved.

See [ADR 0004 — Install layout](docs/adr/0004-install-layout.md).

## Usage

The commands below run tools currently available in the workspace. The launch command does not yet start the game completely.

```bash
# Diagnostics and analysis
cargo run -p netherite -- doctor
cargo run -p netherite -- analyze ./Minecraft26.63GDK
cargo run -p netherite -- analyze --deep ./Minecraft26.63GDK
cargo run -p netherite -- report

# Saves
cargo run -p netherite -- saves
cargo run -p netherite -- saves --init
cargo run -p netherite -- saves --create

# Authentication
cargo run -p netherite -- login
cargo run -p netherite -- accounts
cargo run -p netherite -- accounts --current
cargo run -p netherite -- accounts --use <XUID>
cargo run -p netherite -- refresh
cargo run -p netherite -- session
cargo run -p netherite -- logout

# Build and tests
cargo run -p netherite -- build
cargo run -p netherite -- test
```

All commands accept `--game-dir DIR`.

### Experimental loader execution

```bash
cargo run -p netherite --bin netherite-run -- --game-dir ./Minecraft26.63GDK
cargo run -p netherite --bin netherite-run -- --game-dir ./Minecraft26.63GDK --enter
```

`netherite-run` maps the PE, applies relocations, prepares the IAT, and sets section protections. With `--enter`, it prepares the TEB/PEB, `gs` base, TLS, and TLS callbacks before calling the entry point. Currently, 26 of 1,012 imports have real implementations; the remaining imports fail explicitly. Execution stops at the first unimplemented symbol.

## Saves

The optional configuration lives in `GAME_DIR/saves.json`. Nothing is created without an explicit request.

```bash
netherite saves
netherite saves --init
netherite saves --create
```

Relative paths are resolved from the configuration file's directory; `~` expands to `$HOME`. See [ADR 0005 — Saves config](docs/adr/0005-saves-config.md).

## Microsoft / Xbox authentication

Authentication is integrated into the Rust CLI. The implemented flow is:

```text
Microsoft Device Code
        ↓
   Xbox Live token
        ↓
       XSTS
        ↓
   Xbox profile
        ↓
 Minecraft Services
        ↓
  Entitlements + profile
```

```bash
netherite login
netherite accounts
netherite accounts --current
netherite accounts --use <XUID>
netherite refresh
netherite session
netherite logout
```

- Accounts and tokens are stored in `GAME_DIR/account.json`.
- The registry supports multiple accounts and selection by XUID.
- Writes are atomic; on Unix, the credential directory and file use restrictive permissions.
- `logout` removes the active account locally; it does not revoke tokens remotely.
- The legacy `loginxbox.sh` script has been removed. The Rust CLI is the authentication interface.

**Limitations:** browser/PKCE is not implemented. Integrating XUser/Xbl APIs with the game, achievements, multiplayer, and sessions still depends on the GDK runtime. A real login was validated with an alternative Client ID; Netherite's own Client ID received HTTP 403 at the Minecraft Services launcher login step, so validation with the project's own application remains pending.

Details: [authentication validation](docs/auth-validation.md) · [ADR 0007 — Microsoft auth in Rust](docs/adr/0007-microsoft-auth-rust.md).

## Roadmap

| Milestone | Goal | Status |
|---|---|---|
| **A** | PE loader, entry point, TEB/PEB, TLS, and import tracer. | In progress — 26 real imports; current blocker is `LoadLibraryA`. |
| **B** | GDK runtime, ABI and vtables by IID; task queue integration. | Pending. |
| **C** | First frame: window and D3D11/12 → Vulkan rendering. | Pending. |
| **D** | Evidence-backed API catalog and dependency analysis. | Tooling available; ongoing work. |

The complete prioritized list is in [`MISSING.md`](MISSING.md). Also see [ADR 0003 — Port strategy](docs/adr/0003-port-strategy.md).

## Known limitations

- The complete game boot has not been achieved yet.
- Vulkan graphics, audio, input, and the final distributable ELF are not ready.
- `gdk-runtime` exposes `QueryApiImpl` and hands out vtables for 9 interfaces (XUser, hidden, Xbl, XStore, XPackage, IXSystemImpl5, B884 and 7 generic); unimplemented slots return `E_NOTIMPL`. Unknown IIDs return `REGDB_E_CLASSNOTREG`.
- `task-queue` has a queue and worker thread, but does not yet implement dispatch ports or `XTaskQueueDispatch`.
- The `libHttpClient.GDK` PDB is unavailable, limiting symbol names and types.
- The game version must be validated during boot; unknown versions must fail explicitly.

See [`docs/limitations.md`](docs/limitations.md) for technical details.

## Repository structure

```text
crates/               Rust workspace
analysis/             reports, hashes, and evidence
docs/                 architecture, ADRs, and limitations
scripts/              automation and analysis tools
runtime/              native libraries and modules
native/               C/C++ ABI components, when needed
Minecraft26.63GDK/    original target — files preserved
```

## Contributing

Contributions are welcome, especially in reverse engineering, ABI, PE loader, GDK runtime, and Linux APIs.

1. Read [`AGENTS.md`](AGENTS.md) before changing the project.
2. Check [`MISSING.md`](MISSING.md) and [`docs/limitations.md`](docs/limitations.md) to understand the actual project status.
3. Include evidence and tests for every implementation.
4. Do not add stubs that return success without performing the corresponding operation.
5. Preserve the original Minecraft files.

Discussion and coordination: [Discord](https://discord.gg/jvMcEehyE).

## License and legal

No proprietary Minecraft assets or binaries are redistributed. The project does not aim to bypass DRM, anticheat, or licensing mechanisms. Authentication uses official Microsoft/Xbox flows.

---

<div align="center">

  **Netherite** · Reverse engineering, portability, and native Linux.

  <sub>Independent project, not affiliated with Mojang or Microsoft.</sub>

</div>
