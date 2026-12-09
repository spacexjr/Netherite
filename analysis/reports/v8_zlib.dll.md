# v8_zlib.dll

## Identity

- path: `./Minecraft26.63GDK/v8_zlib.dll`
- size: 155096 bytes
- sha256: `734240ab600ac8b1ff3684f3139b9cf200f7c47b04a1da21a7e85a9d585f8cbc`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1070
- alignment: section 0x1000, file 0x200
- timestamp: 1742556375
- TLS: false
- x64 exception-directory functions: 241
- relocation blocks (approx): 11

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x18844 | 0x400 | 0x18a00 | XR |
| .rdata | 0x1a000 | 0x8794 | 0x18e00 | 0x8800 | R |
| .data | 0x23000 | 0x8d1 | 0x21600 | 0x200 | RW |
| .pdata | 0x24000 | 0xd98 | 0x21800 | 0xe00 | R |
| .idata | 0x25000 | 0xde7 | 0x22600 | 0xe00 | R |
| .gfids | 0x26000 | 0x510 | 0x23400 | 0x600 | R |
| .00cfg | 0x27000 | 0x151 | 0x23a00 | 0x200 | R |
| .reloc | 0x28000 | 0x296 | 0x23c00 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 18 | no |
| VCRUNTIME140.dll | 7 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 7 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 2 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 1 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 14 | no |

## Exports

- Cr_z_adler32 @1 rva 0x1150
- Cr_z_adler32_combine @2 rva 0x1460
- Cr_z_adler32_z @3 rva 0x1520
- Cr_z_compress @4 rva 0x1430
- Cr_z_compress2 @5 rva 0x13b0
- Cr_z_compressBound @6 rva 0x1100
- Cr_z_crc32 @7 rva 0x1960
- Cr_z_crc32_combine @8 rva 0x1480
- Cr_z_crc32_z @9 rva 0x1b10
- Cr_z_deflate @10 rva 0x1b60
- Cr_z_deflateBound @11 rva 0x13c0
- Cr_z_deflateCopy @12 rva 0x16e0
- Cr_z_deflateEnd @13 rva 0x14f0
- Cr_z_deflateGetDictionary @14 rva 0x1030
- Cr_z_deflateInit2_ @15 rva 0x16f0
- Cr_z_deflateInit_ @16 rva 0x1610
- Cr_z_deflateParams @17 rva 0x1020
- Cr_z_deflatePending @18 rva 0x11d0
- Cr_z_deflatePrime @19 rva 0x1970
- Cr_z_deflateReset @20 rva 0x1a80
- Cr_z_deflateResetKeep @21 rva 0x14d0
- Cr_z_deflateSetDictionary @22 rva 0x1860
- Cr_z_deflateSetHeader @23 rva 0x1320
- Cr_z_deflateTune @24 rva 0x1ae0
- Cr_z_get_crc_table @25 rva 0x1580
- Cr_z_gzbuffer @26 rva 0x1710
- Cr_z_gzclearerr @27 rva 0x1790
- Cr_z_gzclose @28 rva 0x1180
- Cr_z_gzclose_r @29 rva 0x1560
- Cr_z_gzclose_w @30 rva 0x1170
- Cr_z_gzdirect @31 rva 0x12e0
- Cr_z_gzdopen @32 rva 0x1110
- Cr_z_gzeof @33 rva 0x14a0
- Cr_z_gzerror @34 rva 0x1060
- Cr_z_gzflush @35 rva 0x15d0
- Cr_z_gzfread @36 rva 0x1ba0
- Cr_z_gzfwrite @37 rva 0x1620
- Cr_z_gzgetc @38 rva 0x1360
- Cr_z_gzgetc_ @39 rva 0x1840
- Cr_z_gzgets @40 rva 0x1b00
- Cr_z_gzoffset @41 rva 0x1540
- Cr_z_gzoffset64 @42 rva 0x1bb0
- Cr_z_gzopen @43 rva 0x18d0
- Cr_z_gzopen64 @44 rva 0x1370
- Cr_z_gzopen_w @45 rva 0x1420
- Cr_z_gzprintf @46 rva 0x10b0
- Cr_z_gzputc @47 rva 0x19d0
- Cr_z_gzputs @48 rva 0x17e0
- Cr_z_gzread @49 rva 0x17b0
- Cr_z_gzrewind @50 rva 0x11b0
- Cr_z_gzseek @51 rva 0x1410
- Cr_z_gzseek64 @52 rva 0x1910
- Cr_z_gzsetparams @53 rva 0x1a60
- Cr_z_gztell @54 rva 0x19b0
- Cr_z_gztell64 @55 rva 0x12f0
- Cr_z_gzungetc @56 rva 0x1af0
- Cr_z_gzvprintf @57 rva 0x10e0
- Cr_z_gzwrite @58 rva 0x10f0
- Cr_z_inflate @59 rva 0x1230
- Cr_z_inflateBack @60 rva 0x1350
- Cr_z_inflateBackEnd @61 rva 0x1390
- Cr_z_inflateBackInit_ @62 rva 0x1a30
- Cr_z_inflateCodesUsed @63 rva 0x17f0
- Cr_z_inflateCopy @64 rva 0x1140
- Cr_z_inflateEnd @65 rva 0x15a0
- Cr_z_inflateGetDictionary @66 rva 0x1650
- Cr_z_inflateGetHeader @67 rva 0x1270
- Cr_z_inflateInit2_ @68 rva 0x10d0
- Cr_z_inflateInit_ @69 rva 0x1200
- Cr_z_inflateMark @70 rva 0x11f0
- Cr_z_inflatePrime @71 rva 0x13d0
- Cr_z_inflateReset @72 rva 0x1a40
- Cr_z_inflateReset2 @73 rva 0x11e0
- Cr_z_inflateResetKeep @74 rva 0x16b0
- Cr_z_inflateSetDictionary @75 rva 0x1400
- Cr_z_inflateSync @76 rva 0x1510
- Cr_z_inflateSyncPoint @77 rva 0x1aa0
- Cr_z_inflateUndermine @78 rva 0x1a10
- Cr_z_inflateValidate @79 rva 0x13f0
- Cr_z_uncompress @80 rva 0x1a50
- Cr_z_uncompress2 @81 rva 0x12d0
- Cr_z_zError @82 rva 0x1c00
- Cr_z_zlibCompileFlags @83 rva 0x11a0
- Cr_z_zlibVersion @84 rva 0x1ad0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 20

## Status

- analysis: parsed
- implementation: not started
- validation: none
