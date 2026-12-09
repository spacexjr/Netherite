# cohtml.WindowsDesktop.dll

## Identity

- path: `./Minecraft26.63GDK/cohtml.WindowsDesktop.dll`
- size: 7514576 bytes
- sha256: `9ad9a26235c016e55fe68800cb3d00843a83840f9683cc478a2a6079d59b4669`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x18cfa8
- alignment: section 0x1000, file 0x200
- timestamp: 1782843018
- TLS: true
- TLS callbacks: 0x18cbf4
- x64 exception-directory functions: 22068
- relocation blocks (approx): 2217

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x5fd618 | 0x400 | 0x5fd800 | XR |
| .rdata | 0x5ff000 | 0xdcf10 | 0x5fdc00 | 0xdd000 | R |
| .data | 0x6dc000 | 0x12284 | 0x6dac00 | 0x7400 | RW |
| .pdata | 0x6ef000 | 0x40a70 | 0x6e2000 | 0x40c00 | R |
| .rsrc | 0x730000 | 0x628 | 0x722c00 | 0x800 | R |
| .reloc | 0x731000 | 0x569c | 0x723400 | 0x5800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| v8.dll | 281 | no |
| v8_libplatform.dll | 18 | no |
| v8_libbase.dll | 1 | no |
| KERNEL32.dll | 29 | no |
| RenoirCore.WindowsDesktop.dll | 28 | no |
| MSVCP140.dll | 79 | no |
| bcrypt.dll | 10 | no |
| VCRUNTIME140.dll | 11 | no |
| VCRUNTIME140_1.dll | 1 | no |
| api-ms-win-crt-string-l1-1-0.dll | 10 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 15 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 14 | no |
| api-ms-win-crt-math-l1-1-0.dll | 30 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 5 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 1 | no |
| api-ms-win-crt-time-l1-1-0.dll | 1 | no |

Notable imported symbols:

- `fmodf`

## Exports

