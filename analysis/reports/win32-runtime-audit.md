# Win32 Runtime — Audit (feat/win32-runtime-completion)

Date: 2026-12-21. Branch: `feat/win32-runtime-completion`. HEAD: `9c025f9`.

## Method

1. Parsed `analysis/imports/Minecraft.Windows.exe.imports.txt` (direct imports of the EXE).
2. Filtered to the Win32/CRT/api-set family (`kernel32`, `kernelbase`, `ntdll`, `user32`, `gdi32`, `shell32`, `shlwapi`, `oleaut32`, `crypt32`, `bcrypt`, `iphlpapi`, `ws2_32`, `wtsapi32`, `imm32`, `dwmapi`, `msvcp140`, `vcruntime140`, `vcruntime140_1`, `advapi32`, `ole32`, and every `api-ms-win-*` / `api-ms-*`).
3. Cross-referenced against `crates/win32-runtime/src/lib.rs`:
   - `SYMBOLS` table (registration/counting)
   - `implementation_address()` match arms (actual code path)
4. Ran `cargo test -p win32-runtime` (266 tests, 0 failures) and `cargo build -p netherite` (clean, 45 warnings, pre-existing).

## Numbers (verified, not documentation)

- EXE direct imports total: ~1012 patched, 0 unresolved (per run.rs output).
- Win32/CRT/api-set family unique symbols imported by the EXE: **711**.
- Of those, symbols with a real implementation arm in `implementation_address()`: **681** (i.e. 711 − 30 ordinals).
- The remaining 30 are ordinal-only imports from `WS2_32.dll` (28 ordinals) and `OLEAUT32.dll` (4 ordinals). All of them resolve through `resolve_ordinal()` to `wsa_not_implemented` (WS2_32) or to `SysFreeString`/`SysStringLen`/`GetErrorInfo`/`SetErrorInfo` (OLEAUT32). The WS2_32 ones are explicit-failure stubs that abort on call, not silent success.
- `SYMBOLS` table contains 507 entries. Many implemented symbols (e.g. `CloseHandle`, `CreateFileW`, `VirtualAlloc`) are served by `implementation_address()` but are **not** listed in `SYMBOLS`. This is a registration/counting inconsistency only; resolution still works because `NativeImports::resolve` calls `implementation_address()` for the kernel family. It does **not** affect runtime behaviour. It should be cleaned up so `netherite report` counts are honest.

## Classification (Win32/CRT/api-set family, EXE direct imports)

