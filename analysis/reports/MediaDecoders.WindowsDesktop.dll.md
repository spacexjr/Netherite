# MediaDecoders.WindowsDesktop.dll

## Identity

- path: `./Minecraft26.63GDK/MediaDecoders.WindowsDesktop.dll`
- size: 997840 bytes
- sha256: `fe86b2131e5f913185e425404fb4a45d5e6a6d52990d8963a5e7a03bf9fa11b7`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0xbfbec
- alignment: section 0x1000, file 0x200
- timestamp: 1782843692
- TLS: false
- x64 exception-directory functions: 1882
- relocation blocks (approx): 250

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xbfb5c | 0x400 | 0xbfc00 | XR |
| .rdata | 0xc1000 | 0x2a3a4 | 0xc0000 | 0x2a400 | R |
| .data | 0xec000 | 0x10f8 | 0xea400 | 0x600 | RW |
| .pdata | 0xee000 | 0x5838 | 0xeaa00 | 0x5a00 | R |
| .rodata | 0xf4000 | 0xb00 | 0xf0400 | 0xc00 | R |
| .rsrc | 0xf5000 | 0x1e0 | 0xf1000 | 0x200 | R |
| .reloc | 0xf6000 | 0x9c8 | 0xf1200 | 0xa00 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 31 | no |
| MSVCP140.dll | 1 | no |
| VCRUNTIME140_1.dll | 1 | no |
| VCRUNTIME140.dll | 11 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 12 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 2 | no |
| api-ms-win-crt-math-l1-1-0.dll | 11 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 1 | no |

## Exports

- ??0IDecoder@media@cohtml@@QEAA@AEBV012@@Z @1 rva 0x192f0
- ??0IDecoder@media@cohtml@@QEAA@XZ @2 rva 0x192f0
- ??0IDecoderCallbacks@media@cohtml@@QEAA@AEBV012@@Z @3 rva 0x193b0
- ??0IDecoderCallbacks@media@cohtml@@QEAA@XZ @4 rva 0x193b0
- ??0IDemuxer@media@cohtml@@QEAA@AEBV012@@Z @5 rva 0x19cc0
- ??0IDemuxer@media@cohtml@@QEAA@XZ @6 rva 0x19cc0
- ??0IDemuxerPlaybackCallbacks@media@cohtml@@QEAA@AEBV012@@Z @7 rva 0x19d70
- ??0IDemuxerPlaybackCallbacks@media@cohtml@@QEAA@XZ @8 rva 0x19d70
- ??0IDemuxerSeekCallbacks@media@cohtml@@QEAA@AEBV012@@Z @9 rva 0x19e20
- ??0IDemuxerSeekCallbacks@media@cohtml@@QEAA@XZ @10 rva 0x19e20
- ??1IDecoder@media@cohtml@@UEAA@XZ @11 rva 0x192e0
- ??1IDecoderCallbacks@media@cohtml@@UEAA@XZ @12 rva 0x193a0
- ??1IDemuxer@media@cohtml@@UEAA@XZ @13 rva 0x19cb0
- ??1IDemuxerPlaybackCallbacks@media@cohtml@@UEAA@XZ @14 rva 0x19d60
- ??1IDemuxerSeekCallbacks@media@cohtml@@UEAA@XZ @15 rva 0x19e10
- ??4IDecoder@media@cohtml@@QEAAAEAV012@AEBV012@@Z @16 rva 0x19300
- ??4IDecoderCallbacks@media@cohtml@@QEAAAEAV012@AEBV012@@Z @17 rva 0x19300
- ??4IDemuxer@media@cohtml@@QEAAAEAV012@AEBV012@@Z @18 rva 0x19300
- ??4IDemuxerPlaybackCallbacks@media@cohtml@@QEAAAEAV012@AEBV012@@Z @19 rva 0x19300
- ??4IDemuxerSeekCallbacks@media@cohtml@@QEAAAEAV012@AEBV012@@Z @20 rva 0x19300
- ??_7IDecoder@media@cohtml@@6B@ @21 rva 0xc17e0
- ??_7IDecoderCallbacks@media@cohtml@@6B@ @22 rva 0xc1818
- ??_7IDemuxer@media@cohtml@@6B@ @23 rva 0xc19f0
- ??_7IDemuxerPlaybackCallbacks@media@cohtml@@6B@ @24 rva 0xc19c0
- ??_7IDemuxerSeekCallbacks@media@cohtml@@6B@ @25 rva 0xc1a30
- CreateH264Decoder @26 rva 0x1a100
- CreateMP3Decoder @27 rva 0x1a170
- CreateMP4Demuxer @28 rva 0x19ee0
- CreateVPXDecoder @29 rva 0x19f90
- CreateVorbisDecoder @30 rva 0x1a090
- CreateWebMDemuxer @31 rva 0x19ec0
- InitializeAllocatorAndLogger @32 rva 0x1a1e0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
