# zlib1.dll

## Identity

- path: `./Minecraft26.63GDK/zlib1.dll`
- size: 128488 bytes
- sha256: `93e9243a44c29200eeacaf9658efe2558581770e4b11ca4b500e18e424a6e3b5`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x241b90000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1772701644
- TLS: true
- TLS callbacks: 0x10010, 0xfff0
- x64 exception-directory functions: 227
- relocation blocks (approx): 17

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x16290 | 0x400 | 0x16400 | XR |
| .data | 0x18000 | 0xe0 | 0x16800 | 0x200 | RW |
| .rdata | 0x19000 | 0x5460 | 0x16a00 | 0x5600 | R |
| .pdata | 0x1f000 | 0xaa4 | 0x1c000 | 0xc00 | R |
| .xdata | 0x20000 | 0x998 | 0x1cc00 | 0xa00 | R |
| .bss | 0x21000 | 0xb30 | 0x0 | 0x0 | RW |
| .edata | 0x22000 | 0xa05 | 0x1d600 | 0xc00 | R |
| .idata | 0x23000 | 0x724 | 0x1e200 | 0x800 | R |
| .tls | 0x24000 | 0x10 | 0x1ea00 | 0x200 | RW |
| .reloc | 0x25000 | 0xac | 0x1ec00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 18 | no |
| msvcrt.dll | 32 | no |

## Exports

- _dist_code @1 rva 0x1c660
- _length_code @2 rva 0x1c560
- _tr_align @3 rva 0xc7f0
- _tr_flush_bits @4 rva 0xc760
- _tr_flush_block @5 rva 0xc950
- _tr_init @6 rva 0xc500
- _tr_stored_block @7 rva 0xc650
- _tr_tally @8 rva 0xcfd0
- adler32 @9 rva 0x1740
- adler32_combine @10 rva 0x1750
- adler32_combine64 @11 rva 0x1820
- adler32_z @12 rva 0x1360
- compress @13 rva 0xd310
- compress2 @14 rva 0xd290
- compress2_z @15 rva 0xd130
- compressBound @16 rva 0xd3a0
- compressBound_z @17 rva 0xd370
- compress_z @18 rva 0xd2f0
- crc32 @19 rva 0x1d70
- crc32_combine @20 rva 0x20b0
- crc32_combine64 @21 rva 0x1f70
- crc32_combine_gen @22 rva 0x1e50
- crc32_combine_gen64 @23 rva 0x1d80
- crc32_combine_op @24 rva 0x1f10
- crc32_z @25 rva 0x1910
- deflate @26 rva 0x4580
- deflateBound @27 rva 0x4560
- deflateBound_z @28 rva 0x4340
- deflateCopy @29 rva 0x5d20
- deflateEnd @30 rva 0x58e0
- deflateGetDictionary @31 rva 0x3e60
- deflateInit2_ @32 rva 0x59a0
- deflateInit_ @33 rva 0x5ce0
- deflateParams @34 rva 0x56d0
- deflatePending @35 rva 0x4120
- deflatePrime @36 rva 0x4200
- deflateReset @37 rva 0x3fe0
- deflateResetKeep @38 rva 0x3f10
- deflateSetDictionary @39 rva 0x3c10
- deflateSetHeader @40 rva 0x40d0
- deflateTune @41 rva 0x42e0
- deflateUsed @42 rva 0x4180
- deflate_copyright @43 rva 0x1b520
- get_crc_table @44 rva 0x1900
- gz_error @45 rva 0xe0e0
- gz_intmax @46 rva 0xe1f0
- gzbuffer @47 rva 0xdb50
- gzclearerr @48 rva 0xe050
- gzclose @49 rva 0xd670
- gzclose_r @50 rva 0xf080
- gzclose_w @51 rva 0xfe30
- gzdirect @52 rva 0xf030
- gzdopen @53 rva 0xdad0
- gzeof @54 rva 0xdfd0
- gzerror @55 rva 0xdff0
- gzflush @56 rva 0xfcd0
- gzfread @57 rva 0xeb90
- gzfwrite @58 rva 0xf8a0
- gzgetc @59 rva 0xec50
- gzgetc_ @60 rva 0xed10
- gzgets @61 rva 0xeec0
- gzoffset @62 rva 0xdf60
- gzoffset64 @63 rva 0xdf00
- gzopen @64 rva 0xdab0
- gzopen64 @65 rva 0xdac0
- gzopen_w @66 rva 0xdb40
- gzprintf @67 rva 0xfc80
- gzputc @68 rva 0xf950
- gzputs @69 rva 0xfa60
- gzread @70 rva 0xeae0
- gzrewind @71 rva 0xdb90
- gzseek @72 rva 0xde60
- gzseek64 @73 rva 0xdc70
- gzsetparams @74 rva 0xfd50
- gztell @75 rva 0xdec0
- gztell64 @76 rva 0xde80
- gzungetc @77 rva 0xed20
- gzvprintf @78 rva 0xfaf0
- gzwrite @79 rva 0xf810
- inflate @80 rva 0x7f90
- inflateBack @81 rva 0x60c0
- inflateBackEnd @82 rva 0x73e0
- inflateBackInit_ @83 rva 0x5fc0
- inflateCodesUsed @84 rva 0xa930
- inflateCopy @85 rva 0xa530
- inflateEnd @86 rva 0x9f40
- inflateGetDictionary @87 rva 0x9fa0
- inflateGetHeader @88 rva 0xa120
- inflateInit2_ @89 rva 0x7dc0
- inflateInit_ @90 rva 0x7ee0
- inflateMark @91 rva 0xa8b0
- inflatePrime @92 rva 0x7ef0
- inflateReset @93 rva 0x7c80
- inflateReset2 @94 rva 0x7ce0
- inflateResetKeep @95 rva 0x7bc0
- inflateSetDictionary @96 rva 0xa080
- inflateSync @97 rva 0xa190
- inflateSyncPoint @98 rva 0xa4d0
- inflateUndermine @99 rva 0xa7e0
- inflateValidate @100 rva 0xa840
- inflate_copyright @101 rva 0x1c3c0
- inflate_fast @102 rva 0x7440
- inflate_fixed @103 rva 0xafb0
- inflate_table @104 rva 0xa9c0
- uncompress @105 rva 0xd610
- uncompress2 @106 rva 0xd560
- uncompress2_z @107 rva 0xd3d0
- uncompress_z @108 rva 0xd5d0
- zError @109 rva 0xd0e0
- z_errmsg @110 rva 0x1cf60
- zcalloc @111 rva 0xd110
- zcfree @112 rva 0xd120
- zlibCompileFlags @113 rva 0xd0d0
- zlibVersion @114 rva 0xd0c0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
