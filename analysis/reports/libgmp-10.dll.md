# libgmp-10.dll

## Identity

- path: `./Minecraft26.63GDK/libgmp-10.dll`
- size: 679747 bytes
- sha256: `37248cda33845e7c5c35a574e57da762dd0a8268f0270d179f30a33746809681`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2599e0000
- entry point RVA: 0x1330
- alignment: section 0x1000, file 0x200
- timestamp: 1694763678
- TLS: true
- TLS callbacks: 0x75d30, 0x75d00
- x64 exception-directory functions: 761
- relocation blocks (approx): 90

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x82ce0 | 0x400 | 0x82e00 | XR |
| .data | 0x84000 | 0x490 | 0x83200 | 0x600 | RW |
| .rdata | 0x85000 | 0x15330 | 0x83800 | 0x15400 | R |
| .pdata | 0x9b000 | 0x23ac | 0x98c00 | 0x2400 | R |
| .xdata | 0x9e000 | 0x2d28 | 0x9b000 | 0x2e00 | R |
| .bss | 0xa1000 | 0xba0 | 0x0 | 0x0 | RW |
| .edata | 0xa2000 | 0x6509 | 0x9de00 | 0x6600 | R |
| .idata | 0xa9000 | 0x874 | 0xa4400 | 0xa00 | RW |
| .CRT | 0xaa000 | 0x58 | 0xa4e00 | 0x200 | RW |
| .tls | 0xab000 | 0x10 | 0xa5000 | 0x200 | RW |
| .reloc | 0xac000 | 0x38c | 0xa5200 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 18 | no |
| msvcrt.dll | 43 | no |

## Exports

