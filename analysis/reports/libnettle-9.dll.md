# libnettle-9.dll

## Identity

- path: `./Minecraft26.63GDK/libnettle-9.dll`
- size: 360977 bytes
- sha256: `208002d990684946c7923a87022bedea588fef8e31286598c08805e37be2a95a`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x336850000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783321807
- TLS: true
- TLS callbacks: 0x303b0, 0x30390
- x64 exception-directory functions: 695
- relocation blocks (approx): 118

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x36f50 | 0x400 | 0x37000 | XR |
| .data | 0x38000 | 0x170 | 0x37400 | 0x200 | RW |
| .rodata | 0x39000 | 0x40 | 0x37600 | 0x200 | RW |
| .rdata | 0x3a000 | 0x15b38 | 0x37800 | 0x15c00 | R |
| .pdata | 0x50000 | 0x2094 | 0x4d400 | 0x2200 | R |
| .xdata | 0x53000 | 0x1e50 | 0x4f600 | 0x2000 | R |
| .bss | 0x55000 | 0xb30 | 0x0 | 0x0 | RW |
| .edata | 0x56000 | 0x5287 | 0x51600 | 0x5400 | R |
| .idata | 0x5c000 | 0x744 | 0x56a00 | 0x800 | R |
| .tls | 0x5d000 | 0x10 | 0x57200 | 0x200 | RW |
| .reloc | 0x5e000 | 0x49c | 0x57400 | 0x600 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 18 | no |
| msvcrt.dll | 33 | no |

## Exports

