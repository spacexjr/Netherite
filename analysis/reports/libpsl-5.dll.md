# libpsl-5.dll

## Identity

- path: `./Minecraft26.63GDK/libpsl-5.dll`
- size: 105304 bytes
- sha256: `b31fc70eda598a39b65fe2736d815518db0652d641346f75eac40c2a0499b058`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x1de690000
- entry point RVA: 0x1320
- alignment: section 0x1000, file 0x200
- timestamp: 1732820506
- TLS: true
- TLS callbacks: 0x3060, 0x3040
- x64 exception-directory functions: 120
- relocation blocks (approx): 11

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x8da0 | 0x400 | 0x8e00 | XR |
| .data | 0xa000 | 0xb0 | 0x9200 | 0x200 | RW |
| .rdata | 0xb000 | 0xdbe0 | 0x9400 | 0xdc00 | R |
| .pdata | 0x19000 | 0x5a0 | 0x17000 | 0x600 | R |
| .xdata | 0x1a000 | 0x52c | 0x17600 | 0x600 | R |
| .bss | 0x1b000 | 0xb20 | 0x0 | 0x0 | RW |
| .edata | 0x1c000 | 0x2f6 | 0x17c00 | 0x400 | R |
| .idata | 0x1d000 | 0x9f0 | 0x18000 | 0xa00 | RW |
| .CRT | 0x1e000 | 0x58 | 0x18a00 | 0x200 | RW |
| .tls | 0x1f000 | 0x10 | 0x18c00 | 0x200 | RW |
| .reloc | 0x20000 | 0x70 | 0x18e00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libiconv-2.dll | 3 | no |
| KERNEL32.dll | 19 | no |
| msvcrt.dll | 38 | no |
| libunistring-5.dll | 3 | no |
| WS2_32.dll | 1 | no |
| libidn2-0.dll | 1 | no |

## Exports

- GetUtfMode @1 rva 0x17c0
- LookupStringInFixedSet @2 rva 0x1370
- psl_builtin @3 rva 0x2710
- psl_builtin_file_time @4 rva 0x27b0
- psl_builtin_filename @5 rva 0x27d0
- psl_builtin_outdated @6 rva 0x27e0
- psl_builtin_sha1sum @7 rva 0x27c0
- psl_check_version_number @8 rva 0x2860
- psl_dist_filename @9 rva 0x2840
- psl_free @10 rva 0x2030
- psl_free_string @11 rva 0x2a70
- psl_get_version @12 rva 0x2850
- psl_is_cookie_domain_acceptable @13 rva 0x28b0
- psl_is_public_suffix @14 rva 0x1ea0
- psl_is_public_suffix2 @15 rva 0x1ec0
- psl_latest @16 rva 0x2da0
- psl_load_file @17 rva 0x26c0
- psl_load_fp @18 rva 0x20c0
- psl_registrable_domain @19 rva 0x1f80
- psl_str_to_utf8lower @20 rva 0x2a90
- psl_suffix_count @21 rva 0x2720
- psl_suffix_exception_count @22 rva 0x2750
- psl_suffix_wildcard_count @23 rva 0x2780
- psl_unregistrable_domain @24 rva 0x1ee0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
