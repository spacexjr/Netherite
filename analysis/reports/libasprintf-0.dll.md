# libasprintf-0.dll

## Identity

- path: `./Minecraft26.63GDK/libasprintf-0.dll`
- size: 141183 bytes
- sha256: `317a714680dd0706c4f56c06fe23a6a9af2a7703120066845c7fd4a4e8841a5d`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2bb340000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1769861809
- TLS: true
- TLS callbacks: 0x61d0, 0x61b0
- x64 exception-directory functions: 175
- relocation blocks (approx): 11

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xc500 | 0x400 | 0xc600 | XR |
| .data | 0xe000 | 0xf0 | 0xca00 | 0x200 | RW |
| .rdata | 0xf000 | 0x12400 | 0xcc00 | 0x12400 | R |
| .pdata | 0x22000 | 0x834 | 0x1f000 | 0xa00 | R |
| .xdata | 0x23000 | 0x67c | 0x1fa00 | 0x800 | R |
| .bss | 0x24000 | 0xba0 | 0x0 | 0x0 | RW |
| .edata | 0x25000 | 0x7a0 | 0x20200 | 0x800 | R |
| .idata | 0x26000 | 0x88c | 0x20a00 | 0xa00 | R |
| .tls | 0x27000 | 0x10 | 0x21400 | 0x200 | RW |
| .rsrc | 0x28000 | 0x5f8 | 0x21600 | 0x600 | R |
| .reloc | 0x29000 | 0x70 | 0x21c00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 18 | no |
| msvcrt.dll | 38 | no |
| libstdc++-6.dll | 2 | no |

## Exports

- _ZN3gnu11autosprintfC1EPKcz @1 rva 0x1470
- _ZN3gnu11autosprintfC1ERKS0_ @2 rva 0x14d0
- _ZN3gnu11autosprintfC2EPKcz @3 rva 0x1470
- _ZN3gnu11autosprintfC2ERKS0_ @4 rva 0x14d0
- _ZN3gnu11autosprintfD1Ev @5 rva 0x1510
- _ZN3gnu11autosprintfD2Ev @6 rva 0x1510
- _ZN3gnu11autosprintfaSES0_ @7 rva 0x1500
- _ZNK3gnu11autosprintfcvNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEv @8 rva 0x1570
- _ZNK3gnu11autosprintfcvPcEv @9 rva 0x1520
- c32isalnum @10 rva 0x1660
- c32isalpha @11 rva 0x1690
- c32isblank @12 rva 0x16c0
- c32iscntrl @13 rva 0x1710
- c32isdigit @14 rva 0x1740
- c32isgraph @15 rva 0x1770
- c32islower @16 rva 0x17a0
- c32isprint @17 rva 0x17d0
- c32ispunct @18 rva 0x1820
- c32isspace @19 rva 0x1850
- c32isupper @20 rva 0x1880
- c32isxdigit @21 rva 0x18b0
- c32tolower @22 rva 0x18f0
- c32width @23 rva 0x1910
- fseterr @24 rva 0x19d0
- gl_consolesafe_fprintf @25 rva 0x27b0
- gl_consolesafe_fwrite @26 rva 0x2730
- gl_consolesafe_printf @27 rva 0x2840
- gl_consolesafe_vfprintf @28 rva 0x28e0
- gl_consolesafe_vprintf @29 rva 0x2960
- hard_locale @30 rva 0x19e0
- locale_charset @31 rva 0x1a70
- mb_copy @32 rva 0x1db0
- mb_width_aux @33 rva 0x1d70
- mbiterf_next @34 rva 0x1dd0
- mbrtoc32 @35 rva 0x1f80
- mbsnlen @36 rva 0x2410
- mbszero @37 rva 0x25d0
- memeq @38 rva 0x29f0
- rpl_free @39 rva 0x1950
- rpl_iswalnum @40 rva 0x31d0
- rpl_iswalpha @41 rva 0x31f0
- rpl_iswblank @42 rva 0x3210
- rpl_iswcntrl @43 rva 0x3250
- rpl_iswdigit @44 rva 0x3270
- rpl_iswgraph @45 rva 0x3280
- rpl_iswlower @46 rva 0x32a0
- rpl_iswprint @47 rva 0x32c0
- rpl_iswpunct @48 rva 0x3300
- rpl_iswspace @49 rva 0x3320
- rpl_iswupper @50 rva 0x3340
- rpl_iswxdigit @51 rva 0x3360
- rpl_localeconv @52 rva 0x1c50
- rpl_mbsinit @53 rva 0x23f0
- rpl_towlower @54 rva 0x3390
- rpl_towupper @55 rva 0x33b0
- setlocale_null @56 rva 0x25f0
- setlocale_null_r @57 rva 0x25e0
- setlocale_null_r_unlocked @58 rva 0x2610
- setlocale_null_unlocked @59 rva 0x2600
- streq @60 rva 0x2a10
- uc_is_alnum @61 rva 0x2a90
- uc_is_alpha @62 rva 0x2af0
- uc_is_blank @63 rva 0x2b50
- uc_is_cntrl @64 rva 0x2ba0
- uc_is_digit @65 rva 0x2bf0
- uc_is_graph @66 rva 0x2c40
- uc_is_lower @67 rva 0x2ca0
- uc_is_print @68 rva 0x2d00
- uc_is_punct @69 rva 0x2d60
- uc_is_space @70 rva 0x2dc0
- uc_is_upper @71 rva 0x2e10
- uc_is_xdigit @72 rva 0x2e70
- uc_tolower @73 rva 0x2a30
- uc_width @74 rva 0x2ec0
- wcwidth @75 rva 0x33d0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
