# libgcc_s_seh-1.dll

## Identity

- path: `./Minecraft26.63GDK/libgcc_s_seh-1.dll`
- size: 151732 bytes
- sha256: `278f1101f2371c58b6b412a3206718e22343940a5164aceb4fb75f2bf3b38ed4`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x1e0140000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1779041058
- TLS: true
- TLS callbacks: 0x1d720, 0x1d700
- x64 exception-directory functions: 224
- relocation blocks (approx): 8

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x1ebe0 | 0x400 | 0x1ec00 | XR |
| .data | 0x20000 | 0x80 | 0x1f000 | 0x200 | RW |
| .rdata | 0x21000 | 0x2bd0 | 0x1f200 | 0x2c00 | R |
| .pdata | 0x24000 | 0xa80 | 0x21e00 | 0xc00 | R |
| .xdata | 0x25000 | 0x928 | 0x22a00 | 0xa00 | R |
| .bss | 0x26000 | 0x150 | 0x0 | 0x0 | RW |
| .edata | 0x27000 | 0xb90 | 0x23400 | 0xc00 | R |
| .idata | 0x28000 | 0x5e8 | 0x24000 | 0x600 | R |
| .tls | 0x29000 | 0x10 | 0x24600 | 0x200 | RW |
| .reloc | 0x2a000 | 0x54 | 0x24800 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 14 | no |
| msvcrt.dll | 16 | no |
| libwinpthread-1.dll | 7 | no |

## Exports

