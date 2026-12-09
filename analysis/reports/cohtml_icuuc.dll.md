# cohtml_icuuc.dll

## Identity

- path: `./Minecraft26.63GDK/cohtml_icuuc.dll`
- size: 1688528 bytes
- sha256: `a754cad4d32b576494c4576edfbd9b6276d42151f1c1f876c813a2262d5e1d75`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1310
- alignment: section 0x1000, file 0x200
- timestamp: 1654869277
- TLS: false
- x64 exception-directory functions: 2334
- relocation blocks (approx): 870

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xe53f4 | 0x400 | 0xe5400 | XR |
| .rdata | 0xe7000 | 0xa0696 | 0xe5800 | 0xa0800 | R |
| .data | 0x188000 | 0x3439 | 0x186000 | 0x1c00 | RW |
| .pdata | 0x18c000 | 0x7980 | 0x187c00 | 0x7a00 | R |
| .idata | 0x194000 | 0x1821 | 0x18f600 | 0x1a00 | R |
| .gfids | 0x196000 | 0x5a90 | 0x191000 | 0x5c00 | R |
| .00cfg | 0x19c000 | 0x151 | 0x196c00 | 0x200 | R |
| .reloc | 0x19d000 | 0x367c | 0x196e00 | 0x3800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 5 | no |
| KERNEL32.dll | 23 | no |
| MSVCP140.dll | 9 | no |
| VCRUNTIME140.dll | 15 | no |
| api-ms-win-crt-string-l1-1-0.dll | 3 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 3 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 13 | no |
| api-ms-win-crt-time-l1-1-0.dll | 3 | no |
| api-ms-win-crt-environment-l1-1-0.dll | 1 | no |
| api-ms-win-crt-math-l1-1-0.dll | 6 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |

Notable imported symbols:

- `fmod`

## Exports

