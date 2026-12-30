# Boot Init Analysis — Ghidra Findings (2026-12-30)

## Query Method

Ghidra headless on the existing project `analysis/ghidra/netherite` (3.6 GB, Minecraft.Windows.exe).
Pre-script: `DisableAnalyzers.java` (19 analyzers disabled). Post-script: `BootAnalysis.java`
(output: `/tmp/boot_analysis.txt`, 65 MB).

## Key Findings

### 1. 0x14f99ff70 is Guard Dispatch (CFG)

The IAT slot at `0x14f99ff70` is `__guard_dispatch_icall` — the Control Flow Guard
dispatch thunk. In the original Windows build it holds `0x14eea64f0` (`ff e0` = `jmp rax`).

The init functions call it as:
```asm
mov  rcx, [0x15233e1a8]   ; rcx = global instance
mov  rax, [rcx]            ; rax = vtable
mov  rax, [rax+8]          ; rax = vtable[1] (allocator)
mov  rdx, 0x20
call [0x14f99ff70]        ; guard_dispatch_icall -> jmp rax (allocator)
```

### 2. Init Functions (0x140073xxx) Are Announcement Registrations

Each init function follows the same pattern:
1. Zero the global pair (e.g. `0x1528c0c90`/`0x1528c0ca0`/`0x1528c0ca8`).
2. Call guard-dispatch to allocate 0x20 bytes (via vtable[1] of the global instance).
3. Copy a hardcoded string into the allocated buffer (e.g. "LoginAnnouncement", "MarketplaceAnnouncement", "ToastNotification", "showMessageBadges", "showInvitationBadges", "AnimatedMarketplaceButton").
4. Register a callback via `FUN_14e935c10` (e.g. `FUN_1400739d0`, `FUN_140073af0`, etc.).
5. Return `(lVar5 != 0) - 1`.

Functions decompiled:
- `0x140073940` → "LoginAnnouncement" → callback `FUN_1400739d0`
- `0x140073a60` → "MarketplaceAnnouncement" → callback `FUN_140073af0`
- `0x140073b80` → "ToastNotification" → callback `FUN_140073c10`
- `0x140073ca0` → "showMessageBadges" → callback `FUN_140073d30`
- `0x140073dc0` → "showInvitationBadges" → callback `FUN_140073e50`
- `0x140073ee0` → "AnimatedMarketplaceButton" → callback `FUN_140073f70`

### 3. Null Slots

- `0x14f9a8c48` — 69 967 xrefs. Used by JIT/V8/cohtml code (`0x140073c80` calls it).
  Currently set to a ret stub. JIT calls through it return immediately.
- `0x14f99ff70` — 1 070 650 xrefs. Guard dispatch slot. Currently hooked to `guard_disp`
  (safe dispatcher). When target is 0, returns a ret-filled page.

### 4. Global Instance

- `0x15233e1a8` holds the global instance pointer (at runtime, set during CRT init).
- Instance at `0x15233de18`; vtable[1] = allocator (`0x1409bb7e0`, hooked).
- Vtable is valid at runtime; guard-dispatch calls pass the PE text range check.

### 5. Why Init Functions Were Patched to Ret

The init functions were patched to ret because:
- Guard-dispatch slot was null/ret-stub → allocation returned 0 → `if (pcVar4 == 0)` → `FUN_1409bc760(0x20)` (abort/trap).
- With guard-dispatch now hooked (guard_disp), allocations should work.

### 6. Why Un-Patching Caused Crashes

When init functions were un-patched (6 functions), the boot crashed with SIGSEGV at
`rip=0x7ffff7f98000` (guard_helper's RET_PAGE) with `rcx=0x15233de18`. This means
code called a vtable slot of the global instance that points to a ret-filled page,
and the `ret` instruction popped a garbage return address.

The init functions register callbacks and set globals. The registered callbacks
(`FUN_1400739d0`, etc.) or the globals they set may be read by code that expects
real function pointers, not ret stubs.

### 7. Recommended Next Steps

1. Un-patch ONE init function at a time, starting with `0x140073940` (LoginAnnouncement).
2. After each, check if the crash point changes.
3. If a specific init function's callback causes the crash, investigate that callback.
4. Alternatively, manually initialize the globals (set `0x1528c0c90` etc. to allocated
   buffers) without running the full init function, to avoid callback registration.
5. The null-call loop (rcx=0xd4c25870, JIT structure) is a separate issue — likely
   V8/cohtml needs initialization that depends on these globals.

## Artifacts

- `scripts/ghidra/BootAnalysis.java` — Ghidra post-script used.
- `/tmp/boot_analysis.txt` — full output (65 MB, not committed).
- `analysis/reports/exe-gdk-decompilation.md` — prior decompilation report.
