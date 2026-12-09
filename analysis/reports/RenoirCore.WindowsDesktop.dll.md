# RenoirCore.WindowsDesktop.dll

## Identity

- path: `./Minecraft26.63GDK/RenoirCore.WindowsDesktop.dll`
- size: 2069464 bytes
- sha256: `97954352dcbcab17cd503149c2832b49df3bf55b828edb8ac78b1bc41eff68a0`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0xbd9bc
- alignment: section 0x1000, file 0x200
- timestamp: 1782842911
- TLS: true
- TLS callbacks: 0xbd188
- x64 exception-directory functions: 5769
- relocation blocks (approx): 369

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x17e2dd | 0x400 | 0x17e400 | XR |
| .rdata | 0x180000 | 0x65758 | 0x17e800 | 0x65800 | R |
| .data | 0x1e6000 | 0x4ff4 | 0x1e4000 | 0x1400 | RW |
| .pdata | 0x1eb000 | 0x10e6c | 0x1e5400 | 0x11000 | R |
| .rsrc | 0x1fc000 | 0x1e0 | 0x1f6400 | 0x200 | R |
| .reloc | 0x1fd000 | 0xe70 | 0x1f6600 | 0x1000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| MSVCP140.dll | 66 | no |
| VCRUNTIME140.dll | 16 | no |
| VCRUNTIME140_1.dll | 1 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 14 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 2 | no |
| api-ms-win-crt-string-l1-1-0.dll | 5 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |
| api-ms-win-crt-math-l1-1-0.dll | 18 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 10 | no |
| api-ms-win-crt-time-l1-1-0.dll | 1 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 2 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 1 | no |
| api-ms-win-crt-environment-l1-1-0.dll | 1 | no |
| KERNEL32.dll | 19 | no |

Notable imported symbols:

- `fmodf`

## Exports

