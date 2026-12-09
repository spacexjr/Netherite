# libatomic-1.dll

## Identity

- path: `./Minecraft26.63GDK/libatomic-1.dll`
- size: 38413 bytes
- sha256: `7a489d36d7801e159ca066dd71484cf8c2095edb1a041e6db14ee556ee80835f`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x3bb3e0000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1779041058
- TLS: true
- TLS callbacks: 0x3480, 0x3460
- x64 exception-directory functions: 143
- relocation blocks (approx): 8

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x35d0 | 0x400 | 0x3600 | XR |
| .data | 0x5000 | 0x10a0 | 0x3a00 | 0x1200 | RW |
| .rdata | 0x7000 | 0x1580 | 0x4c00 | 0x1600 | R |
| .pdata | 0x9000 | 0x6b4 | 0x6200 | 0x800 | R |
| .xdata | 0xa000 | 0x3d4 | 0x6a00 | 0x400 | R |
| .bss | 0xb000 | 0x130 | 0x0 | 0x0 | RW |
| .edata | 0xc000 | 0x1651 | 0x6e00 | 0x1800 | R |
| .idata | 0xe000 | 0x540 | 0x8600 | 0x600 | R |
| .tls | 0xf000 | 0x10 | 0x8c00 | 0x200 | RW |
| .reloc | 0x10000 | 0x58 | 0x8e00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 16 | no |
| libwinpthread-1.dll | 2 | no |

## Exports

