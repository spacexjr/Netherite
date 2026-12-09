# Microsoft.UI.Xaml.Internal.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Xaml.Internal.dll`
- size: 935496 bytes
- sha256: `dafecf2aa846f325fe29977cfa53c5e3a418ae6d259a64137682283d766c2e07`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0xaf620
- alignment: section 0x1000, file 0x200
- timestamp: 3026653310
- TLS: false
- x64 exception-directory functions: 1491
- relocation blocks (approx): 207

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xb3a80 | 0x400 | 0xb3c00 | XR |
| .rdata | 0xb5000 | 0x2813a | 0xb4000 | 0x28200 | R |
| .data | 0xde000 | 0xb50 | 0xdc200 | 0x600 | RW |
| .pdata | 0xdf000 | 0x45e4 | 0xdc800 | 0x4600 | R |
| .rsrc | 0xe4000 | 0x490 | 0xe0e00 | 0x600 | R |
| .reloc | 0xe5000 | 0x81c | 0xe1400 | 0xa00 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 12 | no |
| api-ms-win-crt-string-l1-1-0.dll | 5 | no |
| KERNEL32.dll | 35 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 4 | no |
| OLEAUT32.dll | 4 | no |

## Exports

- ColorHelper_ToDisplayNameId @1 rva 0x1a40
- IsOrientationSupportedLegacy @2 rva 0x1ec0
- LsAllocMemory @3 rva 0x56200
- LsAssert @4 rva 0x29f0
- LsCompressSubline @5 rva 0x20680
- LsCreateContext @6 rva 0x1e060
- LsCreateLine @7 rva 0x1ef00
- LsCreateLineGivenBreak @8 rva 0x1ef60
- LsCreateParaBreakingSession @9 rva 0x5f6c0
- LsDebugViewLine @10 rva 0x29f0
- LsDebugViewSubline @11 rva 0x29f0
- LsDestroyBreakRecord @12 rva 0x1f120
- LsDestroyContext @13 rva 0x1ebe0
- LsDestroyLine @14 rva 0x1f040
- LsDestroyMemory @15 rva 0x56250
- LsDestroyParaBreakingSession @16 rva 0x60050
- LsDestroySublineIteratorBidi @17 rva 0x68fb0
- LsDisplayLine @18 rva 0x22fa0
- LsDisplaySubline @19 rva 0x23930
- LsDuplicateBreakRecord @20 rva 0x1f150
- LsEnumLine @21 rva 0x239a0
- LsEnumSubline @22 rva 0x23980
- LsExpandSubline @23 rva 0x20670
- LsFindMasterSubline @24 rva 0x68bb0
- LsFinishCurrentSubline @25 rva 0x204f0
- LsGetHihLsimethods @26 rva 0x579d0
- LsGetInlineBlockLsimethods @27 rva 0x57fc0
- LsGetLineBreaks @28 rva 0x601f0
- LsGetMathLsimethods @29 rva 0x2bea0
- LsGetMinMaxDurUntilHardBreak @30 rva 0x1f080
- LsGetNextDnodeInSublineBidi @31 rva 0x68fa0
- LsGetNextSpanSubline @32 rva 0x68ea0
- LsGetPenaltyModule @33 rva 0x29630
- LsGetReverseLsimethods @34 rva 0x59620
- LsGetRubyLsimethods @35 rva 0x5b0d0
- LsGetStretchabilityForLine @36 rva 0x1f260
- LsGetTatenakayokoLsimethods @37 rva 0x5b980
- LsGetVRubyLsimethods @38 rva 0x5c700
- LsGetWarichuLsimethods @39 rva 0x5f6b0
- LsLwMultDivR @40 rva 0xa8e50
- LsMatchPresSubline @41 rva 0x20660
- LsModifyLineHeight @42 rva 0x1efd0
- LsNewSublineIteratorBidi @43 rva 0x68f70
- LsNotReached @44 rva 0x29f0
- LsPointUV2FromPointUV1 @45 rva 0x709d0
- LsPointXYFromPointUV @46 rva 0x70a70
- LsQueryCpPpointSubline @47 rva 0x68c60
- LsQueryEnumAutonum @48 rva 0x3210
- LsQueryEnumBorderDnode @49 rva 0x69140
- LsQueryEnumCharRunArrays @50 rva 0x693b0
- LsQueryEnumDnode @51 rva 0x68fc0
- LsQueryEnumFrontierDnode @52 rva 0x691c0
- LsQueryEnumGlyphRunArrays @53 rva 0x69450
- LsQueryEnumHih @54 rva 0x579b0
- LsQueryEnumInlineBlock @55 rva 0x57fa0
- LsQueryEnumLine @56 rva 0x68b20
- LsQueryEnumMathAccent @57 rva 0x2cfa0
- LsQueryEnumMathBox @58 rva 0x2e0c0
- LsQueryEnumMathBoxedFormula @59 rva 0x2ecc0
- LsQueryEnumMathDelimiters @60 rva 0x314f0
- LsQueryEnumMathDelimitersWithSeparators @61 rva 0x33520
- LsQueryEnumMathDelimitersWithSeparatorsPart @62 rva 0x335e0
- LsQueryEnumMathEquation @63 rva 0x34d70
- LsQueryEnumMathEquationArray @64 rva 0x34d40
- LsQueryEnumMathFraction @65 rva 0x37c80
- LsQueryEnumMathFunctionApply @66 rva 0x36100
- LsQueryEnumMathGeneral @67 rva 0x39570
- LsQueryEnumMathLeftSubSuperScript @68 rva 0x3b520
- LsQueryEnumMathList @69 rva 0x3e8a0
- LsQueryEnumMathLowerLimit @70 rva 0x3fe60
- LsQueryEnumMathMarshal @71 rva 0x2bd60
- LsQueryEnumMathMatrix @72 rva 0x41b30
- LsQueryEnumMathMatrixCell @73 rva 0x41c00
- LsQueryEnumMathMatrixColumn @74 rva 0x41bb0
- LsQueryEnumMathMatrixRow @75 rva 0x41b60
- LsQueryEnumMathNaryOperator @76 rva 0x44d70
- LsQueryEnumMathOperatorCharacter @77 rva 0x46070
- LsQueryEnumMathOverBar @78 rva 0x46af0
- LsQueryEnumMathPhantom @79 rva 0x47710
- LsQueryEnumMathRadical @80 rva 0x49170
- LsQueryEnumMathSlashedFraction @81 rva 0x4b470
- LsQueryEnumMathStack @82 rva 0x4ca10
- LsQueryEnumMathStretchStack @83 rva 0x4de40
- LsQueryEnumMathSubScript @84 rva 0x4fc90
- LsQueryEnumMathSubSuperScript @85 rva 0x52450
- LsQueryEnumMathSuperScript @86 rva 0x539e0
- LsQueryEnumMathUnderBar @87 rva 0x46af0
- LsQueryEnumMathUpperLimit @88 rva 0x3fe60
- LsQueryEnumMathZone @89 rva 0x56160
- LsQueryEnumPenDnode @90 rva 0x690e0
- LsQueryEnumRealDnode @91 rva 0x69210
- LsQueryEnumReverse @92 rva 0x595e0
- LsQueryEnumRuby @93 rva 0x5b030
- LsQueryEnumSubline @94 rva 0x68dd0
- LsQueryEnumTab @95 rva 0x69390
- LsQueryEnumTatenakayoko @96 rva 0x5b920
- LsQueryEnumText @97 rva 0x692f0
- LsQueryEnumVRuby @98 rva 0x5c690
- LsQueryEnumWarichu @99 rva 0x5f550
- LsQueryLineCpPpoint @100 rva 0x669a0
- LsQueryLineDown @101 rva 0x67690
- LsQueryLineDup @102 rva 0x68880
- LsQueryLineMaxDepth @103 rva 0x68ae0
- LsQueryLinePointPcp @104 rva 0x66fb0
- LsQueryLinePointToSpan @105 rva 0x67f80
- LsQueryLineUp @106 rva 0x67630
- LsQueryLineVisibilityWord @107 rva 0x6b070
- LsQueryLineVisibleRectangle @108 rva 0x67ee0
- LsQueryNumberSpanBoxes @109 rva 0x6a9a0
- LsQueryPointPcpSubline @110 rva 0x68ca0
- LsQuerySpanBoxes @111 rva 0x6a9e0
- LsQuerySpanInfo @112 rva 0x68090
- LsQuerySpanTotalRelativeOffset @113 rva 0x68750
- LsQuerySublineDown @114 rva 0x68d60
- LsQuerySublineUp @115 rva 0x68ce0
- LsQueryTextCellDetails @116 rva 0x67d50
- LsReallocMemory @117 rva 0x56220
- LsSetDebugFlags @118 rva 0x1eee0
- LsSqueezeSubline @119 rva 0x20690
- LsTransformRectangle @120 rva 0x70b10
- LsUpdateBreakRecord @121 rva 0x1f1f0
- LsdnDistribute @122 rva 0x22a90
- LsdnFinishByCurrentPosition @123 rva 0x210f0
- LsdnFinishSimple @124 rva 0x20ef0
- LsdnFinishWordRegular @125 rva 0x216d0
- LsdnFinishWordRegularAddAdvancePen @126 rva 0x21530
- LsdnGetDup @127 rva 0x227d0
- LsdnModifyParaEnding @128 rva 0x22a50
- LsdnQueryPenNode @129 rva 0x22950
- LsdnResetObjDim @130 rva 0x22820
- LsdnResetPenNode @131 rva 0x228b0
- LsdnSetAbsBaseLine @132 rva 0x22a10
- LsdnSetRigidDup @133 rva 0x22780
- LsmsrvFIsOperator @134 rva 0x49780
- LsmsrvGetBreakingQualityForOperatorCharacter @135 rva 0x49aa0
- LsmsrvGetBuildupClass @136 rva 0x49b20
- LsmsrvGetSpacing @137 rva 0x49a30
- LsmsrvGetSpacingClassAsDifferential @138 rva 0x49830
- LsmsrvGetSpacingClassAsMathOp @139 rva 0x49810
- LsmsrvGetSpacingClassAsSubformula @140 rva 0x49820
- LsmsrvGetSpacingClassAsText @141 rva 0x49800
- LsmsrvGetSpacingClassForOperatorCharacter @142 rva 0x49840
- LsmsrvGetSpacingClassForRegularFunction @143 rva 0x49970
- LssbDistributeInSubline @144 rva 0x709c0
- LssbFDoneDisplay @145 rva 0x70770
- LssbFDonePresSubline @146 rva 0x70750
- LssbGetDupSubline @147 rva 0x70700
- LssbGetDurTrailInSubline @148 rva 0x708d0
- LssbGetDurTrailWithPensInSubline @149 rva 0x70940
- LssbGetNumberDnodesInSubline @150 rva 0x70830
- LssbGetObjDimSubline @151 rva 0x706d0
- LssbGetPlsrunsFromSubline @152 rva 0x70790
- LssbGetVisibleDcpInSubline @153 rva 0x70860
- LsusrvCanBreakAfterChar @154 rva 0xa7230
- LsusrvCanBreakBeforeChar @155 rva 0xa7210
- LsusrvCompOnRun @156 rva 0xa75a0
- LsusrvCompSpace @157 rva 0xa7620
- LsusrvExpOnRun @158 rva 0xa7570
- LsusrvExpSpace @159 rva 0xa7660
- LsusrvGetBreakingClass @160 rva 0xa7110
- LsusrvGetBreakingClassForDictionary @161 rva 0xa7250
- LsusrvGetBreakingInfo @162 rva 0xa7000
- LsusrvGetCharCompInfoFullMixed @163 rva 0xa8090
- LsusrvGetCharExpansionInfoFullMixed @164 rva 0xa76a0
- LsusrvGetCompressionInfo @165 rva 0xa73a0
- LsusrvGetExpanInfo @166 rva 0xa7400
- LsusrvGetGlyphCompInfoFullMixed @167 rva 0xa8540
- LsusrvGetGlyphExpansionInfoFullMixed @168 rva 0xa7bf0
- LsusrvGetModWidthClassWarichuCloseParen @169 rva 0xa7560
- LsusrvGetModWidthClassWarichuOpenParen @170 rva 0xa7550
- LsusrvGetModWidthClasses @171 rva 0xa74b0
- LsusrvGetModWidthPairsInfo @172 rva 0xa72c0
- LsusrvGetNumberBreakingUnitsClasses @173 rva 0xa6ff0
- LsusrvGetNumberCompUnits @174 rva 0xa72a0
- LsusrvGetNumberExpanUnits @175 rva 0xa72b0
- LsusrvGetNumberModPairUnits @176 rva 0xa7290
- LsusrvGetNumberModWidthClasses @177 rva 0xa7280
- LsusrvGetNumberOfPriorities @178 rva 0xa8990
- LsusrvModWidthOnRun @179 rva 0xa7570
- LsusrvModWidthSpace @180 rva 0xa75e0
- dvl @181 rva 0x2a60
- dvs @182 rva 0x2a60
- dvsq @183 rva 0x2a60

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
