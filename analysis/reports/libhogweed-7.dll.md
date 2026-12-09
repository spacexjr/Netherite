# libhogweed-7.dll

## Identity

- path: `./Minecraft26.63GDK/libhogweed-7.dll`
- size: 275389 bytes
- sha256: `8a4785b98e5418c32035f570904f65360c89825358702954b53c77ee2df8c97d`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x31c3f0000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783321807
- TLS: true
- TLS callbacks: 0x13bc0, 0x13ba0
- x64 exception-directory functions: 333
- relocation blocks (approx): 72

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x13df0 | 0x400 | 0x13e00 | XR |
| .data | 0x15000 | 0xa0 | 0x14200 | 0x200 | RW |
| .rdata | 0x16000 | 0x27770 | 0x14400 | 0x27800 | R |
| .pdata | 0x3e000 | 0xf9c | 0x3bc00 | 0x1000 | R |
| .xdata | 0x3f000 | 0x11ec | 0x3cc00 | 0x1200 | R |
| .bss | 0x41000 | 0x130 | 0x0 | 0x0 | RW |
| .edata | 0x42000 | 0x254e | 0x3de00 | 0x2600 | R |
| .idata | 0x45000 | 0x13f4 | 0x40400 | 0x1400 | R |
| .tls | 0x47000 | 0x10 | 0x41800 | 0x200 | RW |
| .reloc | 0x48000 | 0x2d0 | 0x41a00 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libgmp-10.dll | 65 | no |
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 23 | no |
| libnettle-9.dll | 24 | no |

## Exports

