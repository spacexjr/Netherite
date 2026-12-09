# libiconv-2.dll

## Identity

- path: `./Minecraft26.63GDK/libiconv-2.dll`
- size: 1143148 bytes
- sha256: `7a282a854e01be726c6cccfe46f548c716aa45b3014818468253aaa4efbcd067`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x214d20000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1773477932
- TLS: true
- TLS callbacks: 0x1dca0, 0x1dc80
- x64 exception-directory functions: 585
- relocation blocks (approx): 96

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x24100 | 0x400 | 0x24200 | XR |
| .data | 0x26000 | 0x100 | 0x24600 | 0x200 | RW |
| .rdata | 0x27000 | 0xedc80 | 0x24800 | 0xede00 | R |
| .pdata | 0x115000 | 0x1b6c | 0x112600 | 0x1c00 | R |
| .xdata | 0x117000 | 0x1168 | 0x114200 | 0x1200 | R |
| .bss | 0x119000 | 0xb30 | 0x0 | 0x0 | RW |
| .edata | 0x11a000 | 0x140 | 0x115400 | 0x200 | R |
| .idata | 0x11b000 | 0x6ac | 0x115600 | 0x800 | R |
| .tls | 0x11c000 | 0x10 | 0x115e00 | 0x200 | RW |
| .rsrc | 0x11d000 | 0x5e8 | 0x116000 | 0x600 | R |
| .reloc | 0x11e000 | 0x3c8 | 0x116600 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 19 | no |
| msvcrt.dll | 27 | no |

## Exports

- _libiconv_version @1 rva 0x26010
- iconv_canonicalize @2 rva 0x1d820
- libiconv @3 rva 0x1cd90
- libiconv_close @4 rva 0x1cdd0
- libiconv_open @5 rva 0x1c750
- libiconv_open_into @6 rva 0x1cde0
- libiconv_set_relocation_prefix @7 rva 0x1db80
- libiconvctl @8 rva 0x1d400
- libiconvlist @9 rva 0x1d650
- locale_charset @10 rva 0x1d9c0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
