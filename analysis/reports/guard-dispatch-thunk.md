# Guard-dispatch thunk (image+0xeea64f0)

## Evidence

- Image base (preferred): `0x140000000`.
- Thunk address: `image + 0xeea64f0` = `0x14eea64f0`.
- Thunk bytes: `ff e0` (`jmp rax`).
- Guard-dispatch slot: `0x14f99ff70` (`.rdata`), value `0x14eea64f0`.
- The slot carries an `IMAGE_REL_BASED_DIR64` base relocation (type 10).
- The slot is read with RIP-relative `mov rdi/qword ptr [rip+...]` and then called as an indirect call, e.g. at `0x1414df11c`:
  `mov rax, r10; call rdi`.
- The slot is used throughout the executable as `PTR__guard_dispatch_icall_14f99ff70`.

## Nature of the crash

The thunk itself is the CFG guard-dispatch stub (`jmp rax`). It is valid. The crash happened because the pointer handed out by `QueryApiImpl` was the vtable itself instead of an interface instance. The executable then did:

1. `mov r10, [rax]` — reading the first vtable slot as a vtable pointer;
2. `mov r10, [r10+0x40]` — reading data from that function;
3. `call qword ptr [0x14f99ff70]` with `rax = r10`.

With a null/garbage `r10`, the guard stub executed `jmp rax` and faulted at `0x14eea64f0`.

## Root cause

`QueryApiImpl` returned a vtable pointer. COM-style callers expect an interface instance whose first field is the vtable pointer. Returning the vtable made `*rcx`/`*rax` interpret vtable bytes as a vtable.

## Fix

- `crates/win32-runtime/src/gdkruntime.rs`: return persistent instances (`XUserInstance`, `HiddenInstance`, `E349Instance`, `I073BInstance`) whose first field is the vtable pointer.
- `crates/gdk-runtime/src/lib.rs`: apply the same instance-return model to its `QueryApiImpl`.

## Tests

- `cargo test -p gdk-runtime` — 15 tests passed.
- `cargo test -p win32-runtime gdkruntime` — 5 tests passed.
- `cargo clippy -p gdk-runtime -- -D warnings` — clean.

## Remaining validation

The guard-dispatch crash is addressed by the instance-return fix. A later real run still reaches a separate deliberate trap at `image+0x3b1176`; that is not the thunk crash and is outside this step.
