# DwmSceneI.dll

## Identity

- path: `./Minecraft26.63GDK/DwmSceneI.dll`
- size: 2369568 bytes
- sha256: `1472e3f3ad9367a1f74891e49a31b15dc16596349ee85e8a6ec1c17fa55516dc`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0xcb60
- alignment: section 0x1000, file 0x1000
- timestamp: 1942211903
- TLS: true
- TLS callbacks: 0x181e0, 0x18260
- x64 exception-directory functions: 3627
- relocation blocks (approx): 1057

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x133ff4 | 0x1000 | 0x134000 | XR |
| fothk | 0x135000 | 0x1000 | 0x135000 | 0x1000 | XR |
| .rdata | 0x136000 | 0xeebec | 0x136000 | 0xef000 | R |
| .data | 0x225000 | 0x12700 | 0x225000 | 0xc000 | RW |
| .pdata | 0x238000 | 0xaa04 | 0x231000 | 0xb000 | R |
| .rsrc | 0x243000 | 0x418 | 0x23c000 | 0x1000 | R |
| .reloc | 0x244000 | 0x29a4 | 0x23d000 | 0x3000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 18 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 6 | no |
| api-ms-win-crt-math-l1-1-0.dll | 27 | no |
| api-ms-win-crt-string-l1-1-0.dll | 12 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 8 | no |
| Microsoft.UI.Composition.OSSupport.dll | 4 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 4 | no |
| api-ms-win-core-synch-l1-1-0.dll | 13 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 4 | no |
| api-ms-win-core-localization-l1-2-0.dll | 2 | no |
| api-ms-win-core-debug-l1-1-0.dll | 4 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 3 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 4 | no |
| api-ms-win-core-errorhandling-l1-1-2.dll | 1 | no |
| api-ms-win-core-profile-l1-1-0.dll | 2 | no |
| api-ms-win-core-sysinfo-l1-2-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 3 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 2 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-com-l1-1-0.dll | 2 | no |
| api-ms-win-core-psapi-l1-1-0.dll | 1 | no |
| d3d11.dll | 1 | no |
| d2d1.dll | 1 | no |
| dxgi.dll | 1 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 5 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 8 | no |
| api-ms-win-core-synch-l1-2-0.dll | 5 | no |

Notable imported symbols:

- `fmodf`
- `D3D11CreateDevice`
- `CreateDXGIFactory1`

## Exports

- CreateDwmSceneRenderer @1 rva 0x1cbe0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