- __atomic_add_fetch_1 @1 rva 0x2860
- __atomic_add_fetch_16 @2 rva 0x2fd0
- __atomic_add_fetch_2 @3 rva 0x2a00
- __atomic_add_fetch_4 @4 rva 0x2b90
- __atomic_add_fetch_8 @5 rva 0x2d30
- __atomic_and_fetch_1 @6 rva 0x28b0
- __atomic_and_fetch_16 @7 rva 0x3120
- __atomic_and_fetch_2 @8 rva 0x2a50
- __atomic_and_fetch_4 @9 rva 0x2be0
- __atomic_and_fetch_8 @10 rva 0x2d80
- __atomic_compare_exchange @11 rva 0x1960
- __atomic_compare_exchange_1 @12 rva 0x2830
- __atomic_compare_exchange_16 @13 rva 0x2ed0
- __atomic_compare_exchange_2 @14 rva 0x29c0
- __atomic_compare_exchange_4 @15 rva 0x2b60
- __atomic_compare_exchange_8 @16 rva 0x2cf0
- __atomic_exchange @17 rva 0x2000
- __atomic_exchange_1 @18 rva 0x2840
- __atomic_exchange_16 @19 rva 0x2f40
- __atomic_exchange_2 @20 rva 0x29e0
- __atomic_exchange_4 @21 rva 0x2b70
- __atomic_exchange_8 @22 rva 0x2d10
- __atomic_feraiseexcept @23 rva 0x2710
- __atomic_fetch_add_1 @24 rva 0x2850
- __atomic_fetch_add_16 @25 rva 0x2f80
- __atomic_fetch_add_2 @26 rva 0x29f0
- __atomic_fetch_add_4 @27 rva 0x2b80
- __atomic_fetch_add_8 @28 rva 0x2d20
- __atomic_fetch_and_1 @29 rva 0x2890
- __atomic_fetch_and_16 @30 rva 0x30d0
- __atomic_fetch_and_2 @31 rva 0x2a30
- __atomic_fetch_and_4 @32 rva 0x2bc0
- __atomic_fetch_and_8 @33 rva 0x2d60
- __atomic_fetch_nand_1 @34 rva 0x2950
- __atomic_fetch_nand_16 @35 rva 0x32b0
- __atomic_fetch_nand_2 @36 rva 0x2af0
- __atomic_fetch_nand_4 @37 rva 0x2c80
- __atomic_fetch_nand_8 @38 rva 0x2e20
- __atomic_fetch_or_1 @39 rva 0x28d0
- __atomic_fetch_or_16 @40 rva 0x3170
- __atomic_fetch_or_2 @41 rva 0x2a70
- __atomic_fetch_or_4 @42 rva 0x2c00
- __atomic_fetch_or_8 @43 rva 0x2da0
- __atomic_fetch_sub_1 @44 rva 0x2870
- __atomic_fetch_sub_16 @45 rva 0x3020
- __atomic_fetch_sub_2 @46 rva 0x2a10
- __atomic_fetch_sub_4 @47 rva 0x2ba0
- __atomic_fetch_sub_8 @48 rva 0x2d40
- __atomic_fetch_xor_1 @49 rva 0x2910
- __atomic_fetch_xor_16 @50 rva 0x3210
- __atomic_fetch_xor_2 @51 rva 0x2ab0
- __atomic_fetch_xor_4 @52 rva 0x2c40
- __atomic_fetch_xor_8 @53 rva 0x2de0
- __atomic_is_lock_free @54 rva 0x24f0
- __atomic_load @55 rva 0x1330
- __atomic_load_1 @56 rva 0x2810
- __atomic_load_16 @57 rva 0x2e70
- __atomic_load_2 @58 rva 0x29a0
- __atomic_load_4 @59 rva 0x2b40
- __atomic_load_8 @60 rva 0x2cd0
- __atomic_nand_fetch_1 @61 rva 0x2970
- __atomic_nand_fetch_16 @62 rva 0x3310
- __atomic_nand_fetch_2 @63 rva 0x2b10
- __atomic_nand_fetch_4 @64 rva 0x2ca0
- __atomic_nand_fetch_8 @65 rva 0x2e40
- __atomic_or_fetch_1 @66 rva 0x28f0
- __atomic_or_fetch_16 @67 rva 0x31c0
- __atomic_or_fetch_2 @68 rva 0x2a90
- __atomic_or_fetch_4 @69 rva 0x2c20
- __atomic_or_fetch_8 @70 rva 0x2dc0
- __atomic_store @71 rva 0x1620
- __atomic_store_1 @72 rva 0x2820
- __atomic_store_16 @73 rva 0x2ea0
- __atomic_store_2 @74 rva 0x29b0
- __atomic_store_4 @75 rva 0x2b50
- __atomic_store_8 @76 rva 0x2ce0
- __atomic_sub_fetch_1 @77 rva 0x2880
- __atomic_sub_fetch_16 @78 rva 0x3080
- __atomic_sub_fetch_2 @79 rva 0x2a20
- __atomic_sub_fetch_4 @80 rva 0x2bb0
- __atomic_sub_fetch_8 @81 rva 0x2d50
- __atomic_test_and_set_1 @82 rva 0x2990
- __atomic_test_and_set_16 @83 rva 0x3360
- __atomic_test_and_set_2 @84 rva 0x2b30
- __atomic_test_and_set_4 @85 rva 0x2cc0
- __atomic_test_and_set_8 @86 rva 0x2e60
- __atomic_xor_fetch_1 @87 rva 0x2930
- __atomic_xor_fetch_16 @88 rva 0x3260
- __atomic_xor_fetch_2 @89 rva 0x2ad0
- __atomic_xor_fetch_4 @90 rva 0x2c60
- __atomic_xor_fetch_8 @91 rva 0x2e00
- atomic_flag_clear @92 rva 0x27f0
- atomic_flag_clear_explicit @93 rva 0x2800
- atomic_flag_test_and_set @94 rva 0x27d0
- atomic_flag_test_and_set_explicit @95 rva 0x27e0
- atomic_signal_fence @96 rva 0x27c0
- atomic_thread_fence @97 rva 0x27b0
- libat_add_fetch_1 @98 rva 0x2860
- libat_add_fetch_16 @99 rva 0x2fd0
- libat_add_fetch_2 @100 rva 0x2a00
- libat_add_fetch_4 @101 rva 0x2b90
- libat_add_fetch_8 @102 rva 0x2d30
- libat_and_fetch_1 @103 rva 0x28b0
- libat_and_fetch_16 @104 rva 0x3120
- libat_and_fetch_2 @105 rva 0x2a50
- libat_and_fetch_4 @106 rva 0x2be0
- libat_and_fetch_8 @107 rva 0x2d80
- libat_compare_exchange @108 rva 0x1960
- libat_compare_exchange_1 @109 rva 0x2830
- libat_compare_exchange_16 @110 rva 0x2ed0
- libat_compare_exchange_2 @111 rva 0x29c0
- libat_compare_exchange_4 @112 rva 0x2b60
- libat_compare_exchange_8 @113 rva 0x2cf0
- libat_exchange @114 rva 0x2000
- libat_exchange_1 @115 rva 0x2840
- libat_exchange_16 @116 rva 0x2f40
- libat_exchange_2 @117 rva 0x29e0
- libat_exchange_4 @118 rva 0x2b70
- libat_exchange_8 @119 rva 0x2d10
- libat_fetch_add_1 @120 rva 0x2850
- libat_fetch_add_16 @121 rva 0x2f80
- libat_fetch_add_2 @122 rva 0x29f0
- libat_fetch_add_4 @123 rva 0x2b80
- libat_fetch_add_8 @124 rva 0x2d20
- libat_fetch_and_1 @125 rva 0x2890
- libat_fetch_and_16 @126 rva 0x30d0
- libat_fetch_and_2 @127 rva 0x2a30
- libat_fetch_and_4 @128 rva 0x2bc0
- libat_fetch_and_8 @129 rva 0x2d60
- libat_fetch_nand_1 @130 rva 0x2950
- libat_fetch_nand_16 @131 rva 0x32b0
- libat_fetch_nand_2 @132 rva 0x2af0
- libat_fetch_nand_4 @133 rva 0x2c80
- libat_fetch_nand_8 @134 rva 0x2e20
- libat_fetch_or_1 @135 rva 0x28d0
- libat_fetch_or_16 @136 rva 0x3170
- libat_fetch_or_2 @137 rva 0x2a70
- libat_fetch_or_4 @138 rva 0x2c00
- libat_fetch_or_8 @139 rva 0x2da0
- libat_fetch_sub_1 @140 rva 0x2870
- libat_fetch_sub_16 @141 rva 0x3020
- libat_fetch_sub_2 @142 rva 0x2a10
- libat_fetch_sub_4 @143 rva 0x2ba0
- libat_fetch_sub_8 @144 rva 0x2d40
- libat_fetch_xor_1 @145 rva 0x2910
- libat_fetch_xor_16 @146 rva 0x3210
- libat_fetch_xor_2 @147 rva 0x2ab0
- libat_fetch_xor_4 @148 rva 0x2c40
- libat_fetch_xor_8 @149 rva 0x2de0
- libat_is_lock_free @150 rva 0x24f0
- libat_load @151 rva 0x1330
- libat_load_1 @152 rva 0x2810
- libat_load_16 @153 rva 0x2e70
- libat_load_2 @154 rva 0x29a0
- libat_load_4 @155 rva 0x2b40
- libat_load_8 @156 rva 0x2cd0
- libat_lock_1 @157 rva 0x2550
- libat_lock_n @158 rva 0x2590
- libat_nand_fetch_1 @159 rva 0x2970
- libat_nand_fetch_16 @160 rva 0x3310
- libat_nand_fetch_2 @161 rva 0x2b10
- libat_nand_fetch_4 @162 rva 0x2ca0
- libat_nand_fetch_8 @163 rva 0x2e40
- libat_or_fetch_1 @164 rva 0x28f0
- libat_or_fetch_16 @165 rva 0x31c0
- libat_or_fetch_2 @166 rva 0x2a90
- libat_or_fetch_4 @167 rva 0x2c20
- libat_or_fetch_8 @168 rva 0x2dc0
- libat_store @169 rva 0x1620
- libat_store_1 @170 rva 0x2820
- libat_store_16 @171 rva 0x2ea0
- libat_store_2 @172 rva 0x29b0
- libat_store_4 @173 rva 0x2b50
- libat_store_8 @174 rva 0x2ce0
- libat_sub_fetch_1 @175 rva 0x2880
- libat_sub_fetch_16 @176 rva 0x3080
- libat_sub_fetch_2 @177 rva 0x2a20
- libat_sub_fetch_4 @178 rva 0x2bb0
- libat_sub_fetch_8 @179 rva 0x2d50
- libat_test_and_set_1 @180 rva 0x2990
- libat_test_and_set_16 @181 rva 0x3360
- libat_test_and_set_2 @182 rva 0x2b30
- libat_test_and_set_4 @183 rva 0x2cc0
- libat_test_and_set_8 @184 rva 0x2e60
- libat_unlock_1 @185 rva 0x2570
- libat_unlock_n @186 rva 0x2650
- libat_xor_fetch_1 @187 rva 0x2930
- libat_xor_fetch_16 @188 rva 0x3260
- libat_xor_fetch_2 @189 rva 0x2ad0
- libat_xor_fetch_4 @190 rva 0x2c60
- libat_xor_fetch_8 @191 rva 0x2e00

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
