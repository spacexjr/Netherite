# Xcurl.dll

## Identity

- path: `./Minecraft26.63GDK/Xcurl.dll`
- size: 44032 bytes
- sha256: `0bb3443a5bc05aca7547a1571796befe646f39d678ee03854f44c86ab1a5ef04`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1330
- alignment: section 0x1000, file 0x200
- timestamp: 0
- TLS: true
- TLS callbacks: 0x2720, 0x26f0
- x64 exception-directory functions: 108
- relocation blocks (approx): 8

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x7bc0 | 0x400 | 0x7c00 | XR |
| .data | 0x9000 | 0xb0 | 0x8000 | 0x200 | RW |
| .rdata | 0xa000 | 0xcd0 | 0x8200 | 0xe00 | R |
| .pdata | 0xb000 | 0x510 | 0x9000 | 0x600 | R |
| .xdata | 0xc000 | 0x4a0 | 0x9600 | 0x600 | R |
| .bss | 0xd000 | 0x1d3c10 | 0x0 | 0x0 | RW |
| .edata | 0x1e1000 | 0x21f | 0x9c00 | 0x400 | R |
| .idata | 0x1e2000 | 0x68c | 0xa000 | 0x800 | R |
| .tls | 0x1e3000 | 0x10 | 0xa800 | 0x200 | RW |
| .reloc | 0x1e4000 | 0x50 | 0xaa00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 17 | no |
| msvcrt.dll | 28 | no |

## Exports

- curl_easy_cleanup @1 rva 0x1970
- curl_easy_getinfo @2 rva 0x1f20
- curl_easy_init @3 rva 0x18f0
- curl_easy_setopt @4 rva 0x1a40
- curl_easy_strerror @5 rva 0x1f80
- curl_global_cleanup @6 rva 0x2030
- curl_global_init @7 rva 0x1fe0
- curl_multi_add_handle @8 rva 0x2120
- curl_multi_cleanup @9 rva 0x20d0
- curl_multi_info_read @10 rva 0x2340
- curl_multi_init @11 rva 0x2080
- curl_multi_perform @12 rva 0x21e0
- curl_multi_poll @13 rva 0x2240
- curl_multi_remove_handle @14 rva 0x2180
- curl_multi_wait @15 rva 0x22c0
- curl_slist_append @16 rva 0x2510
- curl_slist_free_all @17 rva 0x2570

## Portability

- category: **D** (Gdk)
- rationale: GDK/Xbox runtime surface; semantics must be reconstructed
- priority: 10

## Status

- analysis: parsed
- implementation: not started
- validation: none
