# Microsoft.Windows.ApplicationModel.Resources.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.Windows.ApplicationModel.Resources.dll`
- size: 157256 bytes
- sha256: `c95acc8556e39387744696e6b6b9e835cf7515ca409351cc798393d3ad6392a1`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0xfd20
- alignment: section 0x1000, file 0x200
- timestamp: 4280547487
- TLS: false
- x64 exception-directory functions: 470
- relocation blocks (approx): 92

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x1616a | 0x400 | 0x16200 | XR |
| .rdata | 0x18000 | 0xaec6 | 0x16600 | 0xb000 | R |
| .data | 0x23000 | 0xdf8 | 0x21600 | 0x600 | RW |
| .pdata | 0x24000 | 0x1608 | 0x21c00 | 0x1800 | R |
| .rsrc | 0x26000 | 0x450 | 0x23400 | 0x600 | R |
| .reloc | 0x27000 | 0x3a0 | 0x23a00 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| Microsoft.Internal.FrameworkUdk.dll | 1 | no |
| MRM.dll | 18 | no |
| KERNEL32.dll | 24 | no |
| bcp47mrm.dll | 1 | no |
| api-ms-win-crt-private-l1-1-0.dll | 22 | no |
| api-ms-win-core-synch-l1-2-0.dll | 2 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 5 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 4 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-1.dll | 1 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 1 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 1 | no |
| api-ms-win-core-synch-l1-1-0.dll | 2 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 2 | no |
| OLEAUT32.dll | 5 | no |
| ole32.dll | 4 | no |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- DllCanUnloadNow @1 rva 0x6a40
- DllGetActivationFactory @2 rva 0x6b10

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