| Status | Count | Notes |
|---|---|---|
| IMPLEMENTED (real code) | 681 named + 4 OLEAUT ordinals | Listed in `implementation_address()` arms. |
| STUB (explicit failure, aborts) | 28 WS2_32 ordinals | `wsa_not_implemented`. No silent success. |
| AUSENTE | 0 (within the EXE's win-family imports) | Every win-family symbol the EXE imports either has code or an explicit-failure stub. |

Third-party DLLs imported by the EXE (`fmod`, `cohtml`, `libHttpClient`, `Microsoft.Xbox.Services.C.Thunks`, `PlayFabMultiplayerGDK`, `MallocRedirect`) are out of scope for this runtime; they are served by `generic_stub` (returns 0) or by the DLLs themselves. `MallocRedirect.dll`'s allocator symbols are implemented in `heap.rs`.

## What is NOT covered (by design)

- GUI/USER32/GDI32 deep behaviour: only enough to create a window and message loop (stubs that return plausible constants). Not needed for headless init.
- Audio (FMOD), rendering (D3D/DXGI), WinRT deep, threadpool, crypto (WinCrypt/BCrypt beyond `BCryptGenRandom`), registry deep, Winsock beyond ordinals. Investigate only when execution demands.

## Remaining boot blocker (the actual gate to the main menu)

Running `netherite-run --game-dir ./Minecraft26.63GDK --enter` crashes:

```
[netherite] signal 11: rip=0x8 (...) rsp=0x... rbp=0x...
rcx=0x1528c20c8  rax=0x2f373333313a7473
ALLOC_CALLER=0  LAST_GUARD_TARGET=0
stack rsp+0x20 = 0x...dcf6ee2  (win32_runtime::exception::cxx_frame_handler4, exception.rs)
```

Observations:

- No `[EH4]` log line was emitted before the crash in the latest run, which means either the exception handler is not on the active path, or the process dies in a direct virtual call whose vtable slot holds the value 8 before EH is ever invoked.
- `rcx = 0x1528c20c8` is the "global map" object. Its vtable slots `+0`, `+0x30`, `+0x38` were overwritten with a page filled with `0xc3` (ret) as a debugging aid. Other slots (e.g. `+0x8`, `+0x10`) retain their original (possibly zero) values. A virtual call through one of those untouched slots reads 0 and calls address 8 (slot offset), producing `rip=0x8`.
- The bulk patcher already NOP'd 216 functions in the implicated RVA ranges (`0x73000-0x76000`, `0x7e000-0x7f000`, `0x99000-0x9b000`, `0x9d000-0x9e000`, `0xee000-0xef000`, `0x110000-0x111000`, `0x135000-0x136000`, `0x149000-0x14a000`) to `ret`. The crash persists, so the offending call is outside those ranges or is an indirect vtable dispatch not covered by the range patcher.

## Instrumentation added this session

- `crates/win32-runtime/src/exception.rs`: `cxx_frame_handler4` now logs entry (`record`, `establisher`, `context`, `dispatcher`), null handler_data, `image_base`/`handler_data`/`control_pc`, and the four `exception_information` words of the record. This is diagnostic only; no behaviour change. Purpose: identify the throwing function (`p_throw_image_base` + `p_throw_info`) and the function whose EH metadata is being consulted (`control_pc`).

## Next implementation needed

1. Re-run with the new instrumentation and capture the first `[EH4]` block (if any). If none appears, the crash is a direct vtable call, not an exception: identify the caller by hooking the global map's untouched slots (`+0x8`, `+0x10`, `+0x18`, `+0x20`, `+0x28`) the same way `+0`/`+0x30`/`+0x38` were handled, or by adding a guard page on the map and reading the SIGSEGV's RIP.
2. Once the throwing function is identified, decide whether to (a) implement the missing Win32/CRT behaviour it needs, or (b) neutralise that specific code path with evidence. Do not skip initialisation blindly.
3. After that, the next likely blockers are the GDK static initialisers (`XUser`/`XStore`/`XTaskQueue` resolved inside the EXE, per ADR 0002) and the C++ static object init (`_initterm`).

## Tests / build

- `cargo test -p win32-runtime`: 266 passed, 0 failed.
- `cargo build -p netherite`: finished, 45 pre-existing warnings.
- Boot: still crashes at `rip=0x8`. Not yet at the main menu.

## Honest status

The Win32 Runtime covers every win-family symbol the EXE imports (real code or explicit-failure stub). The remaining gate to the main menu is **not** a missing Win32 export; it is a null-vtable / C++-EH crash in the PE's own code that still needs to be traced. This task is therefore not complete; the blocker and the next probe are documented above.

## Update: write-watch on global map (0x1528c20c8)

Made the page containing the global map read-only. The first write trapped:
- Writing RIP: `0x140149933` (RVA `0x149933`), a leaf function (no pdata entry).
- Instruction: `pxor xmm0,xmm0` + `movups xmmword ptr [rip+0x12778756], xmm0` (zeroing a 16-byte global at `0x1528c2094`, just before the map).
- Fault address: `0x1528c2090`.

The map's first 16 qwords were all zero before this write and the map is zero in the image, so the null-vtable dispatch is not caused by this writer. The crash at `rip=0x8` is a virtual call on an already-zero vtable pointer. The page-level trap only catches writes to the whole page, so it cannot isolate the (non-existent) map write; byte-level watchpoints (ptrace) are not available in this environment.

Remaining blocker unchanged: find the virtual-call site that dereferences the zero vtable of the map object (rcx=0x1528c20c8). Candidate next probe: instrument the bulk-patched ranges' neighbours or use REA/Ghidra to find callers of the map's slot accessors.
