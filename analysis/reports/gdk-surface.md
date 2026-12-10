# GDK / graphics surface scan

Target: `./Minecraft26.63GDK/Minecraft.Windows.exe` (323825664 bytes, sha256 `882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8`)

Search for ASCII token occurrences. This is a presence/absence signal, not proof of a call site; confirm with Ghidra/REA.

> This file is generated and overwritten by `netherite analyze --deep`.
> Manual evidence lives in `gdk-surface-evidence.md`.


Exception-directory functions: 991818
TLS callbacks: [244627600, 244594432]

| token | occurrences |
|---|---|
| `XGameRuntime` | 3 |
| `XGameActivation` | 1 |
| `XTaskQueue` | 5 |
| `XUser` | 42 |
| `XStore` | 9 |
| `XGameSave` | 0 |
| `XGameInvite` | 0 |
| `XNetworking` | 0 |
| `Xbl` | 322 |
| `Xal` | 44 |
| `PlayFab` | 94 |
| `GameInput` | 10 |
| `D3D11CreateDevice` | 1 |
| `D3D12CreateDevice` | 1 |
| `CreateDXGIFactory` | 2 |
| `IDXGIFactory` | 0 |
| `ID3D11Device` | 0 |
| `ID3D12Device` | 0 |
| `Vulkan` | 2 |
| `XInput` | 0 |
| `Direct3D` | 9 |
| `FMOD` | 171 |
| `fmod` | 5 |

## Ghidra import plan

```bash
/opt/ghidra/support/analyzeHeadless "$PWD/analysis/ghidra" netherite \
  -import "$PWD/./Minecraft26.63GDK/Minecraft.Windows.exe" \
  -scriptPath "$PWD/scripts/ghidra" -postScript ExportFunctions.java
/opt/ghidra/support/analyzeHeadless "$PWD/analysis/ghidra" netherite \
  -import "$PWD/./Minecraft26.63GDK/libHttpClient.GDK.dll" \
  -scriptPath "$PWD/scripts/ghidra" -postScript ExportFunctions.java
/opt/ghidra/support/analyzeHeadless "$PWD/analysis/ghidra" netherite \
  -import "$PWD/./Minecraft26.63GDK/fmod.dll" \
  -scriptPath "$PWD/scripts/ghidra" -postScript ExportFunctions.java
```

## Observed component signals

- `XGameRuntime` × 3 — GDK runtime surface present
- `XGameActivation` × 1 — audio/other surface present
- `XTaskQueue` × 5 — GDK runtime surface present
- `XUser` × 42 — GDK runtime surface present
- `XStore` × 9 — GDK runtime surface present
- `Xbl` × 322 — Xbox/PlayFab service surface present
- `Xal` × 44 — Xbox/PlayFab service surface present
- `PlayFab` × 94 — Xbox/PlayFab service surface present
- `GameInput` × 10 — input API surface present
- `D3D11CreateDevice` × 1 — Direct3D/DXGI surface present
- `D3D12CreateDevice` × 1 — Direct3D/DXGI surface present
- `CreateDXGIFactory` × 2 — Direct3D/DXGI surface present
- `Vulkan` × 2 — graphics: native Linux target referenced in binary
- `Direct3D` × 9 — Direct3D/DXGI surface present
- `FMOD` × 171 — audio/other surface present
- `fmod` × 5 — audio/other surface present
