# libbrotlicommon.dll

## Identity

- path: `./Minecraft26.63GDK/libbrotlicommon.dll`
- size: 143429 bytes
- sha256: `ca7bc06ead80259971badf2cd0bfc688db9154dad65f139f49a38b4be9976f97`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x32c1f0000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1762401428
- TLS: true
- TLS callbacks: 0x1f80, 0x1f60
- x64 exception-directory functions: 45
- relocation blocks (approx): 10

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x1f00 | 0x400 | 0x2000 | XR |
| .data | 0x3000 | 0x80 | 0x2400 | 0x200 | RW |
| .rdata | 0x4000 | 0x1f408 | 0x2600 | 0x1f600 | R |
| .pdata | 0x24000 | 0x21c | 0x21c00 | 0x400 | R |
| .xdata | 0x25000 | 0x16c | 0x22000 | 0x200 | R |
| .bss | 0x26000 | 0x110 | 0x0 | 0x0 | RW |
| .edata | 0x27000 | 0x1d1 | 0x22200 | 0x200 | R |
| .idata | 0x28000 | 0x3a4 | 0x22400 | 0x400 | R |
| .tls | 0x29000 | 0x10 | 0x22800 | 0x200 | RW |
| .reloc | 0x2a000 | 0x68 | 0x22a00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 9 | no |
| msvcrt.dll | 15 | no |

## Exports

- BrotliDefaultAllocFunc @1 rva 0x1380
- BrotliDefaultFreeFunc @2 rva 0x1390
- BrotliGetDictionary @3 rva 0x1360
- BrotliGetTransforms @4 rva 0x16f0
- BrotliSetDictionaryData @5 rva 0x1370
- BrotliSharedDictionaryAttach @6 rva 0x1400
- BrotliSharedDictionaryCreateInstance @7 rva 0x1440
- BrotliSharedDictionaryDestroyInstance @8 rva 0x13a0
- BrotliTransformDictionaryWord @9 rva 0x1700
- _kBrotliContextLookupTable @10 rva 0x4080
- _kBrotliPrefixCodeRanges @11 rva 0x4000

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
