# Microsoft.UI.Designer.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Designer.dll`
- size: 120864 bytes
- sha256: `d853994adccf0bedb270234950a13aae85625858b286f8a3f480a1d2f8de8b27`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1e30
- alignment: section 0x1000, file 0x1000
- timestamp: 3011813802
- TLS: true
- x64 exception-directory functions: 279
- relocation blocks (approx): 43

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xd38c | 0x1000 | 0xe000 | XR |
| fothk | 0xf000 | 0x1000 | 0xf000 | 0x1000 | XR |
| .rdata | 0x10000 | 0x5684 | 0x10000 | 0x6000 | R |
| .data | 0x16000 | 0xd00 | 0x16000 | 0x1000 | RW |
| .pdata | 0x17000 | 0xd14 | 0x17000 | 0x1000 | R |
| .didat | 0x18000 | 0x28 | 0x18000 | 0x1000 | RW |
| .rsrc | 0x19000 | 0x438 | 0x19000 | 0x1000 | R |
| .reloc | 0x1a000 | 0x20c | 0x1a000 | 0x1000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 8 | no |
| api-ms-win-core-synch-l1-2-0.dll | 5 | no |
| api-ms-win-core-synch-l1-1-0.dll | 13 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 3 | no |
| api-ms-win-core-com-l1-1-0.dll | 2 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 2 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 2 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 2 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 2 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| COMCTL32.dll | 3 | no |
| USER32.dll | 3 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-crt-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-memory-l1-1-0.dll | 2 | no |
| Microsoft.Internal.FrameworkUdk.dll | 4 | yes |

## Exports

- DllCanUnloadNow @1 rva 0xadc0
- DllGetActivationFactory @2 rva 0xae20
- DllGetClassObject @3 rva 0xb010

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
