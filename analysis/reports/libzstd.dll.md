# libzstd.dll

## Identity

- path: `./Minecraft26.63GDK/libzstd.dll`
- size: 1218273 bytes
- sha256: `b95c223a9548a9ecf51377c962e0bc8f0c51eb0c6f67a296dbc885996f0dd40d`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x375110000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1777662937
- TLS: true
- TLS callbacks: 0x10c330, 0x10c310
- x64 exception-directory functions: 954
- relocation blocks (approx): 30

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x112740 | 0x400 | 0x112800 | XR |
| .data | 0x114000 | 0xf0 | 0x112c00 | 0x200 | RW |
| .rdata | 0x115000 | 0x9a10 | 0x112e00 | 0x9c00 | R |
| .pdata | 0x11f000 | 0x2cb8 | 0x11ca00 | 0x2e00 | R |
| .xdata | 0x122000 | 0x3750 | 0x11f800 | 0x3800 | R |
| .bss | 0x126000 | 0xb70 | 0x0 | 0x0 | RW |
| .edata | 0x127000 | 0x4f11 | 0x123000 | 0x5000 | R |
| .idata | 0x12c000 | 0x814 | 0x128000 | 0xa00 | R |
| .tls | 0x12d000 | 0x10 | 0x128a00 | 0x200 | RW |
| .reloc | 0x12e000 | 0x130 | 0x128c00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 24 | no |
| msvcrt.dll | 31 | no |

## Exports