- ??0DedicatedHeapAllocator@cohtml@@QEAA@Usingleton_ctor_token_t@01@@Z @1 rva 0x18ab00
- ??0IAllocator@cohtml@@QEAA@AEBV01@@Z @2 rva 0x111e5c
- ??0IAllocator@cohtml@@QEAA@XZ @3 rva 0x111e5c
- ??0IAsyncResourceHandler@cohtml@@IEAA@XZ @4 rva 0x189960
- ??0IAsyncResourceHandler@cohtml@@QEAA@AEBV01@@Z @5 rva 0x189960
- ??0IAsyncResourceRequest@cohtml@@QEAA@AEBV01@@Z @6 rva 0x283fac
- ??0IAsyncResourceRequest@cohtml@@QEAA@XZ @7 rva 0x283fac
- ??0IAsyncResourceResponse@cohtml@@IEAA@XZ @8 rva 0x283fbc
- ??0IAsyncResourceResponse@cohtml@@QEAA@AEBV01@@Z @9 rva 0x283fbc
- ??0IAsyncResourceStreamResponse@cohtml@@IEAA@XZ @10 rva 0x283fcc
- ??0IAsyncResourceStreamResponse@cohtml@@QEAA@AEBV01@@Z @11 rva 0x283fcc
- ??0IBreakIterator@i18n@cohtml@@QEAA@AEBV012@@Z @12 rva 0x17083c
- ??0IBreakIterator@i18n@cohtml@@QEAA@XZ @13 rva 0x17083c
- ??0IClientSideSocket@cohtml@@QEAA@AEBV01@@Z @14 rva 0x4f2aec
- ??0IClientSideSocket@cohtml@@QEAA@XZ @15 rva 0x4f2aec
- ??0IDataStorageHandler@cohtml@@QEAA@AEBV01@@Z @16 rva 0x18a454
- ??0IDataStorageHandler@cohtml@@QEAA@XZ @17 rva 0x18a454
- ??0IDataStorageRequest@cohtml@@QEAA@AEBV01@@Z @18 rva 0x283fdc
- ??0IDataStorageRequest@cohtml@@QEAA@XZ @19 rva 0x283fdc
- ??0IDataStorageResponse@cohtml@@QEAA@AEBV01@@Z @20 rva 0x283fec
- ??0IDataStorageResponse@cohtml@@QEAA@XZ @21 rva 0x283fec
- ??0IDecoder@media@cohtml@@QEAA@AEBV012@@Z @22 rva 0x34c7d8
- ??0IDecoder@media@cohtml@@QEAA@XZ @23 rva 0x34c7d8
- ??0IDecoderCallbacks@media@cohtml@@QEAA@AEBV012@@Z @24 rva 0x34c7e8
- ??0IDecoderCallbacks@media@cohtml@@QEAA@XZ @25 rva 0x34c7e8
- ??0IDemuxer@media@cohtml@@QEAA@AEBV012@@Z @26 rva 0x3ce1d0
- ??0IDemuxer@media@cohtml@@QEAA@XZ @27 rva 0x3ce1d0
- ??0IDemuxerPlaybackCallbacks@media@cohtml@@QEAA@AEBV012@@Z @28 rva 0x3ce1e0
- ??0IDemuxerPlaybackCallbacks@media@cohtml@@QEAA@XZ @29 rva 0x3ce1e0
- ??0IDemuxerSeekCallbacks@media@cohtml@@QEAA@AEBV012@@Z @30 rva 0x3ce1e0
- ??0IDemuxerSeekCallbacks@media@cohtml@@QEAA@XZ @31 rva 0x3ce1e0
- ??0IFileSystemReader@cohtml@@IEAA@XZ @32 rva 0x189fac
- ??0IFileSystemReader@cohtml@@QEAA@AEBV01@@Z @33 rva 0x283ffc
- ??0IFileSystemWriter@cohtml@@IEAA@XZ @34 rva 0x18904c
- ??0IFileSystemWriter@cohtml@@QEAA@AEBV01@@Z @35 rva 0x18904c
- ??0IInternationalizationManager@cohtml@@QEAA@AEBV01@@Z @36 rva 0x18a438
- ??0IInternationalizationManager@cohtml@@QEAA@XZ @37 rva 0x18a438
- ??0ILocalizationManager@cohtml@@QEAA@AEBV01@@Z @38 rva 0x337544
- ??0ILocalizationManager@cohtml@@QEAA@XZ @39 rva 0x337544
- ??0ILogHandler@Logging@cohtml@@QEAA@AEBV012@@Z @40 rva 0x18a088
- ??0ILogHandler@Logging@cohtml@@QEAA@XZ @41 rva 0x18a088
- ??0IPerformanceHandler@Profile@cohtml@@QEAA@AEBV012@@Z @42 rva 0x18a41c
- ??0IPerformanceHandler@Profile@cohtml@@QEAA@XZ @43 rva 0x18a41c
- ??0IProfileMarkersTracer@cohtml@@QEAA@AEBV01@@Z @44 rva 0x284020
- ??0IProfileMarkersTracer@cohtml@@QEAA@XZ @45 rva 0x284020
- ??0ISocketListener@cohtml@@QEAA@AEBV01@@Z @46 rva 0x18a06c
- ??0ISocketListener@cohtml@@QEAA@XZ @47 rva 0x18a06c
- ??0ISyncStreamReader@cohtml@@IEAA@XZ @48 rva 0x161e94
- ??0ISyncStreamReader@cohtml@@QEAA@AEBV01@@Z @49 rva 0x284030
- ??0ISyncStreamWriter@cohtml@@IEAA@XZ @50 rva 0x284054
- ??0ISyncStreamWriter@cohtml@@QEAA@AEBV01@@Z @51 rva 0x284054
- ??0ITextInputHandler@cohtml@@QEAA@AEBV01@@Z @52 rva 0x34b244
- ??0ITextInputHandler@cohtml@@QEAA@XZ @53 rva 0x34b244
- ??0ITextTransformationManager@cohtml@@QEAA@AEBV01@@Z @54 rva 0x18a400
- ??0ITextTransformationManager@cohtml@@QEAA@XZ @55 rva 0x18a400
- ??0ITimeZoneProvider@cohtml@@QEAA@AEBV01@@Z @56 rva 0x5de260
- ??0ITimeZoneProvider@cohtml@@QEAA@XZ @57 rva 0x5de260
- ??0IViewListener@cohtml@@QEAA@AEBV01@@Z @58 rva 0x1892d8
- ??0IViewListener@cohtml@@QEAA@XZ @59 rva 0x1892d8
- ??0IVirtualAllocator@cohtml@@QEAA@AEBV01@@Z @60 rva 0x284064
- ??0IVirtualAllocator@cohtml@@QEAA@XZ @61 rva 0x284064
- ??0Library@cohtml@@QEAA@AEBV01@@Z @62 rva 0x284074
- ??0Library@cohtml@@QEAA@XZ @63 rva 0x284074
- ??0Property@cohtml@@QEAA@AEBV01@@Z @64 rva 0x2ff1b4
- ??0Property@cohtml@@QEAA@PEBD_N@Z @65 rva 0x5fe574
- ??0TypeDescription@cohtml@@QEAA@AEBV01@@Z @66 rva 0x2ff1d0
- ??1IAllocator@cohtml@@UEAA@XZ @67 rva 0x111e50
- ??1IAsyncResourceHandler@cohtml@@UEAA@XZ @68 rva 0x189954
- ??1IAsyncResourceRequest@cohtml@@UEAA@XZ @69 rva 0x18e1b0
- ??1IAsyncResourceResponse@cohtml@@UEAA@XZ @70 rva 0x18e1bc
- ??1IAsyncResourceStreamResponse@cohtml@@UEAA@XZ @71 rva 0x18e1c8
- ??1IBreakIterator@i18n@cohtml@@UEAA@XZ @72 rva 0x170830
- ??1IClientSideSocket@cohtml@@UEAA@XZ @73 rva 0x18a92c
- ??1IDataStorageHandler@cohtml@@UEAA@XZ @74 rva 0x18a448
- ??1IDataStorageRequest@cohtml@@UEAA@XZ @75 rva 0x18e1d4
- ??1IDataStorageResponse@cohtml@@UEAA@XZ @76 rva 0x18e1e0
- ??1IDecoder@media@cohtml@@UEAA@XZ @77 rva 0x18dfcc
- ??1IDecoderCallbacks@media@cohtml@@UEAA@XZ @78 rva 0x18dfd8
- ??1IDemuxer@media@cohtml@@UEAA@XZ @79 rva 0x18e01c
- ??1IDemuxerPlaybackCallbacks@media@cohtml@@UEAA@XZ @80 rva 0x18e028
- ??1IDemuxerSeekCallbacks@media@cohtml@@UEAA@XZ @81 rva 0x18e028
- ??1IFileSystemReader@cohtml@@UEAA@XZ @82 rva 0x189f98
- ??1IFileSystemWriter@cohtml@@UEAA@XZ @83 rva 0x189040
- ??1IInternationalizationManager@cohtml@@UEAA@XZ @84 rva 0x18a42c
- ??1ILocalizationManager@cohtml@@UEAA@XZ @85 rva 0x18e1ec
- ??1ILogHandler@Logging@cohtml@@UEAA@XZ @86 rva 0x18a07c
- ??1IPerformanceHandler@Profile@cohtml@@UEAA@XZ @87 rva 0x18a410
- ??1IProfileMarkersTracer@cohtml@@UEAA@XZ @88 rva 0x18e1f8
- ??1ISocketListener@cohtml@@UEAA@XZ @89 rva 0x18a060
- ??1ISyncStreamReader@cohtml@@UEAA@XZ @90 rva 0x161e80
- ??1ISyncStreamWriter@cohtml@@UEAA@XZ @91 rva 0x18e204
- ??1ITextInputHandler@cohtml@@UEAA@XZ @92 rva 0x18e210
- ??1ITextTransformationManager@cohtml@@UEAA@XZ @93 rva 0x18a3f4
- ??1ITimeZoneProvider@cohtml@@UEAA@XZ @94 rva 0x18e21c
- ??1IViewListener@cohtml@@UEAA@XZ @95 rva 0x1892cc
- ??1IVirtualAllocator@cohtml@@UEAA@XZ @96 rva 0x18e228
- ??1Library@cohtml@@UEAA@XZ @97 rva 0x18e14c
- ??1Property@cohtml@@UEAA@XZ @98 rva 0x18e234
- ??1TypeDescription@cohtml@@QEAA@XZ @99 rva 0x13fa30
- ??2IEventHandler@cohtml@@SAPEAX_K@Z @100 rva 0x18a9cc
- ??2Property@cohtml@@SAPEAX_K@Z @101 rva 0x18a9cc
- ??3IEventHandler@cohtml@@SAXPEAX@Z @102 rva 0x18a9c0
- ??3Property@cohtml@@SAXPEAX@Z @103 rva 0x18a9c0
- ??4?$CoherentToString@DX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @104 rva 0x18ab00
- ??4?$CoherentToString@DX@cohtml@@QEAAAEAU01@AEBU01@@Z @105 rva 0x18ab00
- ??4?$CoherentToString@EX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @106 rva 0x18ab00
- ??4?$CoherentToString@EX@cohtml@@QEAAAEAU01@AEBU01@@Z @107 rva 0x18ab00
- ??4?$CoherentToString@FX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @108 rva 0x18ab00
- ??4?$CoherentToString@FX@cohtml@@QEAAAEAU01@AEBU01@@Z @109 rva 0x18ab00
- ??4?$CoherentToString@GX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @110 rva 0x18ab00
- ??4?$CoherentToString@GX@cohtml@@QEAAAEAU01@AEBU01@@Z @111 rva 0x18ab00
- ??4?$CoherentToString@HX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @112 rva 0x18ab00
- ??4?$CoherentToString@HX@cohtml@@QEAAAEAU01@AEBU01@@Z @113 rva 0x18ab00
- ??4?$CoherentToString@IX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @114 rva 0x18ab00
- ??4?$CoherentToString@IX@cohtml@@QEAAAEAU01@AEBU01@@Z @115 rva 0x18ab00
- ??4?$CoherentToString@JX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @116 rva 0x18ab00
- ??4?$CoherentToString@JX@cohtml@@QEAAAEAU01@AEBU01@@Z @117 rva 0x18ab00
- ??4?$CoherentToString@KX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @118 rva 0x18ab00
- ??4?$CoherentToString@KX@cohtml@@QEAAAEAU01@AEBU01@@Z @119 rva 0x18ab00
- ??4?$CoherentToString@MX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @120 rva 0x18ab00
- ??4?$CoherentToString@MX@cohtml@@QEAAAEAU01@AEBU01@@Z @121 rva 0x18ab00
- ??4?$CoherentToString@NX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @122 rva 0x18ab00
- ??4?$CoherentToString@NX@cohtml@@QEAAAEAU01@AEBU01@@Z @123 rva 0x18ab00
- ??4?$CoherentToString@PEADX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @124 rva 0x18ab00
- ??4?$CoherentToString@PEADX@cohtml@@QEAAAEAU01@AEBU01@@Z @125 rva 0x18ab00
- ??4?$CoherentToString@PEA_SX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @126 rva 0x18ab00
- ??4?$CoherentToString@PEA_SX@cohtml@@QEAAAEAU01@AEBU01@@Z @127 rva 0x18ab00
- ??4?$CoherentToString@PEA_UX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @128 rva 0x18ab00
- ??4?$CoherentToString@PEA_UX@cohtml@@QEAAAEAU01@AEBU01@@Z @129 rva 0x18ab00
- ??4?$CoherentToString@PEA_WX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @130 rva 0x18ab00
- ??4?$CoherentToString@PEA_WX@cohtml@@QEAAAEAU01@AEBU01@@Z @131 rva 0x18ab00
- ??4?$CoherentToString@PEBDX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @132 rva 0x18ab00
- ??4?$CoherentToString@PEBDX@cohtml@@QEAAAEAU01@AEBU01@@Z @133 rva 0x18ab00
- ??4?$CoherentToString@PEB_SX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @134 rva 0x18ab00
- ??4?$CoherentToString@PEB_SX@cohtml@@QEAAAEAU01@AEBU01@@Z @135 rva 0x18ab00
- ??4?$CoherentToString@PEB_UX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @136 rva 0x18ab00
- ??4?$CoherentToString@PEB_UX@cohtml@@QEAAAEAU01@AEBU01@@Z @137 rva 0x18ab00
- ??4?$CoherentToString@PEB_WX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @138 rva 0x18ab00
- ??4?$CoherentToString@PEB_WX@cohtml@@QEAAAEAU01@AEBU01@@Z @139 rva 0x18ab00
- ??4?$CoherentToString@_JX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @140 rva 0x18ab00
- ??4?$CoherentToString@_JX@cohtml@@QEAAAEAU01@AEBU01@@Z @141 rva 0x18ab00
- ??4?$CoherentToString@_KX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @142 rva 0x18ab00
- ??4?$CoherentToString@_KX@cohtml@@QEAAAEAU01@AEBU01@@Z @143 rva 0x18ab00
- ??4?$CoherentToString@_NX@cohtml@@QEAAAEAU01@$$QEAU01@@Z @144 rva 0x18ab00
- ??4?$CoherentToString@_NX@cohtml@@QEAAAEAU01@AEBU01@@Z @145 rva 0x18ab00
- ??4DedicatedHeapAllocator@cohtml@@QEAAAEAV01@$$QEAV01@@Z @146 rva 0x4f2764
- ??4DedicatedHeapAllocator@cohtml@@QEAAAEAV01@AEBV01@@Z @147 rva 0x4f27c0
- ??4IAllocator@cohtml@@QEAAAEAV01@AEBV01@@Z @148 rva 0x18ab00
- ??4IAsyncResourceHandler@cohtml@@QEAAAEAV01@AEBV01@@Z @149 rva 0x18ab00
- ??4IAsyncResourceRequest@cohtml@@QEAAAEAV01@AEBV01@@Z @150 rva 0x18ab00
- ??4IAsyncResourceResponse@cohtml@@QEAAAEAV01@AEBV01@@Z @151 rva 0x18ab00
- ??4IAsyncResourceStreamResponse@cohtml@@QEAAAEAV01@AEBV01@@Z @152 rva 0x18ab00
- ??4IBreakIterator@i18n@cohtml@@QEAAAEAV012@AEBV012@@Z @153 rva 0x18ab00
- ??4IClientSideSocket@cohtml@@QEAAAEAV01@AEBV01@@Z @154 rva 0x18ab00
- ??4IDataStorageHandler@cohtml@@QEAAAEAV01@AEBV01@@Z @155 rva 0x18ab00
- ??4IDataStorageRequest@cohtml@@QEAAAEAV01@AEBV01@@Z @156 rva 0x18ab00
- ??4IDataStorageResponse@cohtml@@QEAAAEAV01@AEBV01@@Z @157 rva 0x18ab00
- ??4IDecoder@media@cohtml@@QEAAAEAV012@AEBV012@@Z @158 rva 0x18ab00
- ??4IDecoderCallbacks@media@cohtml@@QEAAAEAV012@AEBV012@@Z @159 rva 0x18ab00
- ??4IDemuxer@media@cohtml@@QEAAAEAV012@AEBV012@@Z @160 rva 0x18ab00
- ??4IDemuxerPlaybackCallbacks@media@cohtml@@QEAAAEAV012@AEBV012@@Z @161 rva 0x18ab00
- ??4IDemuxerSeekCallbacks@media@cohtml@@QEAAAEAV012@AEBV012@@Z @162 rva 0x18ab00
- ??4IFileSystemReader@cohtml@@QEAAAEAV01@AEBV01@@Z @163 rva 0x284084
- ??4IFileSystemWriter@cohtml@@QEAAAEAV01@AEBV01@@Z @164 rva 0x18ab00
- ??4IInternationalizationManager@cohtml@@QEAAAEAV01@AEBV01@@Z @165 rva 0x18ab00
- ??4ILocalizationManager@cohtml@@QEAAAEAV01@AEBV01@@Z @166 rva 0x18ab00
- ??4ILogHandler@Logging@cohtml@@QEAAAEAV012@AEBV012@@Z @167 rva 0x18ab00
- ??4IPerformanceHandler@Profile@cohtml@@QEAAAEAV012@AEBV012@@Z @168 rva 0x18ab00
- ??4IProfileMarkersTracer@cohtml@@QEAAAEAV01@AEBV01@@Z @169 rva 0x18ab00
- ??4ISocketListener@cohtml@@QEAAAEAV01@AEBV01@@Z @170 rva 0x18ab00
- ??4ISyncStreamReader@cohtml@@QEAAAEAV01@AEBV01@@Z @171 rva 0x28409c
- ??4ISyncStreamWriter@cohtml@@QEAAAEAV01@AEBV01@@Z @172 rva 0x18ab00
- ??4ITextInputHandler@cohtml@@QEAAAEAV01@AEBV01@@Z @173 rva 0x18ab00
- ??4ITextTransformationManager@cohtml@@QEAAAEAV01@AEBV01@@Z @174 rva 0x18ab00
- ??4ITimeZoneProvider@cohtml@@QEAAAEAV01@AEBV01@@Z @175 rva 0x18ab00
- ??4IViewListener@cohtml@@QEAAAEAV01@AEBV01@@Z @176 rva 0x18ab00
- ??4IVirtualAllocator@cohtml@@QEAAAEAV01@AEBV01@@Z @177 rva 0x18ab00
- ??4Library@cohtml@@QEAAAEAV01@AEBV01@@Z @178 rva 0x18ab00
- ??4Property@cohtml@@QEAAAEAV01@AEBV01@@Z @179 rva 0x4f2afc
- ??_7IAllocator@cohtml@@6B@ @180 rva 0x6075a8
- ??_7IAsyncResourceHandler@cohtml@@6B@ @181 rva 0x60b160
- ??_7IAsyncResourceRequest@cohtml@@6B@ @182 rva 0x603b98
- ??_7IAsyncResourceResponse@cohtml@@6B@ @183 rva 0x603ad8
- ??_7IAsyncResourceStreamResponse@cohtml@@6B@ @184 rva 0x6011a0
- ??_7IBreakIterator@i18n@cohtml@@6B@ @185 rva 0x609b40
- ??_7IClientSideSocket@cohtml@@6B@ @186 rva 0x60b748
- ??_7IDataStorageHandler@cohtml@@6B@ @187 rva 0x60b4c0
- ??_7IDataStorageRequest@cohtml@@6B@ @188 rva 0x641750
- ??_7IDataStorageResponse@cohtml@@6B@ @189 rva 0x641730
- ??_7IDecoder@media@cohtml@@6B@ @190 rva 0x631a88
- ??_7IDecoderCallbacks@media@cohtml@@6B@ @191 rva 0x631a68
- ??_7IDemuxer@media@cohtml@@6B@ @192 rva 0x6351a8
- ??_7IDemuxerPlaybackCallbacks@media@cohtml@@6B@ @193 rva 0x6351e0
- ??_7IDemuxerSeekCallbacks@media@cohtml@@6B@ @194 rva 0x6351e0
- ??_7IFileSystemReader@cohtml@@6B@ @195 rva 0x60b3b0
- ??_7IFileSystemWriter@cohtml@@6B@ @196 rva 0x60b030
- ??_7IInternationalizationManager@cohtml@@6B@ @197 rva 0x60b498
- ??_7ILocalizationManager@cohtml@@6B@ @198 rva 0x6417b8
- ??_7ILogHandler@Logging@cohtml@@6B@ @199 rva 0x60b448
- ??_7IPerformanceHandler@Profile@cohtml@@6B@ @200 rva 0x60b480

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 20

## Status

- analysis: parsed
- implementation: not started
- validation: none