- _GCC_specific_handler @1 rva 0x1c860
- _Unwind_Backtrace @2 rva 0x1cd10
- _Unwind_DeleteException @3 rva 0x1ccf0
- _Unwind_FindEnclosingFunction @4 rva 0x1c810
- _Unwind_ForcedUnwind @5 rva 0x1ccc0
- _Unwind_GetCFA @6 rva 0x1c7b0
- _Unwind_GetDataRelBase @7 rva 0x1c840
- _Unwind_GetGR @8 rva 0x1c770
- _Unwind_GetIP @9 rva 0x1c7c0
- _Unwind_GetIPInfo @10 rva 0x1c7d0
- _Unwind_GetLanguageSpecificData @11 rva 0x1c7f0
- _Unwind_GetRegionStart @12 rva 0x1c800
- _Unwind_GetTextRelBase @13 rva 0x1c850
- _Unwind_RaiseException @14 rva 0x1caf0
- _Unwind_Resume @15 rva 0x1cb30
- _Unwind_Resume_or_Rethrow @16 rva 0x1cc70
- _Unwind_SetGR @17 rva 0x1c790
- _Unwind_SetIP @18 rva 0x1c7e0
- __absvdi2 @19 rva 0x17c0
- __absvsi2 @20 rva 0x17e0
- __absvti2 @21 rva 0x1800
- __addtf3 @22 rva 0x9e20
- __addvdi3 @23 rva 0x1840
- __addvsi3 @24 rva 0x1860
- __addvti3 @25 rva 0x1880
- __ashlti3 @26 rva 0x14c0
- __ashrti3 @27 rva 0x1530
- __bswapdi2 @28 rva 0x6100
- __bswapsi2 @29 rva 0x60f0
- __clear_cache @30 rva 0x1620
- __clrsbdi2 @31 rva 0x6110
- __clrsbti2 @32 rva 0x6130
- __clzdi2 @33 rva 0x1c10
- __clzti2 @34 rva 0x1c20
- __cmpti2 @35 rva 0x15b0
- __ctzdi2 @36 rva 0x1c40
- __ctzti2 @37 rva 0x1c50
- __divdc3 @38 rva 0x3e30
- __divmodti4 @39 rva 0x7820
- __divsc3 @40 rva 0x3ad0
- __divtc3 @41 rva 0x48f0
- __divtf3 @42 rva 0xb2b0
- __divti3 @43 rva 0x7480
- __divxc3 @44 rva 0x4390
- __emutls_get_address @45 rva 0x1d430
- __emutls_register_common @46 rva 0x1d690
- __enable_execute_stack @47 rva 0x1c4e0
- __eqtf2 @48 rva 0xc0a0
- __extenddftf2 @49 rva 0x10950
- __extendsfdf2 @50 rva 0x10630
- __extendsftf2 @51 rva 0x10780
- __extendxftf2 @52 rva 0x10b30
- __ffsdi2 @53 rva 0x1bb0
- __ffsti2 @54 rva 0x1bd0
- __fixdfti @55 rva 0x6be0
- __fixsfti @56 rva 0x6b80
- __fixtfdi @57 rva 0xf0a0
- __fixtfsi @58 rva 0xed40
- __fixtfti @59 rva 0xf520
- __fixunsdfdi @60 rva 0x6b10
- __fixunsdfti @61 rva 0x6d60
- __fixunssfdi @62 rva 0x6ae0
- __fixunssfti @63 rva 0x6ca0
- __fixunstfdi @64 rva 0xf240
- __fixunstfsi @65 rva 0xee70
- __fixunstfti @66 rva 0xf760
- __fixunsxfdi @67 rva 0x6b40
- __fixunsxfti @68 rva 0x6e20
- __fixxfti @69 rva 0x6c40
- __floatditf @70 rva 0xf380
- __floatsitf @71 rva 0xef70
- __floattidf @72 rva 0x70c0
- __floattisf @73 rva 0x6f70
- __floattitf @74 rva 0xf920
- __floattixf @75 rva 0x7210
- __floatunditf @76 rva 0xf470
- __floatunsitf @77 rva 0xf010
- __floatuntidf @78 rva 0x7340
- __floatuntisf @79 rva 0x7250
- __floatuntitf @80 rva 0xfcc0
- __floatuntixf @81 rva 0x7430
- __gcc_personality_seh0 @82 rva 0x1d370
- __getf2 @83 rva 0xc2d0
- __gttf2 @84 rva 0xc2d0
- __hardcfr_check @85 rva 0x1c520
- __letf2 @86 rva 0xc5e0
- __lshrti3 @87 rva 0x1440
- __lttf2 @88 rva 0xc5e0
- __modti3 @89 rva 0x7640
- __muldc3 @90 rva 0x24f0
- __mulsc3 @91 rva 0x2170
- __multc3 @92 rva 0x2dd0
- __multf3 @93 rva 0xc8e0
- __multi3 @94 rva 0x13b0
- __mulvdi3 @95 rva 0x1920
- __mulvsi3 @96 rva 0x1940
- __mulvti3 @97 rva 0x1960
- __mulxc3 @98 rva 0x28f0
- __negtf2 @99 rva 0xd500
- __negti2 @100 rva 0x13f0
- __negvdi2 @101 rva 0x1b30
- __negvsi2 @102 rva 0x1b50
- __negvti2 @103 rva 0x1b70
- __netf2 @104 rva 0xc0a0
- __paritydi2 @105 rva 0x1d60
- __parityti2 @106 rva 0x1da0
- __popcountdi2 @107 rva 0x1c70
- __popcountti2 @108 rva 0x1cd0
- __powidf2 @109 rva 0x1ea0
- __powisf2 @110 rva 0x1e00
- __powitf2 @111 rva 0x1ff0
- __powixf2 @112 rva 0x1f40
- __strub_enter @113 rva 0x1c6a0
- __strub_leave @114 rva 0x1c6c0
- __strub_update @115 rva 0x1c6b0
- __subtf3 @116 rva 0xd580
- __subvdi3 @117 rva 0x18b0
- __subvsi3 @118 rva 0x18d0
- __subvti3 @119 rva 0x18f0
- __truncdfsf2 @120 rva 0x12e00
- __trunctfdf2 @121 rva 0x13440
- __trunctfsf2 @122 rva 0x12790
- __trunctfxf2 @123 rva 0x13b50
- __ucmpti2 @124 rva 0x15f0
- __udivmodti4 @125 rva 0x7d60
- __udivti3 @126 rva 0x7a40
- __umodti3 @127 rva 0x7b80
- __unordtf2 @128 rva 0xeb60

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
