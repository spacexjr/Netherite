# libbrotlienc.dll

## Identity

- path: `./Minecraft26.63GDK/libbrotlienc.dll`
- size: 788364 bytes
- sha256: `50c3aca8abcf0d5576f0b62dbd608be285246f8fd1b48ef87d58fa6b8b744e5f`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x367c90000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1762401428
- TLS: true
- TLS callbacks: 0x6d8d0, 0x6d8b0
- x64 exception-directory functions: 199
- relocation blocks (approx): 10

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x6e2f0 | 0x400 | 0x6e400 | XR |
| .data | 0x70000 | 0x2a0 | 0x6e800 | 0x400 | RW |
| .rdata | 0x71000 | 0x4e840 | 0x6ec00 | 0x4ea00 | R |
| .pdata | 0xc0000 | 0x954 | 0xbd600 | 0xa00 | R |
| .xdata | 0xc1000 | 0xe74 | 0xbe000 | 0x1000 | R |
| .bss | 0xc2000 | 0x130 | 0x0 | 0x0 | RW |
| .edata | 0xc3000 | 0x22b | 0xbf000 | 0x400 | R |
| .idata | 0xc4000 | 0x658 | 0xbf400 | 0x800 | R |
| .tls | 0xc5000 | 0x10 | 0xbfc00 | 0x200 | RW |
| .reloc | 0xc6000 | 0x6c | 0xbfe00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 19 | no |
| libbrotlicommon.dll | 6 | no |

## Exports

- BrotliEncoderAttachPreparedDictionary @1 rva 0x6eaeb
- BrotliEncoderCompress @2 rva 0x63cd0
- BrotliEncoderCompressStream @3 rva 0x62490
- BrotliEncoderCreateInstance @4 rva 0x62280
- BrotliEncoderDestroyInstance @5 rva 0x62430
- BrotliEncoderDestroyPreparedDictionary @6 rva 0x6ea80
- BrotliEncoderHasMoreOutput @7 rva 0x64010
- BrotliEncoderIsFinished @8 rva 0x63ff0
- BrotliEncoderMaxCompressedSize @9 rva 0x62470
- BrotliEncoderPrepareDictionary @10 rva 0x640b0
- BrotliEncoderSetParameter @11 rva 0x621b0
- BrotliEncoderTakeOutput @12 rva 0x64020
- BrotliEncoderVersion @13 rva 0x640a0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
