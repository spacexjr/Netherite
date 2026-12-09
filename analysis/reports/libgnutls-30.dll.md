# libgnutls-30.dll

## Identity

- path: `./Minecraft26.63GDK/libgnutls-30.dll`
- size: 2316158 bytes
- sha256: `aca67ef2c8429557e9ac3a02ad313e9fdad35a1416972a248f0a205f83d39fbd`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2d3560000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783321993
- TLS: true
- TLS callbacks: 0x1594d0, 0x1594b0
- x64 exception-directory functions: 3426
- relocation blocks (approx): 866

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x1608d0 | 0x400 | 0x160a00 | XR |
| .data | 0x162000 | 0x2b80 | 0x160e00 | 0x2c00 | RW |
| .rdata | 0x165000 | 0xa0f68 | 0x163a00 | 0xa1000 | R |
| .pdata | 0x206000 | 0xa098 | 0x204a00 | 0xa200 | R |
| .xdata | 0x211000 | 0x9188 | 0x20ec00 | 0x9200 | R |
| .bss | 0x21b000 | 0x43c0 | 0x0 | 0x0 | RW |
| .edata | 0x220000 | 0xd28f | 0x217e00 | 0xd400 | R |
| .idata | 0x22e000 | 0x6aec | 0x225200 | 0x6c00 | R |
| .tls | 0x235000 | 0x18 | 0x22be00 | 0x200 | RW |
| .reloc | 0x236000 | 0x21d8 | 0x22c000 | 0x2200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 10 | no |
| libbrotlidec.dll | 1 | no |
| libbrotlienc.dll | 2 | no |
| CRYPT32.dll | 9 | no |
| libgmp-10.dll | 42 | no |
| libhogweed-7.dll | 76 | no |
| libidn2-0.dll | 4 | no |
| libintl-8.dll | 5 | no |
| KERNEL32.dll | 41 | no |
| msvcrt.dll | 87 | no |
| ncrypt.dll | 10 | no |
| libnettle-9.dll | 205 | no |
| libp11-kit-0.dll | 39 | no |
| libwinpthread-1.dll | 1 | no |
| libtasn1-6.dll | 24 | no |
| libunistring-5.dll | 39 | no |
| WS2_32.dll | 10 | no |
| zlib1.dll | 3 | no |
| libzstd.dll | 4 | no |

## Exports