- ??0IAllocator@renoir@@QEAA@AEBV01@@Z @1 rva 0x67f74
- ??0IAllocator@renoir@@QEAA@XZ @2 rva 0x67f74
- ??0IFileManipulator@renoir@@QEAA@AEBV01@@Z @3 rva 0x67f58
- ??0IFileManipulator@renoir@@QEAA@XZ @4 rva 0x67f58
- ??0ILogHandler@Logging@renoir@@QEAA@AEBV012@@Z @5 rva 0x67e58
- ??0ILogHandler@Logging@renoir@@QEAA@XZ @6 rva 0x67e58
- ??0IPerformanceHandler@Profile@renoir@@QEAA@AEBV012@@Z @7 rva 0x67f3c
- ??0IPerformanceHandler@Profile@renoir@@QEAA@XZ @8 rva 0x67f3c
- ??0IProfileMarkersTracer@renoir@@QEAA@AEBV01@@Z @9 rva 0x67f20
- ??0IProfileMarkersTracer@renoir@@QEAA@XZ @10 rva 0x67f20
- ??0IStreamReader@renoir@@QEAA@AEBV01@@Z @11 rva 0x3bdac
- ??0IStreamReader@renoir@@QEAA@XZ @12 rva 0x3bdac
- ??0ITracer@renoir@@QEAA@AEBV01@@Z @13 rva 0x67f04
- ??0ITracer@renoir@@QEAA@XZ @14 rva 0x67f04
- ??1IAllocator@renoir@@UEAA@XZ @15 rva 0x67f84
- ??1IFileManipulator@renoir@@UEAA@XZ @16 rva 0x67f68
- ??1ILogHandler@Logging@renoir@@UEAA@XZ @17 rva 0x67e68
- ??1IPerformanceHandler@Profile@renoir@@UEAA@XZ @18 rva 0x67f4c
- ??1IProfileMarkersTracer@renoir@@UEAA@XZ @19 rva 0x67f30
- ??1IStreamReader@renoir@@UEAA@XZ @20 rva 0x3bda0
- ??1ITracer@renoir@@UEAA@XZ @21 rva 0x67f14
- ??4IAllocator@renoir@@QEAAAEAV01@AEBV01@@Z @22 rva 0x67fb0
- ??4IFileManipulator@renoir@@QEAAAEAV01@AEBV01@@Z @23 rva 0x67fb0
- ??4ILogHandler@Logging@renoir@@QEAAAEAV012@AEBV012@@Z @24 rva 0x67fb0
- ??4IPerformanceHandler@Profile@renoir@@QEAAAEAV012@AEBV012@@Z @25 rva 0x67fb0
- ??4IProfileMarkersTracer@renoir@@QEAAAEAV01@AEBV01@@Z @26 rva 0x67fb0
- ??4IStreamReader@renoir@@QEAAAEAV01@AEBV01@@Z @27 rva 0x67fb0
- ??4ITracer@renoir@@QEAAAEAV01@AEBV01@@Z @28 rva 0x67fb0
- ??_7IAllocator@renoir@@6B@ @29 rva 0x1826e0
- ??_7IFileManipulator@renoir@@6B@ @30 rva 0x1826b8
- ??_7ILogHandler@Logging@renoir@@6B@ @31 rva 0x182600
- ??_7IPerformanceHandler@Profile@renoir@@6B@ @32 rva 0x1826a0
- ??_7IProfileMarkersTracer@renoir@@6B@ @33 rva 0x182648
- ??_7IStreamReader@renoir@@6B@ @34 rva 0x181078
- ??_7ITracer@renoir@@6B@ @35 rva 0x182620
- ?BuildStatsDrawCommands@renoir@@YAXPEAUStatPrintData@1@IPEAVCommandBuffer@1@I@Z @36 rva 0x154f8c
- ?Create@Path@renoir@@SAPEAV12@XZ @37 rva 0x3c688
- ?CreateBuffer@Library@renoir@@SAPEAVCommandBuffer@2@_K0W4InitOptions@32@@Z @38 rva 0x148b70
- ?CreateBufferForImage@Library@renoir@@SAPEAVCommandBuffer@2@UImage@2@_K1W4InitOptions@32@@Z @39 rva 0x58ad4
- ?CreateBufferForSurface@Library@renoir@@SAPEAVCommandBuffer@2@USurface@2@_K1W4InitOptions@32@@Z @40 rva 0x148be4
- ?DecodeImageMemory@Library@renoir@@SA?AW4ImageDecodeResult@2@PEBXIII_NAEAUImageInfo@2@AEAI3PEAUFrameResult@2@W4PixelFormat@2@@Z @41 rva 0x2bf58
- ?EnableDebugNames@Library@renoir@@SAX_N@Z @42 rva 0x67f90
- ?EncodeRGBAImageMemoryToJPEG@Library@renoir@@SA?AUImageEncodedResult@2@PEBXIIH@Z @43 rva 0x145dd0
- ?EncodeRGBAImageMemoryToPNG@Library@renoir@@SA?AUImageEncodedResult@2@PEBXII@Z @44 rva 0x145f78
- ?FreeDecodedImage@Library@renoir@@SAXPEAX@Z @45 rva 0x49a88
- ?FreeEncodedImage@Library@renoir@@SAXPEAX@Z @46 rva 0x49a88
- ?GetImageInfo@Library@renoir@@SA?AW4ImageDecodeResult@2@PEBXIAEAUImageInfo@2@@Z @47 rva 0x134500
- ?GetImageName@Library@renoir@@SA?AUImage@2@XZ @48 rva 0x63884
- ?GetSurfaceName@Library@renoir@@SA?AUSurface@2@XZ @49 rva 0x63884
- ?Initialize@IRenderingLibrary@renoir@@SAPEAV12@AEBURenderingLibraryParams@2@@Z @50 rva 0x3964c

## Portability

- category: **B** (Reimplementable)
- rationale: no known direct Linux equivalent; candidate for Rust reconstruction
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
