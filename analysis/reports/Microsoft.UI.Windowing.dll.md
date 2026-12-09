# Microsoft.UI.Windowing.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Windowing.dll`
- size: 550944 bytes
- sha256: `e841180fb081902cc962832893fb3f68e480efdd7651f95e63d0ddda707aa0c0`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1910
- alignment: section 0x1000, file 0x1000
- timestamp: 1021211152
- TLS: true
- x64 exception-directory functions: 2010
- relocation blocks (approx): 762

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x544ec | 0x1000 | 0x55000 | XR |
| fothk | 0x56000 | 0x1000 | 0x56000 | 0x1000 | XR |
| .rdata | 0x57000 | 0x22e8a | 0x57000 | 0x23000 | R |
| .data | 0x7a000 | 0x1100 | 0x7a000 | 0x1000 | RW |
| .pdata | 0x7c000 | 0x5e38 | 0x7b000 | 0x6000 | R |
| .didat | 0x82000 | 0x28 | 0x81000 | 0x1000 | RW |
| .reloc | 0x83000 | 0x1e24 | 0x82000 | 0x2000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 1 | no |
| Microsoft.UI.Windowing.Core.dll | 11 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 8 | no |
| api-ms-win-core-synch-l1-1-0.dll | 17 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 8 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 2 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 7 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-2-0.dll | 1 | no |
| api-ms-win-core-kernel32-legacy-l1-1-1.dll | 1 | no |
| api-ms-win-core-largeinteger-l1-1-0.dll | 1 | no |
| api-ms-win-ntuser-sysparams-l1-1-0.dll | 3 | no |
| api-ms-win-core-registry-l1-1-0.dll | 5 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 1 | no |
| api-ms-win-core-com-l1-1-0.dll | 3 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-synch-l1-2-0.dll | 6 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 1 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 2 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 4 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 1 | no |
| USER32.dll | 45 | no |
| api-ms-win-rtcore-ntuser-private-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 6 | no |
| api-ms-win-crt-string-l1-1-0.dll | 1 | no |
| api-ms-win-crt-math-l1-1-0.dll | 4 | no |
| api-ms-win-core-delayload-l1-1-1.dll | 1 | no |
| api-ms-win-core-delayload-l1-1-0.dll | 1 | no |
| api-ms-win-shcore-scaling-l1-1-1.dll | 1 | yes |
| dwmapi.dll | 2 | yes |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- DllGetActivationFactory @1 rva 0x47b50

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
