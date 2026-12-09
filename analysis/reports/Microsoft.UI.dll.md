# Microsoft.UI.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.dll`
- size: 174152 bytes
- sha256: `18c5f6604ea04e6b940593a73313efa838d149f3a67924a65139d8cd37e8c749`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1530
- alignment: section 0x1000, file 0x1000
- timestamp: 2407166401
- TLS: true
- x64 exception-directory functions: 648
- relocation blocks (approx): 69

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x13fa0 | 0x1000 | 0x14000 | XR |
| fothk | 0x15000 | 0x1000 | 0x15000 | 0x1000 | XR |
| .rdata | 0x16000 | 0xb320 | 0x16000 | 0xc000 | R |
| .data | 0x22000 | 0x1080 | 0x22000 | 0x1000 | RW |
| .pdata | 0x24000 | 0x1e60 | 0x23000 | 0x2000 | R |
| .didat | 0x26000 | 0x48 | 0x25000 | 0x1000 | RW |
| .rsrc | 0x27000 | 0x408 | 0x26000 | 0x1000 | R |
| .reloc | 0x28000 | 0x310 | 0x27000 | 0x1000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 2 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-string-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-synch-l1-1-0.dll | 11 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 7 | no |
| api-ms-win-core-synch-l1-2-0.dll | 4 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 1 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 3 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 1 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 1 | no |
| ext-ms-win-rtcore-ntuser-sysparams-l1-1-0.dll | 1 | no |
| api-ms-win-appmodel-runtime-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-core-memory-l1-1-0.dll | 2 | no |
| OLEAUT32.dll | 4 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 1 | no |
| api-ms-win-core-com-l1-1-0.dll | 2 | no |
| api-ms-win-core-com-l1-1-1.dll | 1 | no |
| ext-ms-win-ntuser-window-l1-1-0.dll | 1 | yes |
| Microsoft.UI.Windowing.Core.dll | 6 | yes |

## Exports

- DllCanUnloadNow @1 rva 0x10c00
- DllGetActivationFactory @2 rva 0x10cb0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
