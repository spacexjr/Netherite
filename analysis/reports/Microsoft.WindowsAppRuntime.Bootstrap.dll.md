# Microsoft.WindowsAppRuntime.Bootstrap.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.WindowsAppRuntime.Bootstrap.dll`
- size: 399944 bytes
- sha256: `9f3747276973561e1cfa7bdb44e7b5ca836b5ce37475e181322b45d9be295cb0`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x25740
- alignment: section 0x1000, file 0x200
- timestamp: 1276854470
- TLS: true
- x64 exception-directory functions: 671
- relocation blocks (approx): 67

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x2d12d | 0x400 | 0x2d200 | XR |
| .rdata | 0x2f000 | 0x2e56a | 0x2d600 | 0x2e600 | R |
| .data | 0x5e000 | 0x1d80 | 0x5bc00 | 0xa00 | RW |
| .pdata | 0x60000 | 0x1f74 | 0x5c600 | 0x2000 | R |
| .didat | 0x62000 | 0x28 | 0x5e600 | 0x200 | RW |
| .rsrc | 0x63000 | 0x4f8 | 0x5e800 | 0x600 | R |
| .reloc | 0x64000 | 0x2a0 | 0x5ee00 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 11 | no |
| KERNEL32.dll | 50 | no |
| ole32.dll | 5 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 3 | no |
| OLEAUT32.dll | 5 | no |
| USER32.dll | 2 | no |
| RPCRT4.dll | 1 | no |
| SHELL32.dll | 1 | no |
| api-ms-win-appmodel-runtime-l1-1-1.dll | 1 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 2 | no |
| api-ms-win-crt-private-l1-1-0.dll | 35 | no |
| api-ms-win-core-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-synch-l1-1-0.dll | 7 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-util-l1-1-0.dll | 2 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 5 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 2 | no |
| api-ms-win-core-processthreads-l1-1-1.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-memory-l1-1-0.dll | 2 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 1 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 2 | no |
| Microsoft.WindowsAppRuntime.dll | 4 | yes |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- MddBootstrapInitialize @1 rva 0x81a0
- MddBootstrapInitialize2 @2 rva 0x81b0
- MddBootstrapShutdown @3 rva 0x8980
- MddBootstrapTestInitialize @4 rva 0x8dc0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
