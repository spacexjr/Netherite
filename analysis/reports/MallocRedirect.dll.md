# MallocRedirect.dll

## Identity

- path: `./Minecraft26.63GDK/MallocRedirect.dll`
- size: 103936 bytes
- sha256: `aa67084c627aa0fdfb72ef2f92255ba5f11afe071daeac9b8d3ee55c4164d3b0`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x11200
- alignment: section 0x1000, file 0x200
- timestamp: 1793922492
- TLS: true
- TLS callbacks: 0x37d0
- x64 exception-directory functions: 411
- relocation blocks (approx): 71

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x105e6 | 0x400 | 0x10600 | XR |
| .rdata | 0x12000 | 0x4a40 | 0x10a00 | 0x4c00 | R |
| .data | 0x17000 | 0x353c0 | 0x15600 | 0x2400 | RW |
| .pdata | 0x4d000 | 0x1344 | 0x17a00 | 0x1400 | R |
| .tls | 0x4f000 | 0x19 | 0x18e00 | 0x200 | RW |
| .rsrc | 0x50000 | 0x1d0 | 0x19000 | 0x200 | R |
| .reloc | 0x51000 | 0x2cc | 0x19200 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 36 | no |
| MSVCP140.dll | 1 | no |
| ADVAPI32.dll | 3 | no |
| VCRUNTIME140.dll | 7 | no |
| VCRUNTIME140_1.dll | 1 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 3 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 11 | no |
| api-ms-win-crt-environment-l1-1-0.dll | 2 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 1 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |

## Exports

- _aligned_calloc @1 rva 0x2830
- _aligned_free @2 rva 0x24c0
- _aligned_malloc @3 rva 0x23a0
- _aligned_msize @4 rva 0x2710
- _aligned_offset_malloc @5 rva 0x2840
- _aligned_offset_realloc @6 rva 0x2840
- _aligned_offset_recalloc @7 rva 0x2840
- _aligned_realloc @8 rva 0x25d0
- _dupenv_s @9 rva 0x2380
- _expand @10 rva 0x2840
- _msize @11 rva 0x2240
- _strdup @12 rva 0x2360
- _wcsdup @13 rva 0x2370
- _wdupenv_s @14 rva 0x2390
- calloc @15 rva 0x2100
- free @16 rva 0x1ed0
- malloc @17 rva 0x1db0
- malloc_usable_size @18 rva 0x2240
- realloc @19 rva 0x1fe0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