- _nettle_aeads @1 rva 0x454e0
- _nettle_aes128_decrypt_aesni @2 rva 0x2e4d0
- _nettle_aes128_decrypt_c @3 rva 0x15e0
- _nettle_aes128_encrypt_aesni @4 rva 0x2e310
- _nettle_aes128_encrypt_c @5 rva 0x1a40
- _nettle_aes192_decrypt_aesni @6 rva 0x2e8b0
- _nettle_aes192_decrypt_c @7 rva 0x1670
- _nettle_aes192_encrypt_aesni @8 rva 0x2e690
- _nettle_aes192_encrypt_c @9 rva 0x1ad0
- _nettle_aes256_decrypt_aesni @10 rva 0x2ed40
- _nettle_aes256_decrypt_c @11 rva 0x1700
- _nettle_aes256_encrypt_aesni @12 rva 0x2ead0
- _nettle_aes256_encrypt_c @13 rva 0x1b60
- _nettle_aes_decrypt @14 rva 0x1330
- _nettle_aes_decrypt_table @15 rva 0x3a000
- _nettle_aes_encrypt @16 rva 0x1790
- _nettle_aes_encrypt_table @17 rva 0x3b1c0
- _nettle_aes_invert @18 rva 0x1c00
- _nettle_aes_set_key @19 rva 0x1d00
- _nettle_blowfish_encround @20 rva 0x2d00
- _nettle_blowfish_initial_ctx @21 rva 0x3cd20
- _nettle_camellia_absorb @22 rva 0x6050
- _nettle_camellia_crypt @23 rva 0x59f0
- _nettle_camellia_invert_key @24 rva 0x6300
- _nettle_camellia_table @25 rva 0x3e440
- _nettle_cbc_aes128_encrypt_aesni @26 rva 0x2efc0
- _nettle_cbc_aes128_encrypt_c @27 rva 0x8ee0
- _nettle_cbc_aes192_encrypt_aesni @28 rva 0x2f0f0
- _nettle_cbc_aes192_encrypt_c @29 rva 0x8f20
- _nettle_cbc_aes256_encrypt_aesni @30 rva 0x2f260
- _nettle_cbc_aes256_encrypt_c @31 rva 0x8f60
- _nettle_chacha_core @32 rva 0xc090
- _nettle_ciphers @33 rva 0x45540
- _nettle_cpuid @34 rva 0x2e200
- _nettle_ctr_crypt16 @35 rva 0xca40
- _nettle_fors_gen @36 rva 0x2b540
- _nettle_fors_sign @37 rva 0x2b5f0
- _nettle_fors_verify @38 rva 0x2b800
- _nettle_ghash_set_key @39 rva 0x2e1e0
- _nettle_ghash_set_key_c @40 rva 0xeed0
- _nettle_ghash_set_key_pclmul @41 rva 0x2f4d0
- _nettle_ghash_update @42 rva 0x2e1f0
- _nettle_ghash_update_pclmul @43 rva 0x2f5b0
- _nettle_ghash_update_table @44 rva 0xf0a0
- _nettle_gost28147_encrypt_block @45 rva 0x10c90
- _nettle_gost28147_param_CryptoPro_3411 @46 rva 0x42cc0
- _nettle_gost28147_param_test_3411 @47 rva 0x43cc0
- _nettle_hashes @48 rva 0x455e0
- _nettle_hmac_set_key @49 rva 0x12340
- _nettle_macs @50 rva 0x456a0
- _nettle_memxor_sse2 @51 rva 0x2e220
- _nettle_memxor_x86_64 @52 rva 0x158a0
- _nettle_merkle_root @53 rva 0x2ba00
- _nettle_merkle_sign @54 rva 0x2bc30
- _nettle_merkle_verify @55 rva 0x2bcc0
- _nettle_poly1305_block @56 rva 0x179b0
- _nettle_poly1305_blocks @57 rva 0x2f400
- _nettle_poly1305_digest @58 rva 0x17a50
- _nettle_poly1305_set_key @59 rva 0x17960
- _nettle_poly1305_update @60 rva 0x17ac0
- _nettle_ripemd160_compress @61 rva 0x180e0
- _nettle_salsa20_2core @62 rva 0x2f790
- _nettle_salsa20_core @63 rva 0x196f0
- _nettle_salsa20_crypt @64 rva 0x19930
- _nettle_sha1_compress_sha_ni @65 rva 0x2fc80
- _nettle_sha1_compress_x86_64 @66 rva 0x1a040
- _nettle_sha256_compress_n @67 rva 0x2e1d0
- _nettle_sha256_compress_n_sha_ni @68 rva 0x2ff00
- _nettle_sha256_compress_n_x86_64 @69 rva 0x1b7b0
- _nettle_sha3_digest @70 rva 0x1dff0
- _nettle_sha3_pad @71 rva 0x1dfd0
- _nettle_sha3_shake @72 rva 0x1e830
- _nettle_sha3_shake_output @73 rva 0x1e8b0
- _nettle_sha3_update @74 rva 0x1df10
- _nettle_sha512_compress @75 rva 0x1cf60
- _nettle_siv_ghash_set_key @76 rva 0xf190
- _nettle_siv_ghash_update @77 rva 0xf250
- _nettle_slh_dsa_128f_params @78 rva 0x4b460
- _nettle_slh_dsa_128s_params @79 rva 0x4b440
- _nettle_slh_dsa_pure_digest @80 rva 0x2c7c0
- _nettle_slh_dsa_pure_rdigest @81 rva 0x2c810
- _nettle_slh_dsa_sign @82 rva 0x2c8c0
- _nettle_slh_dsa_verify @83 rva 0x2ca80
- _nettle_slh_hash_sha256 @84 rva 0x4b320
- _nettle_slh_hash_shake @85 rva 0x4b2a0
- _nettle_umac_l2 @86 rva 0x26940
- _nettle_umac_l2_final @87 rva 0x26b30
- _nettle_umac_l2_init @88 rva 0x26900
- _nettle_umac_l3 @89 rva 0x26d80
- _nettle_umac_l3_init @90 rva 0x26d00
- _nettle_umac_nh @91 rva 0x26460
- _nettle_umac_nh_n @92 rva 0x264d0
- _nettle_umac_poly128 @93 rva 0x27110
- _nettle_umac_poly64 @94 rva 0x26e40
- _nettle_umac_set_key @95 rva 0x27490
- _nettle_wots_gen @96 rva 0x2c040
- _nettle_wots_sign @97 rva 0x2c190
- _nettle_wots_verify @98 rva 0x2c370
- _nettle_write_be32 @99 rva 0x28e80
- _nettle_write_le32 @100 rva 0x28f40
- _nettle_write_le64 @101 rva 0x29000
- _nettle_xmss_gen @102 rva 0x2c5d0
- _nettle_xmss_sign @103 rva 0x2c690
- _nettle_xmss_verify @104 rva 0x2c740
- nettle_aes128 @105 rva 0x3c7e0
- nettle_aes128_decrypt @106 rva 0x2e130
- nettle_aes128_encrypt @107 rva 0x2e120
- nettle_aes128_invert_key @108 rva 0x1ee0
- nettle_aes128_keyunwrap @109 rva 0x2340
- nettle_aes128_keywrap @110 rva 0x22b0
- nettle_aes128_set_decrypt_key @111 rva 0x1ef0
- nettle_aes128_set_encrypt_key @112 rva 0x1ec0
- nettle_aes192 @113 rva 0x3c840
- nettle_aes192_decrypt @114 rva 0x2e150
- nettle_aes192_encrypt @115 rva 0x2e140
- nettle_aes192_invert_key @116 rva 0x1f40
- nettle_aes192_keyunwrap @117 rva 0x2370
- nettle_aes192_keywrap @118 rva 0x22e0
- nettle_aes192_set_decrypt_key @119 rva 0x1f50
- nettle_aes192_set_encrypt_key @120 rva 0x1f20
- nettle_aes256 @121 rva 0x3c8a0
- nettle_aes256_decrypt @122 rva 0x2e170
- nettle_aes256_encrypt @123 rva 0x2e160
- nettle_aes256_invert_key @124 rva 0x1fa0
- nettle_aes256_keyunwrap @125 rva 0x23a0
- nettle_aes256_keywrap @126 rva 0x2310
- nettle_aes256_set_decrypt_key @127 rva 0x1fb0
- nettle_aes256_set_encrypt_key @128 rva 0x1f80
- nettle_arcfour128_set_key @129 rva 0x25e0
- nettle_arcfour_crypt @130 rva 0x25f0
- nettle_arcfour_set_key @131 rva 0x2400
- nettle_arctwo128 @132 rva 0x3cbe0
- nettle_arctwo128_set_key @133 rva 0x2cc0
- nettle_arctwo128_set_key_gutmann @134 rva 0x2ce0
- nettle_arctwo40 @135 rva 0x3cca0
- nettle_arctwo40_set_key @136 rva 0x2c80
- nettle_arctwo64 @137 rva 0x3cc40
- nettle_arctwo64_set_key @138 rva 0x2ca0
- nettle_arctwo_decrypt @139 rva 0x2830
- nettle_arctwo_encrypt @140 rva 0x26c0
- nettle_arctwo_gutmann128 @141 rva 0x3cb80
- nettle_arctwo_set_key @142 rva 0x2c60
- nettle_arctwo_set_key_ekb @143 rva 0x29c0
- nettle_arctwo_set_key_gutmann @144 rva 0x2c70
- nettle_balloon @145 rva 0x4520
- nettle_balloon_itch @146 rva 0x4940
- nettle_balloon_sha1 @147 rva 0x4960
- nettle_balloon_sha256 @148 rva 0x4a30
- nettle_balloon_sha384 @149 rva 0x4b00
- nettle_balloon_sha512 @150 rva 0x4bd0
- nettle_base16_decode_final @151 rva 0x4ee0
- nettle_base16_decode_init @152 rva 0x4d40
- nettle_base16_decode_single @153 rva 0x4e70
- nettle_base16_decode_update @154 rva 0x4d50
- nettle_base16_encode_single @155 rva 0x4cc0
- nettle_base16_encode_update @156 rva 0x4cf0
- nettle_base64_decode_final @157 rva 0x5640
- nettle_base64_decode_init @158 rva 0x5400
- nettle_base64_decode_single @159 rva 0x55d0
- nettle_base64_decode_update @160 rva 0x5420
- nettle_base64_encode_final @161 rva 0x5330
- nettle_base64_encode_init @162 rva 0x50b0
- nettle_base64_encode_raw @163 rva 0x5090
- nettle_base64_encode_single @164 rva 0x50d0
- nettle_base64_encode_update @165 rva 0x5170
- nettle_base64url_decode_init @166 rva 0x5670
- nettle_base64url_encode_init @167 rva 0x5650
- nettle_blowfish128_set_key @168 rva 0x3810
- nettle_blowfish_bcrypt_hash @169 rva 0x4040
- nettle_blowfish_bcrypt_verify @170 rva 0x43c0
- nettle_blowfish_decrypt @171 rva 0x31e0
- nettle_blowfish_encrypt @172 rva 0x30f0
- nettle_blowfish_set_key @173 rva 0x3630
- nettle_buffer_clear @174 rva 0x5770
- nettle_buffer_copy @175 rva 0x5920
- nettle_buffer_grow @176 rva 0x5690
- nettle_buffer_init @177 rva 0x59e0
- nettle_buffer_init_realloc @178 rva 0x5730
- nettle_buffer_init_size @179 rva 0x5750
- nettle_buffer_reset @180 rva 0x57b0
- nettle_buffer_space @181 rva 0x57c0
- nettle_buffer_write @182 rva 0x5860
- nettle_camellia128 @183 rva 0x3f4c0
- nettle_camellia128_crypt @184 rva 0x6800
- nettle_camellia128_invert_key @185 rva 0x6890
- nettle_camellia128_set_encrypt_key @186 rva 0x63c0
- nettle_camellia192 @187 rva 0x3f520
- nettle_camellia192_set_decrypt_key @188 rva 0x7010
- nettle_camellia192_set_encrypt_key @189 rva 0x6f00
- nettle_camellia256 @190 rva 0x3f5e0
- nettle_camellia256_crypt @191 rva 0x6f40
- nettle_camellia256_invert_key @192 rva 0x6fd0
- nettle_camellia256_set_decrypt_key @193 rva 0x6fe0
- nettle_camellia256_set_encrypt_key @194 rva 0x6ec0
- nettle_camellia_set_decrypt_key @195 rva 0x68a0
- nettle_cast128 @196 rva 0x416e0
- nettle_cast128_decrypt @197 rva 0x7460
- nettle_cast128_encrypt @198 rva 0x7040
- nettle_cast128_set_key @199 rva 0x8b90
- nettle_cast5_set_key @200 rva 0x78a0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
