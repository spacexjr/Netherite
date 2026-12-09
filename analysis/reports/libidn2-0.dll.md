# libidn2-0.dll

## Identity

- path: `./Minecraft26.63GDK/libidn2-0.dll`
- size: 247081 bytes
- sha256: `9880b52651a0247640a2531d777380f7c35fac7efa7e3979b265ddcb78db8642`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x1e2a10000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1759596954
- TLS: true
- TLS callbacks: 0xa6d0, 0xa6b0
- x64 exception-directory functions: 223
- relocation blocks (approx): 16

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x10880 | 0x400 | 0x10a00 | XR |
| .data | 0x12000 | 0x170 | 0x10e00 | 0x200 | RW |
| .rdata | 0x13000 | 0x275f0 | 0x11000 | 0x27600 | R |
| .pdata | 0x3b000 | 0xa74 | 0x38600 | 0xc00 | R |
| .xdata | 0x3c000 | 0x938 | 0x39200 | 0xa00 | R |
| .bss | 0x3d000 | 0xcb0 | 0x0 | 0x0 | RW |
| .edata | 0x3e000 | 0x2c3 | 0x39c00 | 0x400 | R |
| .idata | 0x3f000 | 0xf90 | 0x3a000 | 0x1000 | R |
| .tls | 0x40000 | 0x10 | 0x3b000 | 0x200 | RW |
| .reloc | 0x41000 | 0xa4 | 0x3b200 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libiconv-2.dll | 3 | no |
| libintl-8.dll | 4 | no |
| KERNEL32.dll | 28 | no |
| msvcrt.dll | 49 | no |
| libunistring-5.dll | 22 | no |

## Exports

- _idn2_punycode_decode @1 rva 0x4170
- _idn2_punycode_encode @2 rva 0x4190
- idn2_check_version @3 rva 0x36f0
- idn2_free @4 rva 0x41c0
- idn2_lookup_u8 @5 rva 0x1b60
- idn2_lookup_ul @6 rva 0x2840
- idn2_punycode_decode @7 rva 0x3df0
- idn2_punycode_encode @8 rva 0x39c0
- idn2_register_u8 @9 rva 0x3170
- idn2_register_ul @10 rva 0x3500
- idn2_strerror @11 rva 0x3730
- idn2_strerror_name @12 rva 0x3860
- idn2_to_ascii_4i @13 rva 0x28c0
- idn2_to_ascii_4i2 @14 rva 0x29f0
- idn2_to_ascii_4z @15 rva 0x2a10
- idn2_to_ascii_8z @16 rva 0x2ad0
- idn2_to_ascii_lz @17 rva 0x2ae0
- idn2_to_unicode_44i @18 rva 0x2e40
- idn2_to_unicode_4z4z @19 rva 0x2e20
- idn2_to_unicode_8z4z @20 rva 0x2af0
- idn2_to_unicode_8z8z @21 rva 0x2f50
- idn2_to_unicode_8zlz @22 rva 0x3020
- idn2_to_unicode_lzlz @23 rva 0x30e0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
