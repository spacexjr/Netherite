# dwmcorei.dll

## Identity

- path: `./Minecraft26.63GDK/dwmcorei.dll`
- size: 2848800 bytes
- sha256: `267135706d1f20c41d11f37240cab5b993b1f33652b27652f37bfd763f37167c`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x8980
- alignment: section 0x1000, file 0x1000
- timestamp: 132264283
- TLS: true
- x64 exception-directory functions: 4984
- relocation blocks (approx): 1525

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x1a9484 | 0x1000 | 0x1aa000 | XR |
| fothk | 0x1ab000 | 0x1000 | 0x1ab000 | 0x1000 | XR |
| .rdata | 0x1ac000 | 0xbb81a | 0x1ac000 | 0xbc000 | R |
| .data | 0x268000 | 0x6960 | 0x268000 | 0x2000 | RW |
| .pdata | 0x26f000 | 0xe9a0 | 0x26a000 | 0xf000 | R |
| .didat | 0x27e000 | 0x88 | 0x279000 | 0x1000 | RW |
| .rsrc | 0x27f000 | 0x36a58 | 0x27a000 | 0x37000 | R |
| .reloc | 0x2b6000 | 0x3bec | 0x2b1000 | 0x4000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| Microsoft.UI.Composition.OSSupport.dll | 6 | no |
| d2d1.dll | 5 | no |
| d3d11.dll | 1 | no |
| D3DCOMPILER_47.dll | 4 | no |
| dxgi.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 5 | no |
| api-ms-win-core-synch-l1-2-0.dll | 3 | no |
| api-ms-win-core-synch-l1-1-0.dll | 21 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 2 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 6 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 8 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 13 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 4 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-registry-l1-1-0.dll | 4 | no |
| api-ms-win-core-profile-l1-1-0.dll | 2 | no |
| api-ms-win-power-setting-l1-1-0.dll | 2 | no |
| api-ms-win-core-errorhandling-l1-1-2.dll | 1 | no |
| api-ms-win-core-memory-l1-1-0.dll | 1 | no |
| api-ms-win-core-synch-l1-2-1.dll | 2 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 3 | no |
| api-ms-win-core-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 1 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 1 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 4 | no |
| api-ms-win-core-realtime-l1-1-0.dll | 1 | no |
| api-ms-win-core-processthreads-l1-1-3.dll | 1 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 2 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 3 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 1 | no |
| api-ms-win-crt-math-l1-1-0.dll | 30 | no |
| api-ms-win-crt-string-l1-1-0.dll | 1 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 4 | no |
| marshal.dll | 22 | no |
| CoreMessagingXP.dll | 5 | no |
| Microsoft.InputStateManager.dll | 9 | no |
| KERNEL32.dll | 19 | no |
| USER32.dll | 8 | no |
| ntdll.dll | 11 | no |
| api-ms-win-dx-d3dkmt-l1-1-0.dll | 3 | no |
| api-ms-win-dx-d3dkmt-l1-1-1.dll | 1 | no |
| dcomp.dll | 1 | no |
| Microsoft.Internal.FrameworkUdk.dll | 10 | no |
| OLEAUT32.dll | 1 | yes |
| WindowsCodecs.dll | 1 | yes |
| NInput.dll | 9 | yes |
| wuceffectsi.dll | 2 | yes |

Notable imported symbols:

- `D3D11CreateDevice`
- `D3DLoadModule`
- `D3DCreateFunctionLinkingGraph`
- `D3DCreateLinker`
- `D3DCreateBlob`
- `CreateDXGIFactory1`
- `fmodf`
- `fmod`
- `D3DKMTCloseAdapter`
- `D3DKMTEscape`
- `D3DKMTQueryAdapterInfo`
- `D3DKMTOpenAdapterFromLuid`

## Exports

- LiftedCompositionEngine_Initialize @1 rva 0x11e780
- LiftedCompositionEngine_Uninitialize @2 rva 0x11e8c0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