- __gmp_0 @1 rva 0x850a0
- __gmp_allocate_func @2 rva 0x84020
- __gmp_asprintf @3 rva 0x71c20
- __gmp_asprintf_final @4 rva 0x71d30
- __gmp_asprintf_funs @5 rva 0x91620
- __gmp_asprintf_memory @6 rva 0x71c70
- __gmp_asprintf_reps @7 rva 0x71cd0
- __gmp_assert_fail @8 rva 0x1440
- __gmp_assert_header @9 rva 0x13d0
- __gmp_binvert_limb_table @10 rva 0x852a0
- __gmp_bits_per_limb @11 rva 0x850a4
- __gmp_default_allocate @12 rva 0x1650
- __gmp_default_fp_limb_precision @13 rva 0x84080
- __gmp_default_free @14 rva 0x1690
- __gmp_default_reallocate @15 rva 0x16a0
- __gmp_digit_value_tab @16 rva 0x850c0
- __gmp_divide_by_zero @17 rva 0x1500
- __gmp_doprnt @18 rva 0x71d70
- __gmp_doprnt_integer @19 rva 0x72ef0
- __gmp_doprnt_mpf2 @20 rva 0x726b0
- __gmp_doscan @21 rva 0x73970
- __gmp_errno @22 rva 0xa1020
- __gmp_exception @23 rva 0x14d0
- __gmp_extract_double @24 rva 0x1520
- __gmp_fac2cnt_table @25 rva 0x90ec0
- __gmp_fib_table @26 rva 0x85d00
- __gmp_fprintf @27 rva 0x73290
- __gmp_fprintf_funs @28 rva 0x915c0
- __gmp_free_func @29 rva 0x84010
- __gmp_fscanf @30 rva 0x747e0
- __gmp_fscanf_funs @31 rva 0x917e0
- __gmp_get_memory_functions @32 rva 0x16f0
- __gmp_init_primesieve @33 rva 0x1a40
- __gmp_invalid_operation @34 rva 0x15e0
- __gmp_jacobi_table @35 rva 0x89580
- __gmp_junk @36 rva 0xa1030
- __gmp_limbroots_table @37 rva 0x90e80
- __gmp_mt_recalc_buffer @38 rva 0x75390
- __gmp_nextprime @39 rva 0x1780
- __gmp_odd2fac_table @40 rva 0x90f00
- __gmp_oddfac_table @41 rva 0x90fa0
- __gmp_overflow_in_mpz @42 rva 0x1510
- __gmp_primesieve @43 rva 0x1ee0
- __gmp_printf @44 rva 0x732f0
- __gmp_randclear @45 rva 0x74b40
- __gmp_randclear_mt @46 rva 0x75310
- __gmp_randget_mt @47 rva 0x754b0
- __gmp_randinit @48 rva 0x74ad0
- __gmp_randinit_default @49 rva 0x74b50
- __gmp_randinit_lc_2exp @50 rva 0x75210
- __gmp_randinit_lc_2exp_size @51 rva 0x74b70
- __gmp_randinit_mt @52 rva 0x75a90
- __gmp_randinit_mt_noseed @53 rva 0x75780
- __gmp_randinit_set @54 rva 0x74b60
- __gmp_randiset_mt @55 rva 0x75330
- __gmp_rands @56 rva 0xa1060
- __gmp_rands_initialized @57 rva 0xa1080
- __gmp_randseed @58 rva 0x75ab0
- __gmp_randseed_ui @59 rva 0x75ac0
- __gmp_reallocate_func @60 rva 0x84018
- __gmp_scanf @61 rva 0x748a0
- __gmp_set_memory_functions @62 rva 0x1730
- __gmp_snprintf @63 rva 0x73490
- __gmp_snprintf_funs @64 rva 0x915e0
- __gmp_sprintf @65 rva 0x73670
- __gmp_sprintf_funs @66 rva 0x91600
- __gmp_sqrt_of_negative @67 rva 0x14f0
- __gmp_sscanf @68 rva 0x74910
- __gmp_sscanf_funs @69 rva 0x91800
- __gmp_tmp_reentrant_alloc @70 rva 0x2060
- __gmp_tmp_reentrant_free @71 rva 0x20a0
- __gmp_urandomb_ui @72 rva 0x75b20
- __gmp_urandomm_ui @73 rva 0x75b80
- __gmp_vasprintf @74 rva 0x73810
- __gmp_version @75 rva 0x85328
- __gmp_vfprintf @76 rva 0x73890
- __gmp_vfscanf @77 rva 0x74a50
- __gmp_vprintf @78 rva 0x738b0
- __gmp_vscanf @79 rva 0x74a70
- __gmp_vsnprintf @80 rva 0x738f0
- __gmp_vsprintf @81 rva 0x73940
- __gmp_vsscanf @82 rva 0x74aa0
- __gmpf_abs @83 rva 0x6720
- __gmpf_add @84 rva 0x4290
- __gmpf_add_ui @85 rva 0x4700
- __gmpf_ceil @86 rva 0x7030
- __gmpf_clear @87 rva 0x2f80
- __gmpf_clears @88 rva 0x2fa0
- __gmpf_cmp @89 rva 0x6130
- __gmpf_cmp_d @90 rva 0x62c0
- __gmpf_cmp_si @91 rva 0x6420
- __gmpf_cmp_ui @92 rva 0x6390
- __gmpf_cmp_z @93 rva 0x60d0
- __gmpf_div @94 rva 0x5c10
- __gmpf_div_2exp @95 rva 0x65f0
- __gmpf_div_ui @96 rva 0x5f00
- __gmpf_dump @97 rva 0x3970
- __gmpf_eq @98 rva 0x3a20
- __gmpf_fits_sint_p @99 rva 0x7310
- __gmpf_fits_slong_p @100 rva 0x7350
- __gmpf_fits_sshort_p @101 rva 0x7390
- __gmpf_fits_uint_p @102 rva 0x73d0
- __gmpf_fits_ulong_p @103 rva 0x7410
- __gmpf_fits_ushort_p @104 rva 0x7450
- __gmpf_floor @105 rva 0x7040
- __gmpf_get_d @106 rva 0x69a0
- __gmpf_get_d_2exp @107 rva 0x69e0
- __gmpf_get_default_prec @108 rva 0x6b10
- __gmpf_get_prec @109 rva 0x6b30
- __gmpf_get_si @110 rva 0x7480
- __gmpf_get_str @111 rva 0x3180
- __gmpf_get_ui @112 rva 0x74d0
- __gmpf_init @113 rva 0x20d0
- __gmpf_init2 @114 rva 0x2110
- __gmpf_init_set @115 rva 0x2d90
- __gmpf_init_set_d @116 rva 0x2f30
- __gmpf_init_set_si @117 rva 0x2e70
- __gmpf_init_set_str @118 rva 0x2ee0
- __gmpf_init_set_ui @119 rva 0x2e20
- __gmpf_inits @120 rva 0x2150
- __gmpf_inp_str @121 rva 0x3ef0
- __gmpf_integer_p @122 rva 0x7500
- __gmpf_mul @123 rva 0x5840
- __gmpf_mul_2exp @124 rva 0x64c0
- __gmpf_mul_ui @125 rva 0x5ac0
- __gmpf_neg @126 rva 0x6780
- __gmpf_out_str @127 rva 0x4090
- __gmpf_pow_ui @128 rva 0x70d0
- __gmpf_random2 @129 rva 0x3e10
- __gmpf_reldiff @130 rva 0x3ba0
- __gmpf_set @131 rva 0x21b0
- __gmpf_set_d @132 rva 0x2ca0
- __gmpf_set_default_prec @133 rva 0x6a30
- __gmpf_set_prec @134 rva 0x6a50
- __gmpf_set_prec_raw @135 rva 0x6af0
- __gmpf_set_q @136 rva 0x67f0
- __gmpf_set_si @137 rva 0x2230
- __gmpf_set_str @138 rva 0x2280
- __gmpf_set_ui @139 rva 0x2210
- __gmpf_set_z @140 rva 0x2d30
- __gmpf_size @141 rva 0x3a10
- __gmpf_sqrt @142 rva 0x3ca0
- __gmpf_sqrt_ui @143 rva 0x6d40
- __gmpf_sub @144 rva 0x4aa0
- __gmpf_sub_ui @145 rva 0x5740
- __gmpf_swap @146 rva 0x72d0
- __gmpf_trunc @147 rva 0x7050
- __gmpf_ui_div @148 rva 0x6b40
- __gmpf_ui_sub @149 rva 0x57c0
- __gmpf_urandomb @150 rva 0x7220
- __gmpn_add @151 rva 0x3ba30
- __gmpn_add_1 @152 rva 0x3bad0
- __gmpn_add_err1_n @153 rva 0x3bdb0
- __gmpn_add_err2_n @154 rva 0x3be40
- __gmpn_add_err3_n @155 rva 0x3bf30
- __gmpn_add_n @156 rva 0x3b810
- __gmpn_add_n_atom @157 rva 0x33810
- __gmpn_add_n_bd1 @158 rva 0x210f0
- __gmpn_add_n_bt1 @159 rva 0x22ba0
- __gmpn_add_n_core2 @160 rva 0x29c10
- __gmpn_add_n_coreihwl @161 rva 0x303f0
- __gmpn_add_n_coreisbr @162 rva 0x2da20
- __gmpn_add_n_goldmont @163 rva 0x37910
- __gmpn_add_n_init @164 rva 0x3b936
- __gmpn_add_n_pentium4 @165 rva 0x268f0
- __gmpn_add_n_silvermont @166 rva 0x358e0
- __gmpn_add_n_sub_n @167 rva 0x71770
- __gmpn_add_n_x86_64 @168 rva 0x1c6a0
- __gmpn_add_nc_atom @169 rva 0x33886
- __gmpn_add_nc_bd1 @170 rva 0x210c0
- __gmpn_add_nc_bt1 @171 rva 0x22c80
- __gmpn_add_nc_core2 @172 rva 0x29cce
- __gmpn_add_nc_coreihwl @173 rva 0x303c0
- __gmpn_add_nc_coreisbr @174 rva 0x2db70
- __gmpn_add_nc_goldmont @175 rva 0x378e0
- __gmpn_add_nc_pentium4 @176 rva 0x26903
- __gmpn_add_nc_silvermont @177 rva 0x35a30
- __gmpn_add_nc_x86_64 @178 rva 0x1c660
- __gmpn_addlsh1_n @179 rva 0x3b818
- __gmpn_addlsh1_n_atom @180 rva 0x35370
- __gmpn_addlsh1_n_bd1 @181 rva 0x227a0
- __gmpn_addlsh1_n_core2 @182 rva 0x2cc80
- __gmpn_addlsh1_n_coreisbr @183 rva 0x30100
- __gmpn_addlsh1_n_init @184 rva 0x3b93d
- __gmpn_addlsh1_n_pentium4 @185 rva 0x29700
- __gmpn_addlsh1_n_silvermont @186 rva 0x37620
- __gmpn_addlsh1_n_x86_64 @187 rva 0x1e220
- __gmpn_addlsh1_n_zen @188 rva 0x264f0
- __gmpn_addlsh1_nc_atom @189 rva 0x35532
- __gmpn_addlsh1_nc_bd1 @190 rva 0x22962
- __gmpn_addlsh1_nc_coreisbr @191 rva 0x300c0
- __gmpn_addlsh1_nc_zen @192 rva 0x266b2
- __gmpn_addlsh2_n @193 rva 0x3b820
- __gmpn_addlsh2_n_atom @194 rva 0x35550
- __gmpn_addlsh2_n_core2 @195 rva 0x2cde0
- __gmpn_addlsh2_n_coreisbr @196 rva 0x30280
- __gmpn_addlsh2_n_init @197 rva 0x3b944
- __gmpn_addlsh2_n_pentium4 @198 rva 0x298b0
- __gmpn_addlsh2_n_silvermont @199 rva 0x37780
- __gmpn_addlsh2_n_x86_64 @200 rva 0x1e330

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
