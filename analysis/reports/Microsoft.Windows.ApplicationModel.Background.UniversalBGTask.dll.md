# Microsoft.Windows.ApplicationModel.Background.UniversalBGTask.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.Windows.ApplicationModel.Background.UniversalBGTask.dll`
- size: 87624 bytes
- sha256: `5748a6610aa7840c80fcbf5d6929002d5e23471e5de070bb140fe3505b813706`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x65e0
- alignment: section 0x1000, file 0x200
- timestamp: 2099891624
- TLS: false
- x64 exception-directory functions: 256
- relocation blocks (approx): 30

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xc2a0 | 0x400 | 0xc400 | XR |
| .rdata | 0xe000 | 0x4ad0 | 0xc800 | 0x4c00 | R |
| .data | 0x13000 | 0xdb0 | 0x11400 | 0x600 | RW |
| .pdata | 0x14000 | 0xc00 | 0x11a00 | 0xc00 | R |
| .rsrc | 0x15000 | 0x4b0 | 0x12600 | 0x600 | R |
| .reloc | 0x16000 | 0x12c | 0x12c00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 16 | no |
| api-ms-win-crt-private-l1-1-0.dll | 21 | no |
| api-ms-win-core-com-l1-1-0.dll | 3 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 5 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 5 | no |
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

Notable imported symbols:

- `CoCreateInstance`

## Exports

- DllCanUnloadNow @1 rva 0x5d20
- DllGetActivationFactory @2 rva 0x5df0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
