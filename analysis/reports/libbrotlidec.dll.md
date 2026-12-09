# libbrotlidec.dll

## Identity

- path: `./Minecraft26.63GDK/libbrotlidec.dll`
- size: 62461 bytes
- sha256: `a142dc6cfa77cb907028aa9426f486f3d8de37855e8db2ae2894147908121881`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2dd170000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1762401428
- TLS: true
- TLS callbacks: 0x9f20, 0x9f00
- x64 exception-directory functions: 94
- relocation blocks (approx): 9

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xa110 | 0x400 | 0xa200 | XR |
| .data | 0xc000 | 0x90 | 0xa600 | 0x200 | RW |
| .rdata | 0xd000 | 0x2750 | 0xa800 | 0x2800 | R |
| .pdata | 0x10000 | 0x468 | 0xd000 | 0x600 | R |
| .xdata | 0x11000 | 0x404 | 0xd600 | 0x600 | R |
| .bss | 0x12000 | 0x130 | 0x0 | 0x0 | RW |
| .edata | 0x13000 | 0x235 | 0xdc00 | 0x400 | R |
| .idata | 0x14000 | 0x6c4 | 0xe000 | 0x800 | R |
| .tls | 0x15000 | 0x10 | 0xe800 | 0x200 | RW |
| .reloc | 0x16000 | 0x60 | 0xea00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 18 | no |
| libbrotlicommon.dll | 8 | no |

## Exports

- BrotliDecoderAttachDictionary @1 rva 0x7160
- BrotliDecoderCreateInstance @2 rva 0x7050
- BrotliDecoderDecompress @3 rva 0x8990
- BrotliDecoderDecompressStream @4 rva 0x7340
- BrotliDecoderDestroyInstance @5 rva 0x7110
- BrotliDecoderErrorString @6 rva 0x8c00
- BrotliDecoderGetErrorCode @7 rva 0x8bf0
- BrotliDecoderHasMoreOutput @8 rva 0x8a70
- BrotliDecoderIsFinished @9 rva 0x8ba0
- BrotliDecoderIsUsed @10 rva 0x8b80
- BrotliDecoderSetMetadataCallbacks @11 rva 0x8e20
- BrotliDecoderSetParameter @12 rva 0x6ff0
- BrotliDecoderTakeOutput @13 rva 0x8ab0
- BrotliDecoderVersion @14 rva 0x8e10

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