- COVER_best_destroy @1 rva 0xbb400
- COVER_best_finish @2 rva 0xbb4c0
- COVER_best_init @3 rva 0xbb330
- COVER_best_start @4 rva 0xbb480
- COVER_best_wait @5 rva 0xbb390
- COVER_checkTotalCompressedSize @6 rva 0xbb130
- COVER_computeEpochs @7 rva 0xbab00
- COVER_dictSelectionError @8 rva 0xbb5d0
- COVER_dictSelectionFree @9 rva 0xbb610
- COVER_dictSelectionIsError @10 rva 0xbb5f0
- COVER_selectDict @11 rva 0xbb620
- COVER_sum @12 rva 0xba9a0
- COVER_warnOnSmallCorpus @13 rva 0xbaa00
- ERR_getErrorString @14 rva 0x2380
- FSE_NCountWriteBound @15 rva 0x7020
- FSE_buildCTable_rle @16 rva 0x7550
- FSE_buildCTable_wksp @17 rva 0x6be0
- FSE_buildDTable_wksp @18 rva 0x3530
- FSE_compressBound @19 rva 0x75d0
- FSE_compress_usingCTable @20 rva 0x7580
- FSE_decompress_wksp_bmi2 @21 rva 0x3540
- FSE_getErrorName @22 rva 0x1d40
- FSE_isError @23 rva 0x1d30
- FSE_normalizeCount @24 rva 0x7180
- FSE_optimalTableLog @25 rva 0x7130
- FSE_optimalTableLog_internal @26 rva 0x70d0
- FSE_readNCount @27 rva 0x1db0
- FSE_readNCount_bmi2 @28 rva 0x1d90
- FSE_versionNumber @29 rva 0x1d20
- FSE_writeNCount @30 rva 0x7040
- FSEv05_buildDTable @31 rva 0xe7b30
- FSEv05_buildDTable_raw @32 rva 0xe99a0
- FSEv05_buildDTable_rle @33 rva 0xe9980
- FSEv05_createDTable @34 rva 0xe7b00
- FSEv05_decompress @35 rva 0xeab40
- FSEv05_decompress_usingDTable @36 rva 0xe9e20
- FSEv05_freeDTable @37 rva 0xe7b20
- FSEv05_getErrorName @38 rva 0xe7df0
- FSEv05_isError @39 rva 0xe7de0
- FSEv05_readNCount @40 rva 0xe7e10
- FSEv06_buildDTable @41 rva 0xf3150
- FSEv06_buildDTable_raw @42 rva 0xf49a0
- FSEv06_buildDTable_rle @43 rva 0xf4980
- FSEv06_createDTable @44 rva 0xf3120
- FSEv06_decompress @45 rva 0xf5990
- FSEv06_decompress_usingDTable @46 rva 0xf4e10
- FSEv06_freeDTable @47 rva 0xf3140
- FSEv06_getErrorName @48 rva 0xf2dd0
- FSEv06_isError @49 rva 0xf2dc0
- FSEv06_readNCount @50 rva 0xf2df0
- FSEv07_buildDTable @51 rva 0x101cc0
- FSEv07_buildDTable_raw @52 rva 0x1035e0
- FSEv07_buildDTable_rle @53 rva 0x1035c0
- FSEv07_createDTable @54 rva 0x101c90
- FSEv07_decompress @55 rva 0x1045d0
- FSEv07_decompress_usingDTable @56 rva 0x103a50
- FSEv07_freeDTable @57 rva 0x101cb0
- FSEv07_getErrorName @58 rva 0x101920
- FSEv07_isError @59 rva 0x101910
- FSEv07_readNCount @60 rva 0x101970
- HIST_add @61 rva 0x78e0
- HIST_count @62 rva 0x8260
- HIST_countFast @63 rva 0x8000
- HIST_countFast_wksp @64 rva 0x7ae0
- HIST_count_simple @65 rva 0x7910
- HIST_count_wksp @66 rva 0x7d40
- HIST_isError @67 rva 0x78d0
- HUF_buildCTable_wksp @68 rva 0xcbd0
- HUF_cardinality @69 rva 0xdca0
- HUF_compress1X_repeat @70 rva 0xe6b0
- HUF_compress1X_usingCTable @71 rva 0xda30
- HUF_compress4X_repeat @72 rva 0xe720
- HUF_compress4X_usingCTable @73 rva 0xda50
- HUF_compressBound @74 rva 0xda20
- HUF_decompress1X1_DCtx_wksp @75 rva 0xa5290
- HUF_decompress1X2_DCtx_wksp @76 rva 0xa4f20
- HUF_decompress1X_DCtx_wksp @77 rva 0xa5050
- HUF_decompress1X_usingDTable @78 rva 0xa5250
- HUF_decompress4X_hufOnly_wksp @79 rva 0xa5490
- HUF_decompress4X_usingDTable @80 rva 0xa5350
- HUF_estimateCompressedSize @81 rva 0xd830
- HUF_getErrorName @82 rva 0x1d70
- HUF_getNbBitsFromCTable @83 rva 0xcbb0
- HUF_isError @84 rva 0x1d60
- HUF_minTableLog @85 rva 0xdd60
- HUF_optimalTableLog @86 rva 0xdd70
- HUF_readCTable @87 rva 0xc310
- HUF_readCTableHeader @88 rva 0xbe50
- HUF_readDTableX1_wksp @89 rva 0xa0100
- HUF_readDTableX2_wksp @90 rva 0xa1f70
- HUF_readStats @91 rva 0x1dc0
- HUF_readStats_wksp @92 rva 0x2080
- HUF_selectDecoder @93 rva 0xa4fe0
- HUF_validateCTable @94 rva 0xd890
- HUF_writeCTable_wksp @95 rva 0xbe80
- HUFv05_decompress @96 rva 0xf0bc0
- HUFv05_decompress1X2 @97 rva 0xeb6a0
- HUFv05_decompress1X2_usingDTable @98 rva 0xeb300
- HUFv05_decompress1X4 @99 rva 0xee8e0
- HUFv05_decompress1X4_usingDTable @100 rva 0xee4a0
- HUFv05_decompress4X2 @101 rva 0xed560
- HUFv05_decompress4X2_usingDTable @102 rva 0xebae0
- HUFv05_decompress4X4 @103 rva 0xf0b00
- HUFv05_decompress4X4_usingDTable @104 rva 0xeedb0
- HUFv05_getErrorName @105 rva 0xeaf10
- HUFv05_isError @106 rva 0xeaf00
- HUFv05_readDTableX2 @107 rva 0xeaf30
- HUFv05_readDTableX4 @108 rva 0xed620
- HUFv06_decompress @109 rva 0xfbd90
- HUFv06_decompress1X2 @110 rva 0xf64d0
- HUFv06_decompress1X2_usingDTable @111 rva 0xf60e0
- HUFv06_decompress1X4 @112 rva 0xf9ba0
- HUFv06_decompress1X4_usingDTable @113 rva 0xf9750
- HUFv06_decompress4X2 @114 rva 0xf8350
- HUFv06_decompress4X2_usingDTable @115 rva 0xf6900
- HUFv06_decompress4X4 @116 rva 0xfbcd0
- HUFv06_decompress4X4_usingDTable @117 rva 0xfa070
- HUFv06_readDTableX2 @118 rva 0xf5aa0
- HUFv06_readDTableX4 @119 rva 0xf8410
- HUFv07_decompress @120 rva 0x108bf0
- HUFv07_decompress1X2 @121 rva 0x1055c0
- HUFv07_decompress1X2_DCtx @122 rva 0x105200
- HUFv07_decompress1X2_usingDTable @123 rva 0x104e40
- HUFv07_decompress1X4 @124 rva 0x107ec0
- HUFv07_decompress1X4_DCtx @125 rva 0x107a50
- HUFv07_decompress1X4_usingDTable @126 rva 0x107630
- HUFv07_decompress1X_DCtx @127 rva 0x108fc0
- HUFv07_decompress1X_usingDTable @128 rva 0x108420
- HUFv07_decompress4X2 @129 rva 0x104d80
- HUFv07_decompress4X2_DCtx @130 rva 0x1059e0
- HUFv07_decompress4X2_usingDTable @131 rva 0x1059c0
- HUFv07_decompress4X4 @132 rva 0x106a70
- HUFv07_decompress4X4_DCtx @133 rva 0x1083a0
- HUFv07_decompress4X4_usingDTable @134 rva 0x108370
- HUFv07_decompress4X_DCtx @135 rva 0x108ce0
- HUFv07_decompress4X_hufOnly @136 rva 0x108e80
- HUFv07_decompress4X_usingDTable @137 rva 0x108b80
- HUFv07_getErrorName @138 rva 0x101950
- HUFv07_isError @139 rva 0x101940
- HUFv07_readDTableX2 @140 rva 0x104950
- HUFv07_readDTableX4 @141 rva 0x105a60
- HUFv07_readStats @142 rva 0x1046e0
- HUFv07_selectDecoder @143 rva 0x108ba0
- POOL_add @144 rva 0x4c90
- POOL_create @145 rva 0x46e0
- POOL_create_advanced @146 rva 0x4820
- POOL_free @147 rva 0x4a60
- POOL_joinJobs @148 rva 0x4a80
- POOL_resize @149 rva 0x4b30
- POOL_sizeof @150 rva 0x4b00
- POOL_tryAdd @151 rva 0x4d70
- ZBUFFv04_createDCtx @152 rva 0xe73f0
- ZBUFFv04_decompressContinue @153 rva 0xe74f0
- ZBUFFv04_decompressInit @154 rva 0xe7490
- ZBUFFv04_decompressWithDictionary @155 rva 0xe74e0
- ZBUFFv04_freeDCtx @156 rva 0xe7450
- ZBUFFv04_getErrorName @157 rva 0xe6ba0
- ZBUFFv04_isError @158 rva 0xe6b90
- ZBUFFv04_recommendedDInSize @159 rva 0xe6bc0
- ZBUFFv04_recommendedDOutSize @160 rva 0xe6bd0
- ZBUFFv05_createDCtx @161 rva 0xf25b0
- ZBUFFv05_decompressContinue @162 rva 0xf27e0
- ZBUFFv05_decompressInit @163 rva 0xf2780
- ZBUFFv05_decompressInitDictionary @164 rva 0xf2660
- ZBUFFv05_freeDCtx @165 rva 0xf2620
- ZBUFFv05_getErrorName @166 rva 0xf2d80
- ZBUFFv05_isError @167 rva 0xf2d70
- ZBUFFv05_recommendedDInSize @168 rva 0xf2da0
- ZBUFFv05_recommendedDOutSize @169 rva 0xf2db0
- ZBUFFv06_createDCtx @170 rva 0xfda70
- ZBUFFv06_decompressContinue @171 rva 0xfdcd0
- ZBUFFv06_decompressInit @172 rva 0xfdc70
- ZBUFFv06_decompressInitDictionary @173 rva 0xfdb50
- ZBUFFv06_freeDCtx @174 rva 0xfdb10
- ZBUFFv06_getErrorName @175 rva 0xfc3c0
- ZBUFFv06_isError @176 rva 0xfc3b0
- ZBUFFv06_recommendedDInSize @177 rva 0xfe1d0
- ZBUFFv06_recommendedDOutSize @178 rva 0xfe1e0
- ZBUFFv07_createDCtx @179 rva 0x10b940
- ZBUFFv07_createDCtx_advanced @180 rva 0x10b7f0
- ZBUFFv07_decompressContinue @181 rva 0x10bbc0
- ZBUFFv07_decompressInit @182 rva 0x10bb30
- ZBUFFv07_decompressInitDictionary @183 rva 0x10b9d0
- ZBUFFv07_freeDCtx @184 rva 0x10b700
- ZBUFFv07_getErrorName @185 rva 0x109870
- ZBUFFv07_isError @186 rva 0x109860
- ZBUFFv07_recommendedDInSize @187 rva 0x10c1a0
- ZBUFFv07_recommendedDOutSize @188 rva 0x10c1b0
- ZDICT_addEntropyTablesFromBuffer @189 rva 0xc8f00
- ZDICT_finalizeDictionary @190 rva 0xc7730
- ZDICT_getDictHeaderSize @191 rva 0xc7690
- ZDICT_getDictID @192 rva 0xc7670
- ZDICT_getErrorName @193 rva 0xc7650
- ZDICT_isError @194 rva 0xc7640
- ZDICT_optimizeTrainFromBuffer_cover @195 rva 0xbbe40
- ZDICT_optimizeTrainFromBuffer_fastCover @196 rva 0xc4c80
- ZDICT_trainFromBuffer @197 rva 0xc8e80
- ZDICT_trainFromBuffer_cover @198 rva 0xbab60
- ZDICT_trainFromBuffer_fastCover @199 rva 0xc4840
- ZDICT_trainFromBuffer_legacy @200 rva 0xc7aa0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
