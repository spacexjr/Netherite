# XStore internal hooking — investigation (attempt)

## Goal

Locate the vtables / slot offsets of the OneStore methods `initialize(void)` and
`_initializeLicense(std::weak_ptr<Social::User>)` (and the AccessTokenFetcher's
`getAccessTokens`) inside `Minecraft.Windows.exe`, so they can be redirected to
Rust shims in `netherite-run`.

## Evidence gathered (Ghidra headless, project `analysis/ghidra/netherite`)

Scripts: `scripts/ghidra/FindXStoreStrings.java`, `FindXStoreXrefs.java`,
`FindOneStoreRTTI.java`, `FindOneStoreRTTI2.java`, `DecompOne.java`.

Log: `analysis/reports/xstore-strings-ghidra.log`.

### Functions found

| Address | Role |
|---|---|
| `0x1454df7f0` | RTTI type-registration helper. Referenced by the short class-name strings `OneStorePurchaseProduct` (0x14f53f990), `OneStoreQueryPurchases` (0x14f557082), `OneStoreAccessTokenFetcher` (0x14f56db10). Decompilation shows it allocates an object of size 0x2b8 and installs vtable `0x14f251b20`. |
| `0x1407fd730` | Referenced by `realmsSettingsScreen.xboxOneStoreDisplayName` (0x14f5d502d). Large settings-screen handler; not the OneStore constructor. |

### Method-signature strings (RTTI / `__FUNCSIG__` style, unreferenced by Ghidra)

- `virtual Bedrock::Threading::Async<bool> __cdecl OneStore::initialize(void)` @ `0x14f829132`
- `Bedrock::Threading::Async<HRESULT> __cdecl OneStore::_initializeLicense(std::weak_ptr<Social::User>)` @ `0x14f82c828`
- `virtual Bedrock::Threading::Async<std::shared_ptr<AccessTokenResult>> __cdecl OneStoreAccessTokenFetcher::getAccessTokens(...)` @ `0x14f82600e`

These strings have **zero references** reported by Ghidra's reference manager and
zero raw 4/8-byte pointer matches in the file. They are RTTI function-type names
embedded in data tables that Ghidra does not cross-reference automatically; they
are not directly callable entry points.

### Short RTTI class names found

`OneStorePurchaseProduct`, `OneStoreQueryPurchases`, `OneStoreAccessTokenFetcher`
(plus source-file paths). No plain `OneStore` / `.?AVOneStore@@` type descriptor
was recovered, so the base class vtable could not be located via RTTI.

## Blocker

- The OneStore base class RTTI type descriptor (`.?AVOneStore@@` or namespaced
  variant) is not present among the recovered short RTTI names, and the method
  signature strings are unreferenced, so the vtable address and slot offsets for
  `initialize` / `_initializeLicense` / `getAccessTokens` could not be derived
  statically with the current tooling.
- Required next step: either (a) locate the type descriptor by scanning for the
  decorated name with namespace (`OneStore@...`), or (b) dynamic tracing of a
  running instance to capture the vtable pointer, then map slots.

## Status

- `OneStore` methods remain unhooked. The XStore surface in `gdk-runtime`
  stays an honest `E_NOTIMPL` placeholder (see `crates/gdk-runtime/src/lib.rs`).
- No stubs were added; no files in `Minecraft26.63GDK/` were modified.
## Additional attempt (RTTI3 scan)

Scanned every string containing both `OneStore` and `@@` (MSVC RTTI decorated-name
marker). Result: only the two lambda type descriptors (`OneStore5x5Redeemer` and
`LegacyRealmsTransactionHandler`), both with zero references. Confirms that the
`OneStore` base class has no recoverable RTTI type descriptor in this image, so
vtable/slot recovery via RTTI is not possible with static analysis alone.
