# libcharset-1.dll

## Identity

- path: `./Minecraft26.63GDK/libcharset-1.dll`
- size: 45390 bytes
- sha256: `f4baaf8ed32747bf10e97c8ba1788221f8533d3e9b98db60832e33cc5b5af609`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2bd5c0000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1773477932
- TLS: true
- TLS callbacks: 0x1640, 0x1620
- x64 exception-directory functions: 91
- relocation blocks (approx): 9

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x7960 | 0x400 | 0x7a00 | XR |
| .data | 0x9000 | 0xe0 | 0x7e00 | 0x200 | RW |
| .rdata | 0xa000 | 0x11a0 | 0x8000 | 0x1200 | R |
| .pdata | 0xc000 | 0x444 | 0x9200 | 0x600 | R |
| .xdata | 0xd000 | 0x3c0 | 0x9800 | 0x400 | R |
| .bss | 0xe000 | 0xb30 | 0x0 | 0x0 | RW |
| .edata | 0xf000 | 0x7d | 0x9c00 | 0x200 | R |
| .idata | 0x10000 | 0x690 | 0x9e00 | 0x800 | R |
| .tls | 0x11000 | 0x10 | 0xa600 | 0x200 | RW |
| .reloc | 0x12000 | 0x60 | 0xa800 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 19 | no |
| msvcrt.dll | 26 | no |

## Exports

- libcharset_set_relocation_prefix @1 rva 0x1520
- locale_charset @2 rva 0x1360

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