- _dsa_generate_dss_g @1 rva 0x152b70
- _dsa_generate_dss_pq @2 rva 0x152af0
- _dsa_validate_dss_g @3 rva 0x1530b0
- _dsa_validate_dss_pq @4 rva 0x153250
- _gnutls13_psk_ext_iter_next_binder @5 rva 0x72440
- _gnutls13_psk_ext_iter_next_identity @6 rva 0x722f0
- _gnutls13_psk_ext_parser_init @7 rva 0x72140
- _gnutls_anti_replay_check @8 rva 0x72610
- _gnutls_bin2hex @9 rva 0x3ef80
- _gnutls_buffer_append_str @10 rva 0x3e920
- _gnutls_buffer_clear @11 rva 0x3e7c0
- _gnutls_buffer_init @12 rva 0x3e7b0
- _gnutls_buffer_pop_datum @13 rva 0x3e960
- _gnutls_buffer_to_datum @14 rva 0x3e9b0
- _gnutls_buffer_unescape @15 rva 0x3ede0
- _gnutls_cidr_to_string @16 rva 0xf45e0
- _gnutls_cipher_get_iv @17 rva 0x47fb0
- _gnutls_cipher_to_entry @18 rva 0x1162c0
- _gnutls_crypto_register_cipher @19 rva 0x55ef0
- _gnutls_decode_ber_rs_raw @20 rva 0x31c60
- _gnutls_default_priority_string @21 rva 0x162290
- _gnutls_digest_exists @22 rva 0x25680
- _gnutls_ecc_curve_is_supported @23 rva 0x117510
- _gnutls_encode_ber_rs_raw @24 rva 0x31440
- _gnutls_global_set_gettime_function @25 rva 0x3dd90
- _gnutls_global_version @26 rva 0x1624f8
- _gnutls_hello_set_default_version @27 rva 0x43510
- _gnutls_iov_iter_init @28 rva 0x65300
- _gnutls_iov_iter_next @29 rva 0x65380
- _gnutls_iov_iter_sync @30 rva 0x65520
- _gnutls_ip_to_string @31 rva 0xf4500
- _gnutls_lib_force_operational @32 rva 0x57ab0
- _gnutls_lib_simulate_error @33 rva 0x57aa0
- _gnutls_log @34 rva 0x198a0
- _gnutls_log_level @35 rva 0x21c4c0
- _gnutls_mac_to_entry @36 rva 0x117dc0
- _gnutls_mpi_log @37 rva 0x19920
- _gnutls_mpi_ops @38 rva 0x164800
- _gnutls_pathbuf_append @39 rva 0x659c0
- _gnutls_pathbuf_deinit @40 rva 0x65aa0
- _gnutls_pathbuf_init @41 rva 0x65940
- _gnutls_pathbuf_truncate @42 rva 0x65a30
- _gnutls_pkcs11_token_get_url @43 rva 0x7a160
- _gnutls_pkcs12_string_to_key @44 rva 0xba6c0
- _gnutls_pkcs7_unpad @45 rva 0x48580
- _gnutls_prf_raw @46 rva 0x14fb00
- _gnutls_pubkey_import_ecc_eddsa @47 rva 0x516e0
- _gnutls_record_overhead @48 rva 0x54690
- _gnutls_record_set_default_version @49 rva 0x43500
- _gnutls_resolve_priorities @50 rva 0x20cf0
- _gnutls_rsa_pms_set_version @51 rva 0x43630
- _gnutls_server_name_set_raw @52 rva 0xfc200
- _gnutls_session_ticket_disable_server @53 rva 0xff470
- _gnutls_set_session_ticket_key_rotation_callback @54 rva 0x64400
- _gnutls_supplemental_deinit @55 rva 0x46b70
- _gnutls_ucs2_to_utf8 @56 rva 0x3d940
- _gnutls_utcTime2gtime @57 rva 0x9e570
- _gnutls_utf8_to_ucs2 @58 rva 0x3db70
- _gnutls_version_to_entry @59 rva 0x1184c0
- _gnutls_x509_generalTime2gtime @60 rva 0x9e670
- _gnutls_x509_name_constraints_merge @61 rva 0xe3de0
- _rsa_generate_fips186_4_keypair @62 rva 0x150d90
- dsa_generate_dss_keypair @63 rva 0x153070
- gnutls_aead_cipher_decrypt @64 rva 0x492b0
- gnutls_aead_cipher_decryptv2 @65 rva 0x4a600
- gnutls_aead_cipher_deinit @66 rva 0x4aeb0
- gnutls_aead_cipher_encrypt @67 rva 0x494a0
- gnutls_aead_cipher_encryptv @68 rva 0x49690
- gnutls_aead_cipher_encryptv2 @69 rva 0x49d10
- gnutls_aead_cipher_init @70 rva 0x49030
- gnutls_aead_cipher_set_key @71 rva 0x49210
- gnutls_alert_get @72 rva 0x3bff0
- gnutls_alert_get_name @73 rva 0x3bb00
- gnutls_alert_get_strname @74 rva 0x3bb50
- gnutls_alert_send @75 rva 0x3bb80
- gnutls_alert_send_appropriate @76 rva 0x3bf30
- gnutls_alert_set_read_function @77 rva 0x43bc0
- gnutls_alpn_get_selected_protocol @78 rva 0x10a3b0
- gnutls_alpn_set_protocols @79 rva 0x10a470
- gnutls_anon_allocate_client_credentials @80 rva 0x39b20
- gnutls_anon_allocate_server_credentials @81 rva 0x39ae0
- gnutls_anon_free_client_credentials @82 rva 0x39b10
- gnutls_anon_free_server_credentials @83 rva 0x39aa0
- gnutls_anon_set_params_function @84 rva 0x39bb0
- gnutls_anon_set_server_dh_params @85 rva 0x39b30
- gnutls_anon_set_server_known_dh_params @86 rva 0x39b90
- gnutls_anon_set_server_params_function @87 rva 0x39ba0
- gnutls_anti_replay_deinit @88 rva 0x725b0
- gnutls_anti_replay_enable @89 rva 0x725c0
- gnutls_anti_replay_init @90 rva 0x72520
- gnutls_anti_replay_set_add_function @91 rva 0x72970
- gnutls_anti_replay_set_ptr @92 rva 0x72960
- gnutls_anti_replay_set_window @93 rva 0x725a0
- gnutls_audit_current_context @94 rva 0x65b70
- gnutls_audit_pop_context @95 rva 0x65b60
- gnutls_audit_push_context @96 rva 0x65b50
- gnutls_auth_client_get_type @97 rva 0x2bd80
- gnutls_auth_get_type @98 rva 0x2bd50
- gnutls_auth_server_get_type @99 rva 0x2bd70
- gnutls_base64_decode2 @100 rva 0x29770
- gnutls_base64_encode2 @101 rva 0x297d0
- gnutls_buffer_append_data @102 rva 0x3e7f0
- gnutls_bye @103 rva 0x5070
- gnutls_calloc @104 rva 0x162508
- gnutls_certificate_activation_time_peers @105 rva 0x5a540
- gnutls_certificate_allocate_credentials @106 rva 0x34fb0
- gnutls_certificate_client_get_request_status @107 rva 0x594a0
- gnutls_certificate_expiration_time_peers @108 rva 0x5a3d0
- gnutls_certificate_free_ca_names @109 rva 0x34ed0
- gnutls_certificate_free_cas @110 rva 0x34e10
- gnutls_certificate_free_credentials @111 rva 0x34f00
- gnutls_certificate_free_crls @112 rva 0x468f0
- gnutls_certificate_free_keys @113 rva 0x34cb0
- gnutls_certificate_get_crt_raw @114 rva 0x34e30
- gnutls_certificate_get_issuer @115 rva 0x34e20
- gnutls_certificate_get_ocsp_expiration @116 rva 0x63800
- gnutls_certificate_get_openpgp_crt @117 rva 0x5b1f0
- gnutls_certificate_get_openpgp_key @118 rva 0x5b1e0
- gnutls_certificate_get_ours @119 rva 0x59340
- gnutls_certificate_get_peers @120 rva 0x59410
- gnutls_certificate_get_peers_subkey_id @121 rva 0x5b300
- gnutls_certificate_get_trust_list @122 rva 0x459b0
- gnutls_certificate_get_verify_flags @123 rva 0x594e0
- gnutls_certificate_get_x509_crt @124 rva 0x457f0
- gnutls_certificate_get_x509_key @125 rva 0x45780
- gnutls_certificate_send_x509_rdn_sequence @126 rva 0x434f0
- gnutls_certificate_server_set_request @127 rva 0x35050
- gnutls_certificate_set_dh_params @128 rva 0x35ed0
- gnutls_certificate_set_flags @129 rva 0x594c0
- gnutls_certificate_set_key @130 rva 0x35430
- gnutls_certificate_set_known_dh_params @131 rva 0x35f30
- gnutls_certificate_set_ocsp_status_request_file @132 rva 0x637e0
- gnutls_certificate_set_ocsp_status_request_file2 @133 rva 0x636c0
- gnutls_certificate_set_ocsp_status_request_function @134 rva 0x62e80
- gnutls_certificate_set_ocsp_status_request_function2 @135 rva 0x62e90
- gnutls_certificate_set_ocsp_status_request_mem @136 rva 0x62f00
- gnutls_certificate_set_openpgp_key @137 rva 0x5b1d0
- gnutls_certificate_set_openpgp_key_file @138 rva 0x5b200
- gnutls_certificate_set_openpgp_key_file2 @139 rva 0x5b220
- gnutls_certificate_set_openpgp_key_mem @140 rva 0x5b210
- gnutls_certificate_set_openpgp_key_mem2 @141 rva 0x5b230
- gnutls_certificate_set_openpgp_keyring_file @142 rva 0x5b250
- gnutls_certificate_set_openpgp_keyring_mem @143 rva 0x5b240
- gnutls_certificate_set_params_function @144 rva 0x594b0
- gnutls_certificate_set_pin_function @145 rva 0x46900
- gnutls_certificate_set_rawpk_key_file @146 rva 0x64ab0
- gnutls_certificate_set_rawpk_key_mem @147 rva 0x64410
- gnutls_certificate_set_retrieve_function @148 rva 0x35060
- gnutls_certificate_set_retrieve_function2 @149 rva 0x35080
- gnutls_certificate_set_retrieve_function3 @150 rva 0x350a0
- gnutls_certificate_set_trust_list @151 rva 0x45980
- gnutls_certificate_set_verify_flags @152 rva 0x594d0
- gnutls_certificate_set_verify_function @153 rva 0x350b0
- gnutls_certificate_set_verify_limits @154 rva 0x594f0
- gnutls_certificate_set_x509_crl @155 rva 0x46290
- gnutls_certificate_set_x509_crl_file @156 rva 0x46400
- gnutls_certificate_set_x509_crl_mem @157 rva 0x46250
- gnutls_certificate_set_x509_key @158 rva 0x453e0
- gnutls_certificate_set_x509_key_file @159 rva 0x45fc0
- gnutls_certificate_set_x509_key_file2 @160 rva 0x459c0
- gnutls_certificate_set_x509_key_mem @161 rva 0x453c0
- gnutls_certificate_set_x509_key_mem2 @162 rva 0x45210
- gnutls_certificate_set_x509_simple_pkcs12_file @163 rva 0x46810
- gnutls_certificate_set_x509_simple_pkcs12_mem @164 rva 0x46440
- gnutls_certificate_set_x509_system_trust @165 rva 0x46230
- gnutls_certificate_set_x509_trust @166 rva 0x46010
- gnutls_certificate_set_x509_trust_dir @167 rva 0x46200
- gnutls_certificate_set_x509_trust_file @168 rva 0x461d0
- gnutls_certificate_set_x509_trust_mem @169 rva 0x45fe0
- gnutls_certificate_type_get @170 rva 0x41da0
- gnutls_certificate_type_get2 @171 rva 0x41dc0
- gnutls_certificate_type_get_id @172 rva 0x116250
- gnutls_certificate_type_get_name @173 rva 0x116230
- gnutls_certificate_type_list @174 rva 0x1162b0
- gnutls_certificate_verification_profile_get_id @175 rva 0x3de10
- gnutls_certificate_verification_profile_get_name @176 rva 0x3de70
- gnutls_certificate_verification_status_print @177 rva 0x35b20
- gnutls_certificate_verify_peers @178 rva 0x5a280
- gnutls_certificate_verify_peers2 @179 rva 0x5a360
- gnutls_certificate_verify_peers3 @180 rva 0x5a370
- gnutls_check_version @181 rva 0x367a0
- gnutls_cipher_add_auth @182 rva 0x47e80
- gnutls_cipher_decrypt @183 rva 0x48090
- gnutls_cipher_decrypt2 @184 rva 0x48190
- gnutls_cipher_decrypt3 @185 rva 0x48640
- gnutls_cipher_deinit @186 rva 0x486d0
- gnutls_cipher_encrypt @187 rva 0x48020
- gnutls_cipher_encrypt2 @188 rva 0x48120
- gnutls_cipher_encrypt3 @189 rva 0x48220
- gnutls_cipher_get @190 rva 0x41c20
- gnutls_cipher_get_block_size @191 rva 0x116350
- gnutls_cipher_get_id @192 rva 0x116440
- gnutls_cipher_get_iv_size @193 rva 0x1163b0
- gnutls_cipher_get_key_size @194 rva 0x1163e0
- gnutls_cipher_get_name @195 rva 0x116410
- gnutls_cipher_get_tag_size @196 rva 0x116380
- gnutls_cipher_init @197 rva 0x47c50
- gnutls_cipher_list @198 rva 0x1164b0
- gnutls_cipher_self_test @199 rva 0x5e1e0
- gnutls_cipher_set_iv @200 rva 0x47f20

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
