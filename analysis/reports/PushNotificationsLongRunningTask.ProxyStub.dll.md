# PushNotificationsLongRunningTask.ProxyStub.dll

## Identity

- path: `./Minecraft26.63GDK/PushNotificationsLongRunningTask.ProxyStub.dll`
- size: 34848 bytes
- sha256: `79b98eae3ea5df7c0726ab521c99557df54b137bb67a4b5e83987260bfec645f`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x14e0
- alignment: section 0x1000, file 0x200
- timestamp: 3395286427
- TLS: false
- x64 exception-directory functions: 69
- relocation blocks (approx): 36

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x2680 | 0x400 | 0x2800 | XR |
| .orpc | 0x4000 | 0xd0 | 0x2c00 | 0x200 | XR |
| .rdata | 0x5000 | 0x2188 | 0x2e00 | 0x2200 | R |
| .data | 0x8000 | 0x898 | 0x5000 | 0x200 | RW |
| .pdata | 0x9000 | 0x33c | 0x5200 | 0x400 | R |
| .rsrc | 0xa000 | 0x608 | 0x5600 | 0x800 | R |
| .reloc | 0xb000 | 0x170 | 0x5e00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| RPCRT4.dll | 17 | no |
| KERNEL32.dll | 24 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 2 | no |
| api-ms-win-crt-private-l1-1-0.dll | 10 | no |

## Exports

- DllCanUnloadNow @1 rva 0x1050
- DllGetClassObject @2 rva 0x1010

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