- _nettle_cnd_copy @1 rva 0xa860
- _nettle_curve25519 @2 rva 0x17240
- _nettle_curve25519_eh_to_x @3 rva 0x11c50
- _nettle_curve448 @4 rva 0x1b520
- _nettle_curve448_eh_to_x @5 rva 0x11ea0
- _nettle_dsa_hash @6 rva 0x8d00
- _nettle_ecc_a_to_j @7 rva 0xd5b0
- _nettle_ecc_add_eh @8 rva 0xe590
- _nettle_ecc_add_ehh @9 rva 0xe810
- _nettle_ecc_add_jja @10 rva 0xd890
- _nettle_ecc_add_jjj @11 rva 0xdb70
- _nettle_ecc_add_th @12 rva 0xec60
- _nettle_ecc_add_thh @13 rva 0xeee0
- _nettle_ecc_curve25519_modp @14 rva 0x13650
- _nettle_ecc_curve448_modp @15 rva 0x136e0
- _nettle_ecc_dup_eh @16 rva 0xe3f0
- _nettle_ecc_dup_jj @17 rva 0xd650
- _nettle_ecc_dup_th @18 rva 0xeab0
- _nettle_ecc_eh_to_a @19 rva 0xe340
- _nettle_ecc_j_to_a @20 rva 0xd430
- _nettle_ecc_mod @21 rva 0xa8a0
- _nettle_ecc_mod_add @22 rva 0xb060
- _nettle_ecc_mod_addmul_1 @23 rva 0xb1b0
- _nettle_ecc_mod_equal_p @24 rva 0xb020
- _nettle_ecc_mod_inv @25 rva 0xad80
- _nettle_ecc_mod_mul @26 rva 0xb2d0
- _nettle_ecc_mod_mul_1 @27 rva 0xb120
- _nettle_ecc_mod_mul_canonical @28 rva 0xb350
- _nettle_ecc_mod_pow_2k @29 rva 0xb430
- _nettle_ecc_mod_pow_2k_mul @30 rva 0xb480
- _nettle_ecc_mod_random @31 rva 0x10160
- _nettle_ecc_mod_sqr @32 rva 0xb310
- _nettle_ecc_mod_sqr_canonical @33 rva 0xb3c0
- _nettle_ecc_mod_sub @34 rva 0xb0c0
- _nettle_ecc_mod_submul_1 @35 rva 0xb240
- _nettle_ecc_mod_zero_p @36 rva 0xaf80
- _nettle_ecc_mul_a @37 rva 0xfec0
- _nettle_ecc_mul_a_eh @38 rva 0xf380
- _nettle_ecc_mul_g @39 rva 0xfc80
- _nettle_ecc_mul_g_eh @40 rva 0xf160
- _nettle_ecc_mul_m @41 rva 0xf5f0
- _nettle_ecc_nonsec_add_jjj @42 rva 0xdf20
- _nettle_ecc_pm1_redc @43 rva 0xb630
- _nettle_ecc_pp1_redc @44 rva 0xb500
- _nettle_ecc_secp192r1_modp @45 rva 0x13110
- _nettle_ecc_secp224r1_modp @46 rva 0x13180
- _nettle_ecc_secp256r1_redc @47 rva 0x13270
- _nettle_ecc_secp384r1_modp @48 rva 0x13360
- _nettle_ecc_secp521r1_modp @49 rva 0x13500
- _nettle_ed25519_sha512 @50 rva 0x3b460
- _nettle_ed448_shake256 @51 rva 0x3b4c0
- _nettle_eddsa_compress @52 rva 0x11f20
- _nettle_eddsa_compress_itch @53 rva 0x11f10
- _nettle_eddsa_decompress @54 rva 0x11fa0
- _nettle_eddsa_decompress_itch @55 rva 0x11f90
- _nettle_eddsa_expand_key @56 rva 0x12200
- _nettle_eddsa_hash @57 rva 0x12290
- _nettle_eddsa_public_key @58 rva 0x123e0
- _nettle_eddsa_public_key_itch @59 rva 0x12380
- _nettle_eddsa_sign @60 rva 0x12490
- _nettle_eddsa_sign_itch @61 rva 0x12430
- _nettle_eddsa_verify @62 rva 0x12820
- _nettle_eddsa_verify_itch @63 rva 0x127c0
- _nettle_generate_pocklington_prime @64 rva 0x3040
- _nettle_gmp_alloc @65 rva 0xa730
- _nettle_gmp_alloc_limbs @66 rva 0xa610
- _nettle_gmp_free @67 rva 0xa7b0
- _nettle_gmp_free_limbs @68 rva 0xa690
- _nettle_gost_gc256b @69 rva 0x1f120
- _nettle_gost_gc512a @70 rva 0x233a0
- _nettle_gostdsa_hash @71 rva 0x8d80
- _nettle_mpn_get_base256 @72 rva 0xa4d0
- _nettle_mpn_get_base256_le @73 rva 0xa580
- _nettle_mpn_set_base256 @74 rva 0xa380
- _nettle_mpn_set_base256_le @75 rva 0xa420
- _nettle_mpz_limbs_copy @76 rva 0xa2a0
- _nettle_mpz_set_n @77 rva 0xa340
- _nettle_oaep_decode_mgf1 @78 rva 0x3b40
- _nettle_oaep_encode_mgf1 @79 rva 0x3e00
- _nettle_pkcs1_sec_decrypt @80 rva 0x4000
- _nettle_pkcs1_sec_decrypt_variable @81 rva 0x40b0
- _nettle_pkcs1_signature_prefix @82 rva 0x38f0
- _nettle_rsa_check_size @83 rva 0x4cd0
- _nettle_rsa_oaep_decrypt @84 rva 0x7660
- _nettle_rsa_oaep_encrypt @85 rva 0x7310
- _nettle_rsa_sec_compute_root @86 rva 0x5a80
- _nettle_rsa_sec_compute_root_itch @87 rva 0x5940
- _nettle_rsa_sec_compute_root_tr @88 rva 0x4fc0
- _nettle_rsa_verify @89 rva 0x5640
- _nettle_rsa_verify_recover @90 rva 0x56f0
- _nettle_sec_add_1 @91 rva 0xa180
- _nettle_sec_sub_1 @92 rva 0xa1e0
- _nettle_sec_zero_p @93 rva 0xa240
- _nettle_secp_192r1 @94 rva 0x276e0
- _nettle_secp_224r1 @95 rva 0x2a980
- _nettle_secp_256r1 @96 rva 0x2ec60
- _nettle_secp_384r1 @97 rva 0x32ea0
- _nettle_secp_521r1 @98 rva 0x361e0
- nettle_asn1_der_decode_bitstring @99 rva 0x9510
- nettle_asn1_der_decode_bitstring_last @100 rva 0x95b0
- nettle_asn1_der_decode_constructed @101 rva 0x9400
- nettle_asn1_der_decode_constructed_last @102 rva 0x9480
- nettle_asn1_der_get_bignum @103 rva 0x96d0
- nettle_asn1_der_get_uint32 @104 rva 0x9650
- nettle_asn1_der_iterator_first @105 rva 0x93d0
- nettle_asn1_der_iterator_next @106 rva 0x9280
- nettle_curve25519_mul @107 rva 0x11ba0
- nettle_curve25519_mul_g @108 rva 0x11ab0
- nettle_curve448_mul @109 rva 0x11df0
- nettle_curve448_mul_g @110 rva 0x11cf0
- nettle_dsa_generate_keypair @111 rva 0x8c50
- nettle_dsa_generate_params @112 rva 0x85d0
- nettle_dsa_keypair_from_sexp_alist @113 rva 0x8e20
- nettle_dsa_keypair_to_sexp @114 rva 0x8da0
- nettle_dsa_openssl_private_key_from_der_iterator @115 rva 0x9e20
- nettle_dsa_params_clear @116 rva 0x8560
- nettle_dsa_params_from_der_iterator @117 rva 0x9c20
- nettle_dsa_params_init @118 rva 0x8530
- nettle_dsa_public_key_from_der_iterator @119 rva 0x9db0
- nettle_dsa_sha1_keypair_from_sexp @120 rva 0x9020
- nettle_dsa_sha256_keypair_from_sexp @121 rva 0x90f0
- nettle_dsa_sign @122 rva 0x8820
- nettle_dsa_signature_clear @123 rva 0x85b0
- nettle_dsa_signature_from_sexp @124 rva 0x91c0
- nettle_dsa_signature_init @125 rva 0x8590
- nettle_dsa_verify @126 rva 0x8a30
- nettle_ecc_bit_size @127 rva 0xd3f0
- nettle_ecc_ecdsa_sign @128 rva 0x10970
- nettle_ecc_ecdsa_sign_itch @129 rva 0x10910
- nettle_ecc_ecdsa_verify @130 rva 0x10c60
- nettle_ecc_ecdsa_verify_itch @131 rva 0x10c50
- nettle_ecc_gostdsa_sign @132 rva 0x11110
- nettle_ecc_gostdsa_sign_itch @133 rva 0x11100
- nettle_ecc_gostdsa_verify @134 rva 0x11520
- nettle_ecc_gostdsa_verify_itch @135 rva 0x11510
- nettle_ecc_point_clear @136 rva 0x102d0
- nettle_ecc_point_get @137 rva 0x105d0
- nettle_ecc_point_init @138 rva 0x102b0
- nettle_ecc_point_mul @139 rva 0x10740
- nettle_ecc_point_mul_g @140 rva 0x10840
- nettle_ecc_point_set @141 rva 0x102f0
- nettle_ecc_scalar_clear @142 rva 0x10670
- nettle_ecc_scalar_get @143 rva 0x10720
- nettle_ecc_scalar_init @144 rva 0x10650
- nettle_ecc_scalar_random @145 rva 0x10240
- nettle_ecc_scalar_set @146 rva 0x10680
- nettle_ecc_size @147 rva 0xd400
- nettle_ecc_size_a @148 rva 0xd410
- nettle_ecc_size_j @149 rva 0xd420
- nettle_ecdsa_generate_keypair @150 rva 0x10fb0
- nettle_ecdsa_sign @151 rva 0x10aa0
- nettle_ecdsa_verify @152 rva 0x10ea0
- nettle_ed25519_sha512_public_key @153 rva 0x12af0
- nettle_ed25519_sha512_sign @154 rva 0x12bc0
- nettle_ed25519_sha512_verify @155 rva 0x12cd0
- nettle_ed448_shake256_public_key @156 rva 0x12e10
- nettle_ed448_shake256_sign @157 rva 0x12ee0
- nettle_ed448_shake256_verify @158 rva 0x12ff0
- nettle_get_gost_gc256b @159 rva 0xc010
- nettle_get_gost_gc512a @160 rva 0xc0a0
- nettle_get_secp_192r1 @161 rva 0xc420
- nettle_get_secp_224r1 @162 rva 0xc820
- nettle_get_secp_256r1 @163 rva 0xce50
- nettle_get_secp_384r1 @164 rva 0xd150
- nettle_get_secp_521r1 @165 rva 0xd3e0
- nettle_gostdsa_sign @166 rva 0x11300
- nettle_gostdsa_verify @167 rva 0x117c0
- nettle_gostdsa_vko @168 rva 0x118d0
- nettle_mpz_get_str_256 @169 rva 0x2a90
- nettle_mpz_init_set_str_256_s @170 rva 0x2d80
- nettle_mpz_init_set_str_256_u @171 rva 0x2c50
- nettle_mpz_random @172 rva 0x2e30
- nettle_mpz_random_size @173 rva 0x2dc0
- nettle_mpz_set_sexp @174 rva 0x3840
- nettle_mpz_set_str_256_s @175 rva 0x2ca0
- nettle_mpz_set_str_256_u @176 rva 0x2c10
- nettle_mpz_sizeinbase_256_s @177 rva 0x29c0
- nettle_mpz_sizeinbase_256_u @178 rva 0x2a70
- nettle_openssl_provate_key_from_der @179 rva 0xa0e0
- nettle_pkcs1_decrypt @180 rva 0x3ac0
- nettle_pkcs1_encrypt @181 rva 0x3980
- nettle_pkcs1_rsa_digest_encode @182 rva 0x4220
- nettle_pkcs1_rsa_md5_encode @183 rva 0x42b0
- nettle_pkcs1_rsa_md5_encode_digest @184 rva 0x4340
- nettle_pkcs1_rsa_sha1_encode @185 rva 0x43d0
- nettle_pkcs1_rsa_sha1_encode_digest @186 rva 0x4460
- nettle_pkcs1_rsa_sha256_encode @187 rva 0x44f0
- nettle_pkcs1_rsa_sha256_encode_digest @188 rva 0x4580
- nettle_pkcs1_rsa_sha512_encode @189 rva 0x4620
- nettle_pkcs1_rsa_sha512_encode_digest @190 rva 0x46b0
- nettle_pss_encode_mgf1 @191 rva 0x4760
- nettle_pss_mgf1 @192 rva 0x4b80
- nettle_pss_verify_mgf1 @193 rva 0x4910
- nettle_random_prime @194 rva 0x3580
- nettle_rsa_compute_root @195 rva 0x4ec0
- nettle_rsa_compute_root_tr @196 rva 0x5570
- nettle_rsa_decrypt @197 rva 0x7250
- nettle_rsa_decrypt_tr @198 rva 0x7be0
- nettle_rsa_encrypt @199 rva 0x7200
- nettle_rsa_generate_keypair @200 rva 0x7cf0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
