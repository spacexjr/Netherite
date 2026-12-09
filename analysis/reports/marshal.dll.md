# marshal.dll

## Identity

- path: `./Minecraft26.63GDK/marshal.dll`
- size: 505888 bytes
- sha256: `9eb7157a68ca558cb34e19e712f64060c998c46fb516bc478e4c208a7b61aab6`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x1830
- alignment: section 0x1000, file 0x1000
- timestamp: 3353608350
- TLS: false
- x64 exception-directory functions: 1374
- relocation blocks (approx): 1474

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x52e4c | 0x1000 | 0x53000 | XR |
| fothk | 0x54000 | 0x1000 | 0x54000 | 0x1000 | XR |
| .rdata | 0x55000 | 0x19b14 | 0x55000 | 0x1a000 | R |
| .data | 0x6f000 | 0x49a0 | 0x6f000 | 0x1000 | RW |
| .pdata | 0x74000 | 0x4068 | 0x70000 | 0x5000 | R |
| .reloc | 0x79000 | 0x39f4 | 0x75000 | 0x4000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 1 | no |
| Microsoft.UI.Composition.OSSupport.dll | 24 | no |
| api-ms-win-ntuser-rectangle-l1-1-0.dll | 2 | no |
| api-ms-win-core-registry-l1-1-0.dll | 3 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 4 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 3 | no |
| api-ms-win-core-synch-l1-1-0.dll | 18 | no |
| api-ms-win-core-synch-l1-2-1.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 2 | no |
| api-ms-win-core-sysinfo-l1-2-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 1 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-profile-l1-1-0.dll | 2 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 4 | no |
| api-ms-win-security-base-l1-1-0.dll | 1 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 1 | no |
| api-ms-win-core-memory-l1-1-0.dll | 5 | no |
| api-ms-win-crt-string-l1-1-0.dll | 3 | no |
| api-ms-win-crt-math-l1-1-0.dll | 2 | no |

## Exports

- LM_CloseSurfaceHandle @1 rva 0x10190
- LM_CloseTokenHandle @2 rva 0x101a0
- LM_CreateCompositionBuffer @3 rva 0x102f0
- LM_CreateTokenHandle @4 rva 0x10360
- LM_GetFrameSurfaceUpdates @5 rva 0x10590
- LM_GetSurfaceInfo @6 rva 0x105a0
- LM_OpenCompositionBuffer @7 rva 0x105c0
- LM_PresentCompositionBuffers @8 rva 0x10790
- LM_TokenManagerDeleteAllTokens @9 rva 0x107d0
- LM_TokenManagerOpenSectionAndEvents @10 rva 0x10840
- LM_TokenManagerThread @11 rva 0x10950
- LM_ValidateSurfaceHandle @12 rva 0x10960
- LegacyMarshalerBeginFrame @13 rva 0x80d0
- LegacyMarshalerCloseCompositionInputSink @14 rva 0x8640
- LegacyMarshalerCloseSectionHandle @15 rva 0xb280
- LegacyMarshalerCommitChannel @16 rva 0x80e0
- LegacyMarshalerConfirmFrame @17 rva 0x8100
- LegacyMarshalerCreateAndBindSharedSection @18 rva 0x8110
- LegacyMarshalerCreateChannel @19 rva 0x8120
- LegacyMarshalerCreateCompositionInputSink @20 rva 0x87e0
- LegacyMarshalerCreateConnection @21 rva 0x8130
- LegacyMarshalerCreateImplicitCompositionInputSink @22 rva 0x8870
- LegacyMarshalerDestroyChannel @23 rva 0x8150
- LegacyMarshalerDestroyConnection @24 rva 0x8160
- LegacyMarshalerDuplicateCompositionInputSink @25 rva 0x8900
- LegacyMarshalerGetBatchId @26 rva 0x8170
- LegacyMarshalerGetConnectionBatch @27 rva 0x8180
- LegacyMarshalerGetDeletedResources @28 rva 0x8190
- LegacyMarshalerGetFrameStatistics @29 rva 0x81a0
- LegacyMarshalerInitialize @30 rva 0x8220
- LegacyMarshalerMapViewOfSection @31 rva 0xb2b0
- LegacyMarshalerProcessChannelBatchBuffer @32 rva 0x8370
- LegacyMarshalerQueryCompositionInputIsImplicit @33 rva 0x89f0
- LegacyMarshalerQueryCompositionInputQueueAndTransform @34 rva 0x8ae0
- LegacyMarshalerQueryCompositionInputSink @35 rva 0x8d20
- LegacyMarshalerQueryCompositionInputSinkLuid @36 rva 0x8ea0
- LegacyMarshalerQueryCompositionInputSinkViewId @37 rva 0x8f90
- LegacyMarshalerReleaseAllResources @38 rva 0x8380
- LegacyMarshalerSetChannelCommitCompletionEvent @39 rva 0x8390
- LegacyMarshalerSetChannelConnectionId @40 rva 0x8410
- LegacyMarshalerSynchronize @41 rva 0x84b0
- LegacyMarshalerUpdateInputSinkTransforms @42 rva 0x9070
- LegacyMarshalerWaitForChannel @43 rva 0x84c0
- __imp_MmHighestUserAddress @44 rva 0x65430

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
