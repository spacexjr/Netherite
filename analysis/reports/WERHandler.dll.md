# WERHandler.dll

## Identity

- path: `./Minecraft26.63GDK/WERHandler.dll`
- size: 44544 bytes
- sha256: `d1d12e4e21e40999d72f4b0cdacd5034849cb31bbbab91c55402f786f370a5e9`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x59e0
- alignment: section 0x1000, file 0x200
- timestamp: 1793922494
- TLS: false
- x64 exception-directory functions: 116
- relocation blocks (approx): 15

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x4f06 | 0x400 | 0x5000 | XR |
| .rdata | 0x6000 | 0x4bcc | 0x5400 | 0x4c00 | R |
| .data | 0xb000 | 0x828 | 0xa000 | 0x400 | RW |
| .pdata | 0xc000 | 0x570 | 0xa400 | 0x600 | R |
| .rsrc | 0xd000 | 0x1d0 | 0xaa00 | 0x200 | R |
| .reloc | 0xe000 | 0x9c | 0xac00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 30 | no |
| ADVAPI32.dll | 3 | no |
| MSVCP140.dll | 23 | no |
| VCRUNTIME140.dll | 10 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 1 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 12 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 11 | no |
| api-ms-win-crt-filesystem-l1-1-0.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 4 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |

## Exports

- OutOfProcessExceptionEventCallback @1 rva 0x1000
- OutOfProcessExceptionEventDebuggerLaunchCallback @2 rva 0x2660
- OutOfProcessExceptionEventSignatureCallback @3 rva 0x2660
- initWERHandler @4 rva 0x2670

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
