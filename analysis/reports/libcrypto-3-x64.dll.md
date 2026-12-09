# libcrypto-3-x64.dll

## Identity

- path: `./Minecraft26.63GDK/libcrypto-3-x64.dll`
- size: 5495118 bytes
- sha256: `4d2e724eb852f78ec0adbd1b7265325f79f503c9572658a26434f27f0cedb051`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x254520000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1781053609
- TLS: true
- TLS callbacks: 0x379f60, 0x379f40
- x64 exception-directory functions: 13358
- relocation blocks (approx): 5254

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x3891e0 | 0x400 | 0x389200 | XR |
| .data | 0x38b000 | 0x2800 | 0x389600 | 0x2800 | RW |
| .rodata | 0x38e000 | 0x2e840 | 0x38be00 | 0x2ea00 | RW |
| .rdata | 0x3bd000 | 0x1001b8 | 0x3ba800 | 0x100200 | R |
| .pdata | 0x4be000 | 0x27228 | 0x4baa00 | 0x27400 | R |
| .xdata | 0x4e6000 | 0x1d830 | 0x4e1e00 | 0x1da00 | R |
| .bss | 0x504000 | 0x4188 | 0x0 | 0x0 | RW |
| .edata | 0x509000 | 0x2cf4d | 0x4ff800 | 0x2d000 | R |
| .idata | 0x536000 | 0x1d08 | 0x52c800 | 0x1e00 | R |
| .tls | 0x538000 | 0x10 | 0x52e600 | 0x200 | RW |
| .rsrc | 0x539000 | 0x3b0 | 0x52e800 | 0x400 | R |
| .reloc | 0x53a000 | 0xcd40 | 0x52ec00 | 0xce00 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 8 | no |
| CRYPT32.dll | 4 | no |
| KERNEL32.dll | 71 | no |
| msvcrt.dll | 89 | no |
| USER32.dll | 3 | no |
| WS2_32.dll | 30 | no |

## Exports