- ??0?$MaybeStackArray@D$0CI@@icu_69@@QEAA@$$QEAV01@@Z @1 rva 0x7040
- ??0?$MaybeStackArray@D$0CI@@icu_69@@QEAA@HW4UErrorCode@@@Z @2 rva 0x19d0
- ??0?$MaybeStackArray@D$0CI@@icu_69@@QEAA@XZ @3 rva 0x66a0
- ??0?$_Atomic_storage@H$03@std@@QEAA@H@Z @4 rva 0xc4c0
- ??0?$_Atomic_storage@H$03@std@@QEAA@XZ @5 rva 0x3ff0
- ??0?$_Atomic_storage@PEAVmutex@std@@$07@std@@QEAA@QEAVmutex@1@@Z @6 rva 0x2800
- ??0?$_Atomic_storage@PEAVmutex@std@@$07@std@@QEAA@XZ @7 rva 0xd600
- ??0?$atomic@H@std@@QEAA@H@Z @8 rva 0x49f0
- ??0?$atomic@H@std@@QEAA@XZ @9 rva 0xd7e0
- ??0?$atomic@PEAVmutex@std@@@std@@QEAA@QEAVmutex@1@@Z @10 rva 0xd640
- ??0?$atomic@PEAVmutex@std@@@std@@QEAA@XZ @11 rva 0x3e10
- ??0Appendable@icu_69@@QEAA@AEBV01@@Z @12 rva 0x8730
- ??0Appendable@icu_69@@QEAA@XZ @13 rva 0xe260
- ??0BreakIterator@icu_69@@IEAA@AEBV01@@Z @14 rva 0xac50
- ??0BreakIterator@icu_69@@IEAA@AEBVLocale@1@0@Z @15 rva 0x2550
- ??0BreakIterator@icu_69@@IEAA@XZ @16 rva 0x5ac0
- ??0Builder@LocaleMatcher@icu_69@@QEAA@$$QEAV012@@Z @17 rva 0x4550
- ??0Builder@LocaleMatcher@icu_69@@QEAA@XZ @18 rva 0x4e30
- ??0ByteSink@icu_69@@QEAA@XZ @19 rva 0xb2b0
- ??0BytesDictionaryMatcher@icu_69@@QEAA@AEBV01@@Z @20 rva 0xdee0
- ??0BytesDictionaryMatcher@icu_69@@QEAA@PEBDHPEAUUDataMemory@@@Z @21 rva 0x3ed0
- ??0BytesTrie@icu_69@@AEAA@PEAXPEBX@Z @22 rva 0x3ce0
- ??0BytesTrie@icu_69@@QEAA@AEBV01@@Z @23 rva 0xc5c0
- ??0BytesTrie@icu_69@@QEAA@PEBX@Z @24 rva 0xc570
- ??0BytesTrieBuilder@icu_69@@QEAA@AEAW4UErrorCode@@@Z @25 rva 0xc230
- ??0CStr@icu_69@@QEAA@AEBVUnicodeString@1@@Z @26 rva 0xa520
- ??0CacheKeyBase@icu_69@@QEAA@AEBV01@@Z @27 rva 0x86d0
- ??0CacheKeyBase@icu_69@@QEAA@XZ @28 rva 0xa660
- ??0CanonicalIterator@icu_69@@QEAA@AEBVUnicodeString@1@AEAW4UErrorCode@@@Z @29 rva 0x1270
- ??0Char16Ptr@icu_69@@QEAA@$$T@Z @30 rva 0x1b30
- ??0Char16Ptr@icu_69@@QEAA@PEAG@Z @31 rva 0xd810
- ??0Char16Ptr@icu_69@@QEAA@PEA_S@Z @32 rva 0x5640
- ??0Char16Ptr@icu_69@@QEAA@PEA_W@Z @33 rva 0xdc80
- ??0CharString@icu_69@@QEAA@$$QEAV01@@Z @34 rva 0x1260
- ??0CharString@icu_69@@QEAA@AEBV01@AEAW4UErrorCode@@@Z @35 rva 0x7cc0
- ??0CharString@icu_69@@QEAA@PEBDHAEAW4UErrorCode@@@Z @36 rva 0x9340
- ??0CharString@icu_69@@QEAA@VStringPiece@1@AEAW4UErrorCode@@@Z @37 rva 0x7020
- ??0CharString@icu_69@@QEAA@XZ @38 rva 0x3e50
- ??0CharStringByteSink@icu_69@@QEAA@PEAVCharString@1@@Z @39 rva 0xafb0
- ??0CharacterIterator@icu_69@@IEAA@AEBV01@@Z @40 rva 0xc2b0
- ??0CharacterIterator@icu_69@@IEAA@H@Z @41 rva 0xe250
- ??0CharacterIterator@icu_69@@IEAA@HH@Z @42 rva 0x4480
- ??0CharacterIterator@icu_69@@IEAA@HHHH@Z @43 rva 0x2050
- ??0CharacterIterator@icu_69@@IEAA@XZ @44 rva 0xbb40
- ??0CheckedArrayByteSink@icu_69@@QEAA@PEADH@Z @45 rva 0xa500
- ??0ConstChar16Ptr@icu_69@@QEAA@$$T@Z @46 rva 0xb540
- ??0ConstChar16Ptr@icu_69@@QEAA@PEBG@Z @47 rva 0x4730
- ??0ConstChar16Ptr@icu_69@@QEAA@PEB_S@Z @48 rva 0x96d0
- ??0ConstChar16Ptr@icu_69@@QEAA@PEB_W@Z @49 rva 0x46b0
- ??0DateInterval@icu_69@@QEAA@AEBV01@@Z @50 rva 0xdbc0
- ??0DateInterval@icu_69@@QEAA@NN@Z @51 rva 0x1080
- ??0DictionaryMatcher@icu_69@@QEAA@AEBV01@@Z @52 rva 0xd990
- ??0DictionaryMatcher@icu_69@@QEAA@XZ @53 rva 0xbde0
- ??0Edits@icu_69@@QEAA@$$QEAV01@@Z @54 rva 0xb4c0
- ??0Edits@icu_69@@QEAA@AEBV01@@Z @55 rva 0x2a50
- ??0Edits@icu_69@@QEAA@XZ @56 rva 0xba40
- ??0ErrorCode@icu_69@@QEAA@AEBV01@@Z @57 rva 0xa490
- ??0ErrorCode@icu_69@@QEAA@XZ @58 rva 0x8ae0
- ??0FilteredBreakIteratorBuilder@icu_69@@IEAA@XZ @59 rva 0x42d0
- ??0FilteredBreakIteratorBuilder@icu_69@@QEAA@AEBV01@@Z @60 rva 0x7e90
- ??0FilteredNormalizer2@icu_69@@QEAA@AEBV01@@Z @61 rva 0x29c0
- ??0FilteredNormalizer2@icu_69@@QEAA@AEBVNormalizer2@1@AEBVUnicodeSet@1@@Z @62 rva 0x7f80
- ??0ForwardCharacterIterator@icu_69@@IEAA@AEBV01@@Z @63 rva 0xa4f0
- ??0ForwardCharacterIterator@icu_69@@IEAA@XZ @64 rva 0xe520
- ??0FullCaseFoldingIterator@icu_69@@QEAA@XZ @65 rva 0x6510
- ??0Hashtable@icu_69@@QEAA@AEAW4UErrorCode@@@Z @66 rva 0xd1c0
- ??0Hashtable@icu_69@@QEAA@CAEAW4UErrorCode@@@Z @67 rva 0x3420
- ??0Hashtable@icu_69@@QEAA@CHAEAW4UErrorCode@@@Z @68 rva 0x8830
- ??0Hashtable@icu_69@@QEAA@P6ACTUElement@@0@Z1AEAW4UErrorCode@@@Z @69 rva 0xd020
- ??0Hashtable@icu_69@@QEAA@XZ @70 rva 0xaee0
- ??0Iterator@BytesTrie@icu_69@@QEAA@AEBV12@HAEAW4UErrorCode@@@Z @71 rva 0x3790
- ??0Iterator@BytesTrie@icu_69@@QEAA@PEBXHAEAW4UErrorCode@@@Z @72 rva 0x1680
- ??0Iterator@Edits@icu_69@@AEAA@PEBGHCC@Z @73 rva 0x7a40
- ??0Iterator@Edits@icu_69@@QEAA@XZ @74 rva 0x24e0
- ??0Iterator@Locale@icu_69@@QEAA@AEBV012@@Z @75 rva 0x5010
- ??0Iterator@Locale@icu_69@@QEAA@XZ @76 rva 0x4b10
- ??0Iterator@UCharsTrie@icu_69@@QEAA@AEBV012@@Z @77 rva 0x3500
- ??0Iterator@UCharsTrie@icu_69@@QEAA@AEBV12@HAEAW4UErrorCode@@@Z @78 rva 0xe650
- ??0Iterator@UCharsTrie@icu_69@@QEAA@VConstChar16Ptr@2@HAEAW4UErrorCode@@@Z @79 rva 0xd130
- ??0Locale@icu_69@@AEAA@W4ELocaleType@01@@Z @80 rva 0x8900
- ??0Locale@icu_69@@QEAA@$$QEAV01@@Z @81 rva 0xa290
- ??0Locale@icu_69@@QEAA@AEBV01@@Z @82 rva 0x5a20
- ??0Locale@icu_69@@QEAA@PEBD000@Z @83 rva 0x9d20
- ??0Locale@icu_69@@QEAA@XZ @84 rva 0xc400
- ??0LocaleBased@icu_69@@QEAA@PEAD0@Z @85 rva 0x2fd0
- ??0LocaleBased@icu_69@@QEAA@PEBD0@Z @86 rva 0x32e0
- ??0LocaleBuilder@icu_69@@QEAA@AEBV01@@Z @87 rva 0x2ad0
- ??0LocaleBuilder@icu_69@@QEAA@XZ @88 rva 0x2d20
- ??0LocaleMatcher@icu_69@@AEAA@AEBVBuilder@01@AEAW4UErrorCode@@@Z @89 rva 0x78d0
- ??0LocaleMatcher@icu_69@@QEAA@$$QEAV01@@Z @90 rva 0xbdc0
- ??0LocalePriorityList@icu_69@@QEAA@VStringPiece@1@AEAW4UErrorCode@@@Z @91 rva 0x5890
- ??0Mutex@icu_69@@QEAA@PEAVUMutex@1@@Z @92 rva 0xe280
- ??0Normalizer2@icu_69@@QEAA@AEBV01@@Z @93 rva 0x8ef0
- ??0Normalizer2@icu_69@@QEAA@XZ @94 rva 0x97f0
- ??0Normalizer2Impl@icu_69@@QEAA@XZ @95 rva 0x4e40
- ??0Normalizer@icu_69@@QEAA@AEBV01@@Z @96 rva 0x40d0
- ??0Normalizer@icu_69@@QEAA@AEBVCharacterIterator@1@W4UNormalizationMode@@@Z @97 rva 0x8030
- ??0Normalizer@icu_69@@QEAA@AEBVUnicodeString@1@W4UNormalizationMode@@@Z @98 rva 0xe5d0
- ??0Normalizer@icu_69@@QEAA@VConstChar16Ptr@1@HW4UNormalizationMode@@@Z @99 rva 0x8980
- ??0ParsePosition@icu_69@@QEAA@AEBV01@@Z @100 rva 0x9020
- ??0ParsePosition@icu_69@@QEAA@H@Z @101 rva 0x3950
- ??0ParsePosition@icu_69@@QEAA@XZ @102 rva 0x1250
- ??0ReorderingBuffer@icu_69@@QEAA@AEBVNormalizer2Impl@1@AEAVUnicodeString@1@@Z @103 rva 0x4f70
- ??0ReorderingBuffer@icu_69@@QEAA@AEBVNormalizer2Impl@1@AEAVUnicodeString@1@AEAW4UErrorCode@@@Z @104 rva 0x12a0
- ??0Replaceable@icu_69@@IEAA@XZ @105 rva 0x4350
- ??0Replaceable@icu_69@@QEAA@AEBV01@@Z @106 rva 0x7df0
- ??0ResourceArray@icu_69@@QEAA@PEBGPEBIHAEBVResourceTracer@1@@Z @107 rva 0x4900
- ??0ResourceArray@icu_69@@QEAA@XZ @108 rva 0xc250
- ??0ResourceBundle@icu_69@@QEAA@AEAW4UErrorCode@@@Z @109 rva 0xa230
- ??0ResourceBundle@icu_69@@QEAA@AEBV01@@Z @110 rva 0x1df0
- ??0ResourceBundle@icu_69@@QEAA@AEBVUnicodeString@1@AEAW4UErrorCode@@@Z @111 rva 0xbec0
- ??0ResourceBundle@icu_69@@QEAA@AEBVUnicodeString@1@AEBVLocale@1@AEAW4UErrorCode@@@Z @112 rva 0x3a30
- ??0ResourceBundle@icu_69@@QEAA@PEAUUResourceBundle@@AEAW4UErrorCode@@@Z @113 rva 0x57d0
- ??0ResourceBundle@icu_69@@QEAA@PEBDAEBVLocale@1@AEAW4UErrorCode@@@Z @114 rva 0xd6e0
- ??0ResourceSink@icu_69@@QEAA@XZ @115 rva 0xd950
- ??0ResourceTable@icu_69@@QEAA@PEBGPEBH0PEBIHAEBVResourceTracer@1@@Z @116 rva 0x9bc0
- ??0ResourceTable@icu_69@@QEAA@XZ @117 rva 0x8240
- ??0ResourceTracer@icu_69@@QEAA@AEBV01@H@Z @118 rva 0x11e0
- ??0ResourceTracer@icu_69@@QEAA@AEBV01@PEBD@Z @119 rva 0x3f40
- ??0ResourceTracer@icu_69@@QEAA@PEBUUResourceBundle@@@Z @120 rva 0x25c0
- ??0ResourceTracer@icu_69@@QEAA@PEBUUResourceBundle@@H@Z @121 rva 0x4380
- ??0ResourceTracer@icu_69@@QEAA@PEBUUResourceBundle@@PEBD@Z @122 rva 0x6d10
- ??0ResourceTracer@icu_69@@QEAA@XZ @123 rva 0xb2a0
- ??0ResourceValue@icu_69@@IEAA@XZ @124 rva 0x6fe0
- ??0Result@LocaleMatcher@icu_69@@AEAA@PEBVLocale@2@0HHC@Z @125 rva 0xb5f0
- ??0Result@LocaleMatcher@icu_69@@QEAA@$$QEAV012@@Z @126 rva 0xc9a0
- ??0RuleBasedBreakIterator@icu_69@@AEAA@PEAURBBIDataHeader@1@AEAW4UErrorCode@@@Z @127 rva 0x6c00
- ??0RuleBasedBreakIterator@icu_69@@QEAA@AEBV01@@Z @128 rva 0xac00
- ??0RuleBasedBreakIterator@icu_69@@QEAA@AEBVUnicodeString@1@AEAUUParseError@@AEAW4UErrorCode@@@Z @129 rva 0x1e20
- ??0RuleBasedBreakIterator@icu_69@@QEAA@PEAUUDataMemory@@AEAW4UErrorCode@@@Z @130 rva 0x4d20
- ??0RuleBasedBreakIterator@icu_69@@QEAA@PEBEIAEAW4UErrorCode@@@Z @131 rva 0x7380
- ??0RuleBasedBreakIterator@icu_69@@QEAA@XZ @132 rva 0x4970
- ??0SharedObject@icu_69@@QEAA@AEBV01@@Z @133 rva 0xce40
- ??0SharedObject@icu_69@@QEAA@XZ @134 rva 0xa6c0
- ??0SimpleFilteredBreakIteratorBuilder@icu_69@@QEAA@AEAW4UErrorCode@@@Z @135 rva 0x4ee0
- ??0SimpleFilteredBreakIteratorBuilder@icu_69@@QEAA@AEBVLocale@1@AEAW4UErrorCode@@@Z @136 rva 0x8340
- ??0SimpleFormatter@icu_69@@QEAA@AEBV01@@Z @137 rva 0x9090
- ??0SimpleFormatter@icu_69@@QEAA@AEBVUnicodeString@1@AEAW4UErrorCode@@@Z @138 rva 0x2b90
- ??0SimpleFormatter@icu_69@@QEAA@AEBVUnicodeString@1@HHAEAW4UErrorCode@@@Z @139 rva 0x6240
- ??0SimpleFormatter@icu_69@@QEAA@XZ @140 rva 0xa8c0
- ??0StackUResourceBundle@icu_69@@QEAA@XZ @141 rva 0xbe10
- ??0StringCharacterIterator@icu_69@@IEAA@XZ @142 rva 0x8220
- ??0StringCharacterIterator@icu_69@@QEAA@AEBV01@@Z @143 rva 0xe4c0
- ??0StringCharacterIterator@icu_69@@QEAA@AEBVUnicodeString@1@@Z @144 rva 0x3340
- ??0StringCharacterIterator@icu_69@@QEAA@AEBVUnicodeString@1@H@Z @145 rva 0x16c0
- ??0StringCharacterIterator@icu_69@@QEAA@AEBVUnicodeString@1@HHH@Z @146 rva 0x6280
- ??0StringEnumeration@icu_69@@IEAA@XZ @147 rva 0xe5b0
- ??0StringEnumeration@icu_69@@QEAA@AEBV01@@Z @148 rva 0xae10
- ??0StringPiece@icu_69@@QEAA@$$T@Z @149 rva 0x74e0
- ??0StringPiece@icu_69@@QEAA@AEBV01@H@Z @150 rva 0x11f0
- ??0StringPiece@icu_69@@QEAA@AEBV01@HH@Z @151 rva 0x9010
- ??0StringPiece@icu_69@@QEAA@AEBV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@@Z @152 rva 0x5e70
- ??0StringPiece@icu_69@@QEAA@PEBD@Z @153 rva 0x2200
- ??0StringPiece@icu_69@@QEAA@PEBDH@Z @154 rva 0x81c0
- ??0StringPiece@icu_69@@QEAA@XZ @155 rva 0x3430
- ??0StringTrieBuilder@icu_69@@IEAA@XZ @156 rva 0x6780
- ??0StringTrieBuilder@icu_69@@QEAA@AEBV01@@Z @157 rva 0x53c0
- ??0SymbolTable@icu_69@@QEAA@AEBV01@@Z @158 rva 0xabb0
- ??0SymbolTable@icu_69@@QEAA@XZ @159 rva 0x28f0
- ??0UCharCharacterIterator@icu_69@@IEAA@XZ @160 rva 0xbb30
- ??0UCharCharacterIterator@icu_69@@QEAA@AEBV01@@Z @161 rva 0x74f0
- ??0UCharCharacterIterator@icu_69@@QEAA@VConstChar16Ptr@1@H@Z @162 rva 0xa070
- ??0UCharCharacterIterator@icu_69@@QEAA@VConstChar16Ptr@1@HH@Z @163 rva 0x2140
- ??0UCharCharacterIterator@icu_69@@QEAA@VConstChar16Ptr@1@HHHH@Z @164 rva 0xa6b0
- ??0UCharsDictionaryMatcher@icu_69@@QEAA@AEBV01@@Z @165 rva 0x5130
- ??0UCharsDictionaryMatcher@icu_69@@QEAA@PEB_SPEAUUDataMemory@@@Z @166 rva 0x2b50
- ??0UCharsTrie@icu_69@@AEAA@PEA_SPEB_S@Z @167 rva 0x4fd0
- ??0UCharsTrie@icu_69@@QEAA@AEBV01@@Z @168 rva 0xe040
- ??0UCharsTrie@icu_69@@QEAA@VConstChar16Ptr@1@@Z @169 rva 0x5b40
- ??0UCharsTrieBuilder@icu_69@@QEAA@AEAW4UErrorCode@@@Z @170 rva 0x5bb0
- ??0UMutex@icu_69@@QEAA@XZ @171 rva 0x2840
- ??0UObject@icu_69@@QEAA@AEBV01@@Z @172 rva 0x5b70
- ??0UObject@icu_69@@QEAA@XZ @173 rva 0xe5f0
- ??0UStack@icu_69@@QEAA@AEAW4UErrorCode@@@Z @174 rva 0xdc40
- ??0UStack@icu_69@@QEAA@HAEAW4UErrorCode@@@Z @175 rva 0xbdb0
- ??0UStack@icu_69@@QEAA@P6AXPEAX@ZP6ACTUElement@@2@ZAEAW4UErrorCode@@@Z @176 rva 0xe4b0
- ??0UStack@icu_69@@QEAA@P6AXPEAX@ZP6ACTUElement@@2@ZHAEAW4UErrorCode@@@Z @177 rva 0x5620
- ??0UStringEnumeration@icu_69@@QEAA@AEBV01@@Z @178 rva 0x6230
- ??0UStringEnumeration@icu_69@@QEAA@PEAUUEnumeration@@@Z @179 rva 0xbf90
- ??0UStringSet@icu_69@@QEAA@AEAW4UErrorCode@@@Z @180 rva 0xd540
- ??0UVector32@icu_69@@QEAA@AEAW4UErrorCode@@@Z @181 rva 0x9df0
- ??0UVector32@icu_69@@QEAA@HAEAW4UErrorCode@@@Z @182 rva 0x8ec0
- ??0UVector64@icu_69@@QEAA@AEAW4UErrorCode@@@Z @183 rva 0xb780
- ??0UVector64@icu_69@@QEAA@HAEAW4UErrorCode@@@Z @184 rva 0xa120
- ??0UVector@icu_69@@QEAA@AEAW4UErrorCode@@@Z @185 rva 0x4de0
- ??0UVector@icu_69@@QEAA@HAEAW4UErrorCode@@@Z @186 rva 0x13c0
- ??0UVector@icu_69@@QEAA@P6AXPEAX@ZP6ACTUElement@@2@ZAEAW4UErrorCode@@@Z @187 rva 0x48a0
- ??0UVector@icu_69@@QEAA@P6AXPEAX@ZP6ACTUElement@@2@ZHAEAW4UErrorCode@@@Z @188 rva 0x8f10
- ??0UnicodeFilter@icu_69@@QEAA@AEBV01@@Z @189 rva 0xc060
- ??0UnicodeFilter@icu_69@@QEAA@XZ @190 rva 0xad50
- ??0UnicodeFunctor@icu_69@@QEAA@AEBV01@@Z @191 rva 0xab50
- ??0UnicodeFunctor@icu_69@@QEAA@XZ @192 rva 0xba50
- ??0UnicodeMatcher@icu_69@@QEAA@AEBV01@@Z @193 rva 0x7550
- ??0UnicodeMatcher@icu_69@@QEAA@XZ @194 rva 0x8ba0
- ??0UnicodeSet@icu_69@@AEAA@AEBV01@C@Z @195 rva 0xcbb0
- ??0UnicodeSet@icu_69@@QEAA@AEBV01@@Z @196 rva 0x3c80
- ??0UnicodeSet@icu_69@@QEAA@AEBVUnicodeString@1@AEAVParsePosition@1@IPEBVSymbolTable@1@AEAW4UErrorCode@@@Z @197 rva 0xd4a0
- ??0UnicodeSet@icu_69@@QEAA@AEBVUnicodeString@1@AEAW4UErrorCode@@@Z @198 rva 0x4150
- ??0UnicodeSet@icu_69@@QEAA@AEBVUnicodeString@1@IPEBVSymbolTable@1@AEAW4UErrorCode@@@Z @199 rva 0x4110
- ??0UnicodeSet@icu_69@@QEAA@HH@Z @200 rva 0x3410

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 20

## Status

- analysis: parsed
- implementation: not started
- validation: none
