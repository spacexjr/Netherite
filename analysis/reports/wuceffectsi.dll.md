# wuceffectsi.dll

## Identity

- path: `./Minecraft26.63GDK/wuceffectsi.dll`
- size: 497696 bytes
- sha256: `6fa17e284d41a6549ded46ca3097578faa53852ce8f1096b549c29de6cdb4933`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x40180
- alignment: section 0x1000, file 0x1000
- timestamp: 2815157583
- TLS: true
- x64 exception-directory functions: 1400
- relocation blocks (approx): 418

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x447dc | 0x1000 | 0x45000 | XR |
| fothk | 0x46000 | 0x1000 | 0x46000 | 0x1000 | XR |
| .rdata | 0x47000 | 0x1cb0a | 0x47000 | 0x1d000 | R |
| .data | 0x64000 | 0x59e0 | 0x64000 | 0x2000 | RW |
| .pdata | 0x6a000 | 0x41a0 | 0x66000 | 0x5000 | R |
| .rsrc | 0x6f000 | 0x92b8 | 0x6b000 | 0xa000 | R |
| .reloc | 0x79000 | 0x10b0 | 0x75000 | 0x2000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-string-l1-1-0.dll | 5 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 2 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 1 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 4 | no |
| Microsoft.UI.Composition.OSSupport.dll | 5 | no |
| KERNEL32.dll | 71 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 8 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 3 | no |
| api-ms-win-core-com-l1-1-0.dll | 3 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 1 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-registry-l1-1-0.dll | 3 | no |
| ntdll.dll | 1 | no |
| OLEAUT32.dll | 4 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 1 | no |
| api-ms-win-core-com-l1-1-1.dll | 1 | no |
| api-ms-win-crt-math-l1-1-0.dll | 6 | no |

## Exports

- CompileEffectDescription @1 rva 0xafc0
- CreateEffectDescription @2 rva 0xb010
- DeserializeEffectDescription @3 rva 0xb0a0
- DllCanUnloadNow @4 rva 0xa960
- DllGetActivationFactory @5 rva 0xaa50
- DllGetClassObject @6 rva 0xab00
- SerializeEffectDescription @7 rva 0xb160

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