- ACCESS_DESCRIPTION_free @1 rva 0x2c8000
- ACCESS_DESCRIPTION_it @2 rva 0x2c7ba0
- ACCESS_DESCRIPTION_new @3 rva 0x2c8030
- ADMISSIONS_free @4 rva 0x2bf2b0
- ADMISSIONS_get0_admissionAuthority @5 rva 0x2bfad0
- ADMISSIONS_get0_namingAuthority @6 rva 0x2bfb00
- ADMISSIONS_get0_professionInfos @7 rva 0x2bfb40
- ADMISSIONS_it @8 rva 0x2bf280
- ADMISSIONS_new @9 rva 0x2bf980
- ADMISSIONS_set0_admissionAuthority @10 rva 0x2bfae0
- ADMISSIONS_set0_namingAuthority @11 rva 0x2bfb10
- ADMISSIONS_set0_professionInfos @12 rva 0x2bfb50
- ADMISSION_SYNTAX_free @13 rva 0x2bf9c0
- ADMISSION_SYNTAX_get0_admissionAuthority @14 rva 0x2bfa60
- ADMISSION_SYNTAX_get0_contentsOfAdmissions @15 rva 0x2bfa90
- ADMISSION_SYNTAX_it @16 rva 0x2bf290
- ADMISSION_SYNTAX_new @17 rva 0x2bf9b0
- ADMISSION_SYNTAX_set0_admissionAuthority @18 rva 0x2bfa70
- ADMISSION_SYNTAX_set0_contentsOfAdmissions @19 rva 0x2bfaa0
- AES_bi_ige_encrypt @20 rva 0x3ab0
- AES_cbc_encrypt @21 rva 0x2dd0
- AES_cfb128_encrypt @22 rva 0x3630
- AES_cfb1_encrypt @23 rva 0x3670
- AES_cfb8_encrypt @24 rva 0x36b0
- AES_decrypt @25 rva 0x27d0
- AES_ecb_encrypt @26 rva 0x36f0
- AES_encrypt @27 rva 0x2220
- AES_ige_encrypt @28 rva 0x3720
- AES_ofb128_encrypt @29 rva 0x3e90
- AES_options @30 rva 0x3e80
- AES_set_decrypt_key @31 rva 0x2b90
- AES_set_encrypt_key @32 rva 0x28b0
- AES_unwrap_key @33 rva 0x3ef0
- AES_wrap_key @34 rva 0x3ec0
- ASIdOrRange_free @35 rva 0x2c1130
- ASIdOrRange_it @36 rva 0x2c05e0
- ASIdOrRange_new @37 rva 0x2c1120
- ASIdentifierChoice_free @38 rva 0x2c1170
- ASIdentifierChoice_it @39 rva 0x2c05f0
- ASIdentifierChoice_new @40 rva 0x2c1160
- ASIdentifiers_free @41 rva 0x2c11b0
- ASIdentifiers_it @42 rva 0x2c0600
- ASIdentifiers_new @43 rva 0x2c11a0
- ASN1_ANY_it @44 rva 0x3a2c0
- ASN1_BIT_STRING_check @45 rva 0x20660
- ASN1_BIT_STRING_free @46 rva 0x3a400
- ASN1_BIT_STRING_get_bit @47 rva 0x20620
- ASN1_BIT_STRING_it @48 rva 0x3a3c0
- ASN1_BIT_STRING_name_print @49 rva 0x341e0
- ASN1_BIT_STRING_new @50 rva 0x3a3f0
- ASN1_BIT_STRING_num_asc @51 rva 0x34340
- ASN1_BIT_STRING_set @52 rva 0x20100
- ASN1_BIT_STRING_set_asc @53 rva 0x342a0
- ASN1_BIT_STRING_set_bit @54 rva 0x204e0
- ASN1_BMPSTRING_free @55 rva 0x3a720
- ASN1_BMPSTRING_it @56 rva 0x3a6e0
- ASN1_BMPSTRING_new @57 rva 0x3a710
- ASN1_BOOLEAN_it @58 rva 0x3a8d0
- ASN1_ENUMERATED_free @59 rva 0x3a3b0
- ASN1_ENUMERATED_get @60 rva 0x22bc0
- ASN1_ENUMERATED_get_int64 @61 rva 0x22b90
- ASN1_ENUMERATED_it @62 rva 0x3a370
- ASN1_ENUMERATED_new @63 rva 0x3a3a0
- ASN1_ENUMERATED_set @64 rva 0x22bb0
- ASN1_ENUMERATED_set_int64 @65 rva 0x22ba0
- ASN1_ENUMERATED_to_BN @66 rva 0x22c60
- ASN1_FBOOLEAN_it @67 rva 0x3a8f0
- ASN1_GENERALIZEDTIME_adj @68 rva 0x21700
- ASN1_GENERALIZEDTIME_check @69 rva 0x215e0
- ASN1_GENERALIZEDTIME_dup @70 rva 0x215c0
- ASN1_GENERALIZEDTIME_free @71 rva 0x3a630
- ASN1_GENERALIZEDTIME_it @72 rva 0x3a5f0
- ASN1_GENERALIZEDTIME_new @73 rva 0x3a620
- ASN1_GENERALIZEDTIME_print @74 rva 0x217b0
- ASN1_GENERALIZEDTIME_set @75 rva 0x216a0
- ASN1_GENERALIZEDTIME_set_string @76 rva 0x21600
- ASN1_GENERALSTRING_free @77 rva 0x3a590
- ASN1_GENERALSTRING_it @78 rva 0x3a550
- ASN1_GENERALSTRING_new @79 rva 0x3a580
- ASN1_IA5STRING_free @80 rva 0x3a540
- ASN1_IA5STRING_it @81 rva 0x3a500
- ASN1_IA5STRING_new @82 rva 0x3a530
- ASN1_INTEGER_cmp @83 rva 0x224b0
- ASN1_INTEGER_dup @84 rva 0x224a0
- ASN1_INTEGER_free @85 rva 0x3a360
- ASN1_INTEGER_get @86 rva 0x22b00
- ASN1_INTEGER_get_int64 @87 rva 0x22950
- ASN1_INTEGER_get_uint64 @88 rva 0x22970
- ASN1_INTEGER_it @89 rva 0x3a320
- ASN1_INTEGER_new @90 rva 0x3a350
- ASN1_INTEGER_set @91 rva 0x22af0
- ASN1_INTEGER_set_int64 @92 rva 0x22960
- ASN1_INTEGER_set_uint64 @93 rva 0x22a70
- ASN1_INTEGER_to_BN @94 rva 0x22b80
- ASN1_ITEM_get @95 rva 0x2af60
- ASN1_ITEM_lookup @96 rva 0x2af00
- ASN1_NULL_free @97 rva 0x3a770
- ASN1_NULL_it @98 rva 0x3a730
- ASN1_NULL_new @99 rva 0x3a760
- ASN1_OBJECT_create @100 rva 0x246c0
- ASN1_OBJECT_free @101 rva 0x24290
- ASN1_OBJECT_it @102 rva 0x3a780
- ASN1_OBJECT_new @103 rva 0x24260
- ASN1_OCTET_STRING_NDEF_it @104 rva 0x3a900
- ASN1_OCTET_STRING_cmp @105 rva 0x24750
- ASN1_OCTET_STRING_dup @106 rva 0x24740
- ASN1_OCTET_STRING_free @107 rva 0x3a310
- ASN1_OCTET_STRING_it @108 rva 0x3a2d0
- ASN1_OCTET_STRING_new @109 rva 0x3a300
- ASN1_OCTET_STRING_set @110 rva 0x24760
- ASN1_PCTX_free @111 rva 0x3a100
- ASN1_PCTX_get_cert_flags @112 rva 0x3a160
- ASN1_PCTX_get_flags @113 rva 0x3a120
- ASN1_PCTX_get_nm_flags @114 rva 0x3a140
- ASN1_PCTX_get_oid_flags @115 rva 0x3a180
- ASN1_PCTX_get_str_flags @116 rva 0x3a1a0
- ASN1_PCTX_new @117 rva 0x3a0e0
- ASN1_PCTX_set_cert_flags @118 rva 0x3a170
- ASN1_PCTX_set_flags @119 rva 0x3a130
- ASN1_PCTX_set_nm_flags @120 rva 0x3a150
- ASN1_PCTX_set_oid_flags @121 rva 0x3a190
- ASN1_PCTX_set_str_flags @122 rva 0x3a1b0
- ASN1_PRINTABLESTRING_free @123 rva 0x3a4a0
- ASN1_PRINTABLESTRING_it @124 rva 0x3a460
- ASN1_PRINTABLESTRING_new @125 rva 0x3a490
- ASN1_PRINTABLE_free @126 rva 0x3a820
- ASN1_PRINTABLE_it @127 rva 0x3a7e0
- ASN1_PRINTABLE_new @128 rva 0x3a810
- ASN1_PRINTABLE_type @129 rva 0x24780
- ASN1_SCTX_free @130 rva 0x3a250
- ASN1_SCTX_get_app_data @131 rva 0x3a2b0
- ASN1_SCTX_get_flags @132 rva 0x3a290
- ASN1_SCTX_get_item @133 rva 0x3a270
- ASN1_SCTX_get_template @134 rva 0x3a280
- ASN1_SCTX_new @135 rva 0x3a220
- ASN1_SCTX_set_app_data @136 rva 0x3a2a0
- ASN1_SEQUENCE_ANY_it @137 rva 0x3a910
- ASN1_SEQUENCE_it @138 rva 0x3a790
- ASN1_SET_ANY_it @139 rva 0x3a920
- ASN1_STRING_TABLE_add @140 rva 0x26930
- ASN1_STRING_TABLE_cleanup @141 rva 0x26b20
- ASN1_STRING_TABLE_get @142 rva 0x26750
- ASN1_STRING_clear_free @143 rva 0x2b840
- ASN1_STRING_cmp @144 rva 0x2b8f0
- ASN1_STRING_copy @145 rva 0x2b580
- ASN1_STRING_data @146 rva 0x2b990
- ASN1_STRING_dup @147 rva 0x2b5d0
- ASN1_STRING_free @148 rva 0x2b7c0
- ASN1_STRING_get0_data @149 rva 0x2b980
- ASN1_STRING_get_default_mask @150 rva 0x26610
- ASN1_STRING_length @151 rva 0x2b950
- ASN1_STRING_length_set @152 rva 0x2b960
- ASN1_STRING_new @153 rva 0x2b6f0
- ASN1_STRING_print @154 rva 0x24910
- ASN1_STRING_print_ex @155 rva 0x264c0
- ASN1_STRING_print_ex_fp @156 rva 0x264e0
- ASN1_STRING_set @157 rva 0x2b480
- ASN1_STRING_set0 @158 rva 0x2b6b0
- ASN1_STRING_set_by_NID @159 rva 0x26840
- ASN1_STRING_set_default_mask @160 rva 0x26600
- ASN1_STRING_set_default_mask_asc @161 rva 0x26620
- ASN1_STRING_to_UTF8 @162 rva 0x26500
- ASN1_STRING_type @163 rva 0x2b970
- ASN1_STRING_type_new @164 rva 0x2b720
- ASN1_T61STRING_free @165 rva 0x3a4f0
- ASN1_T61STRING_it @166 rva 0x3a4b0
- ASN1_T61STRING_new @167 rva 0x3a4e0
- ASN1_TBOOLEAN_it @168 rva 0x3a8e0
- ASN1_TIME_adj @169 rva 0x274b0
- ASN1_TIME_check @170 rva 0x275a0
- ASN1_TIME_cmp_time_t @171 rva 0x27c90
- ASN1_TIME_compare @172 rva 0x27e30
- ASN1_TIME_diff @173 rva 0x278e0
- ASN1_TIME_dup @174 rva 0x26ba0
- ASN1_TIME_free @175 rva 0x26b90
- ASN1_TIME_it @176 rva 0x26b50
- ASN1_TIME_new @177 rva 0x26b80
- ASN1_TIME_normalize @178 rva 0x27db0
- ASN1_TIME_print @179 rva 0x27c70
- ASN1_TIME_print_ex @180 rva 0x27c50
- ASN1_TIME_set @181 rva 0x27400
- ASN1_TIME_set_string @182 rva 0x27690
- ASN1_TIME_set_string_X509 @183 rva 0x276d0
- ASN1_TIME_to_generalizedtime @184 rva 0x275c0
- ASN1_TIME_to_tm @185 rva 0x27840
- ASN1_TYPE_cmp @186 rva 0x28110
- ASN1_TYPE_free @187 rva 0x3a7d0
- ASN1_TYPE_get @188 rva 0x27f40
- ASN1_TYPE_get_int_octetstring @189 rva 0x315c0
- ASN1_TYPE_get_octetstring @190 rva 0x31490
- ASN1_TYPE_new @191 rva 0x3a7c0
- ASN1_TYPE_pack_sequence @192 rva 0x28170
- ASN1_TYPE_set @193 rva 0x27f60
- ASN1_TYPE_set1 @194 rva 0x27fd0
- ASN1_TYPE_set_int_octetstring @195 rva 0x31540
- ASN1_TYPE_set_octetstring @196 rva 0x31420
- ASN1_TYPE_unpack_sequence @197 rva 0x28260
- ASN1_UNIVERSALSTRING_free @198 rva 0x3a6d0
- ASN1_UNIVERSALSTRING_it @199 rva 0x3a690
- ASN1_UNIVERSALSTRING_new @200 rva 0x3a6c0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
