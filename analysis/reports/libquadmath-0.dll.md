# libquadmath-0.dll

## Identity

- path: `./Minecraft26.63GDK/libquadmath-0.dll`
- size: 416687 bytes
- sha256: `3408cb0853bef06dcf106148f9bbaed3db904efe19490d4322aba74112059d5e`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x1dbc10000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1779041058
- TLS: true
- TLS callbacks: 0x48460, 0x48440
- x64 exception-directory functions: 189
- relocation blocks (approx): 10

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x497d0 | 0x400 | 0x49800 | XR |
| .data | 0x4b000 | 0x90 | 0x49c00 | 0x200 | RW |
| .rdata | 0x4c000 | 0x180b0 | 0x49e00 | 0x18200 | R |
| .pdata | 0x65000 | 0x8dc | 0x62000 | 0xa00 | R |
| .xdata | 0x66000 | 0xd28 | 0x62a00 | 0xe00 | R |
| .bss | 0x67000 | 0x140 | 0x0 | 0x0 | RW |
| .edata | 0x68000 | 0xab4 | 0x63800 | 0xc00 | R |
| .idata | 0x69000 | 0x8c8 | 0x64400 | 0xa00 | R |
| .tls | 0x6a000 | 0x10 | 0x64e00 | 0x200 | RW |
| .reloc | 0x6b000 | 0x64 | 0x65000 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libgcc_s_seh-1.dll | 18 | no |
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 29 | no |

## Exports

- __quadmath_do_pad @1 rva 0x44b80
- __quadmath_fpioconst_pow10 @2 rva 0x5e500
- __quadmath_gamma_productq @3 rva 0x303e0
- __quadmath_gammaq_r @4 rva 0x27e40
- __quadmath_kernel_casinhq @5 rva 0x30670
- __quadmath_kernel_cosq @6 rva 0x1da50
- __quadmath_kernel_sincosq @7 rva 0x1ad90
- __quadmath_kernel_sinq @8 rva 0x1ffd0
- __quadmath_kernel_tanq @9 rva 0x2f780
- __quadmath_lgamma_negq @10 rva 0x2d660
- __quadmath_lgamma_productq @11 rva 0x2efc0
- __quadmath_lgammaq_r @12 rva 0x1ace0
- __quadmath_mpn_add_n @13 rva 0x3f900
- __quadmath_mpn_addmul_1 @14 rva 0x3f890
- __quadmath_mpn_cmp @15 rva 0x3f980
- __quadmath_mpn_construct_float128 @16 rva 0x482e0
- __quadmath_mpn_divrem @17 rva 0x3f9e0
- __quadmath_mpn_extract_flt128 @18 rva 0x3fec0
- __quadmath_mpn_impn_mul_n @19 rva 0x40280
- __quadmath_mpn_impn_mul_n_basecase @20 rva 0x40160
- __quadmath_mpn_lshift @21 rva 0x40000
- __quadmath_mpn_mul @22 rva 0x406a0
- __quadmath_mpn_mul_1 @23 rva 0x40100
- __quadmath_mpn_rshift @24 rva 0x454c0
- __quadmath_mpn_sub_n @25 rva 0x455c0
- __quadmath_mpn_submul_1 @26 rva 0x45540
- __quadmath_printf_fp @27 rva 0x42450
- __quadmath_printf_fphex @28 rva 0x409c0
- __quadmath_rem_pio2q @29 rva 0x50c0
- __quadmath_tens @30 rva 0x5e680
- __quadmath_tens_in_limb @31 rva 0x61f80
- __quadmath_x2y2m1q @32 rva 0x1400
- __sincosq_table @33 rva 0x51740
- acoshq @34 rva 0x1740
- acosq @35 rva 0x2320
- asinhq @36 rva 0x6080
- asinq @37 rva 0x7520
- atan2q @38 rva 0x9130
- atanhq @39 rva 0x97e0
- atanq @40 rva 0xa090
- cabsq @41 rva 0x16b50
- cacoshq @42 rva 0x32df0
- cacosq @43 rva 0x33440
- cargq @44 rva 0x16c30
- casinhq @45 rva 0x337d0
- casinq @46 rva 0x33e30
- catanhq @47 rva 0x34060
- catanq @48 rva 0x35570
- cbrtq @49 rva 0xfa30
- ccoshq @50 rva 0x38730
- ccosq @51 rva 0x16f40
- ceilq @52 rva 0x15400
- cexpiq @53 rva 0x16bc0
- cexpq @54 rva 0x392b0
- cimagq @55 rva 0x368d0
- clog10q @56 rva 0x39c00
- clogq @57 rva 0x3aba0
- conjq @58 rva 0x368e0
- copysignq @59 rva 0x17330
- coshq @60 rva 0x1bec0
- cosq @61 rva 0x1cc40
- cpowq @62 rva 0x16ca0
- cprojq @63 rva 0x36900
- crealq @64 rva 0x369f0
- csinhq @65 rva 0x3c690
- csinq @66 rva 0x3bb00
- csqrtq @67 rva 0x3d2d0
- ctanhq @68 rva 0x3f080
- ctanq @69 rva 0x3e860
- erfcq @70 rva 0x20cb0
- erfq @71 rva 0x22ef0
- exp2q @72 rva 0x2d380
- expm1q @73 rva 0x250e0
- expq @74 rva 0x26390
- fabsq @75 rva 0x27260
- fdimq @76 rva 0x36a00
- finiteq @77 rva 0x28850
- floorq @78 rva 0x28d10
- fmaq @79 rva 0x2b890
- fmaxq @80 rva 0x36b00
- fminq @81 rva 0x36c10
- fmodq @82 rva 0x1c00
- frexpq @83 rva 0x4f50
- hypotq @84 rva 0x6600
- ilogbq @85 rva 0x36d20
- isinfq @86 rva 0x9640
- isnanq @87 rva 0x9da0
- issignalingq @88 rva 0x2d610
- j0q @89 rva 0xcef0
- j1q @90 rva 0x12850
- jnq @91 rva 0x15570
- ldexpq @92 rva 0x16fc0
- lgammaq @93 rva 0x1ac20
- llrintq @94 rva 0x36e20
- llroundq @95 rva 0x1c3b0
- log10q @96 rva 0x1ce40
- log1pq @97 rva 0x1e600
- log2q @98 rva 0x370e0
- logbq @99 rva 0x2d230
- logq @100 rva 0x23640
- lrintq @101 rva 0x37910
- lroundq @102 rva 0x25df0
- modfq @103 rva 0x26ef0
- nanq @104 rva 0x272a0
- nearbyintq @105 rva 0x37b80
- nextafterq @106 rva 0x28870
- powq @107 rva 0x28e90
- quadmath_snprintf @108 rva 0x45110
- remainderq @109 rva 0x6f80
- remquoq @110 rva 0x37de0
- rintq @111 rva 0x8ff0
- roundq @112 rva 0x9690
- scalblnq @113 rva 0x9de0
- scalbnq @114 rva 0xf780
- signbitq @115 rva 0x153f0
- sincosq @116 rva 0x17100
- sinhq @117 rva 0x1c560
- sinq @118 rva 0x1d850
- sqrtq @119 rva 0x24320
- strtoflt128 @120 rva 0x45f90
- tanhq @121 rva 0x25f30
- tanq @122 rva 0x270e0
- tgammaq @123 rva 0x287e0
- truncq @124 rva 0x28c00
- y0q @125 rva 0xd000
- y1q @126 rva 0x12960
- ynq @127 rva 0x163f0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
