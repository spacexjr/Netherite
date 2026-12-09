# Microsoft.UI.Xaml.Controls.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Xaml.Controls.dll`
- size: 6590536 bytes
- sha256: `bebc6b146837c99ed902c186e8947a4088fe852c8f66f5eb5ba3442e52de3015`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0xdd660
- alignment: section 0x1000, file 0x200
- timestamp: 3625377025
- TLS: true
- TLS callbacks: 0xdd170, 0xdd1f0
- x64 exception-directory functions: 26599
- relocation blocks (approx): 6472

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x46b8d1 | 0x400 | 0x46ba00 | XR |
| .rdata | 0x46d000 | 0x17b3f2 | 0x46be00 | 0x17b400 | R |
| .data | 0x5e9000 | 0xb0a5 | 0x5e7200 | 0x1200 | RW |
| .pdata | 0x5f5000 | 0x4ded4 | 0x5e8400 | 0x4e000 | R |
| .rsrc | 0x643000 | 0x498 | 0x636400 | 0x600 | R |
| .reloc | 0x644000 | 0xfcd8 | 0x636a00 | 0xfe00 | R |

## Imports

| library | functions | delay |
|---|---|---|
| USER32.dll | 13 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 2 | no |
| api-ms-win-core-errorhandling-l1-1-2.dll | 1 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-localization-l1-2-0.dll | 2 | no |
| api-ms-win-core-heap-l2-1-0.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 3 | no |
| api-ms-win-core-com-l1-1-0.dll | 7 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 7 | no |
| api-ms-win-core-synch-l1-2-0.dll | 2 | no |
| api-ms-win-core-profile-l1-1-0.dll | 2 | no |
| api-ms-win-core-synch-l1-1-0.dll | 10 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 7 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 1 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 2 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-registry-l1-1-0.dll | 1 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| d2d1.dll | 1 | no |
| api-ms-win-appmodel-runtime-l1-1-0.dll | 1 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-string-l1-1-0.dll | 9 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 3 | no |
| api-ms-win-crt-math-l1-1-0.dll | 19 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 9 | no |
| KERNEL32.dll | 39 | no |
| OLEAUT32.dll | 5 | no |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- DllGetActivationFactory @1 rva 0x55dc0
- DeinitializeMUXC @2 rva 0x4458f0
- DllCanUnloadNow @3 rva 0x445970
- DllMain @4 rva 0x125da0
- SendTelemetryOnSuspend @5 rva 0x266c10

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
