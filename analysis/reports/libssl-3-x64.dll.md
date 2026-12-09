# libssl-3-x64.dll

## Identity

- path: `./Minecraft26.63GDK/libssl-3-x64.dll`
- size: 994446 bytes
- sha256: `b0aaaab67558716ea8cb03516d0e83ab92d1c0e3ddfc774c466032053f8b2331`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x29a190000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1781053609
- TLS: true
- TLS callbacks: 0xad210, 0xad1f0
- x64 exception-directory functions: 2578
- relocation blocks (approx): 533

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xad510 | 0x400 | 0xad600 | XR |
| .data | 0xaf000 | 0x37d0 | 0xada00 | 0x3800 | RW |
| .rdata | 0xb3000 | 0x1fe50 | 0xb1200 | 0x20000 | R |
| .pdata | 0xd3000 | 0x78d8 | 0xd1200 | 0x7a00 | R |
| .xdata | 0xdb000 | 0x5c6c | 0xd8c00 | 0x5e00 | R |
| .bss | 0xe1000 | 0x150 | 0x0 | 0x0 | RW |
| .edata | 0xe2000 | 0x4e78 | 0xdea00 | 0x5000 | R |
| .idata | 0xe7000 | 0x69f8 | 0xe3a00 | 0x6a00 | R |
| .tls | 0xee000 | 0x10 | 0xea400 | 0x200 | RW |
| .rsrc | 0xef000 | 0x3a8 | 0xea600 | 0x400 | R |
| .reloc | 0xf0000 | 0x14d8 | 0xeaa00 | 0x1600 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libcrypto-3-x64.dll | 573 | no |
| KERNEL32.dll | 32 | no |
| msvcrt.dll | 31 | no |
| WS2_32.dll | 15 | no |

## Exports

- BIO_f_ssl @1 rva 0x4440
- BIO_new_buffer_ssl_connect @2 rva 0x45a0
- BIO_new_ssl @3 rva 0x4450
- BIO_new_ssl_connect @4 rva 0x44d0
- BIO_ssl_copy_session_id @5 rva 0x4660
- BIO_ssl_shutdown @6 rva 0x46e0
- DTLS_client_method @7 rva 0x6650
- DTLS_get_data_mtu @8 rva 0x5e80
- DTLS_method @9 rva 0x65e0
- DTLS_server_method @10 rva 0x6610
- DTLS_set_timer_cb @11 rva 0x5f80
- DTLSv1_2_client_method @12 rva 0x6710
- DTLSv1_2_method @13 rva 0x66f0
- DTLSv1_2_server_method @14 rva 0x6700
- DTLSv1_client_method @15 rva 0x6740
- DTLSv1_listen @16 rva 0x5110
- DTLSv1_method @17 rva 0x6720
- DTLSv1_server_method @18 rva 0x6730
- ERR_load_SSL_strings @19 rva 0x151e0
- OPENSSL_cipher_name @20 rva 0x13190
- OPENSSL_init_ssl @21 rva 0x15210
- OSSL_QUIC_client_method @22 rva 0x566f0
- OSSL_QUIC_client_thread_method @23 rva 0x56700
- OSSL_QUIC_server_method @24 rva 0x56710
- OSSL_default_cipher_list @25 rva 0x13880
- OSSL_default_ciphersuites @26 rva 0x13890
- PEM_read_SSL_SESSION @27 rva 0x2ad40
- PEM_read_bio_SSL_SESSION @28 rva 0x2ad10
- PEM_write_SSL_SESSION @29 rva 0x2adc0
- PEM_write_bio_SSL_SESSION @30 rva 0x2ad70
- SRP_Calc_A_param @31 rva 0x3cf90
- SSL_CIPHER_description @32 rva 0x12b40
- SSL_CIPHER_find @33 rva 0x134b0
- SSL_CIPHER_get_auth_nid @34 rva 0x13570
- SSL_CIPHER_get_bits @35 rva 0x131c0
- SSL_CIPHER_get_cipher_nid @36 rva 0x134d0
- SSL_CIPHER_get_digest_nid @37 rva 0x13510
- SSL_CIPHER_get_handshake_digest @38 rva 0x135d0
- SSL_CIPHER_get_id @39 rva 0x131e0
- SSL_CIPHER_get_kx_nid @40 rva 0x13540
- SSL_CIPHER_get_name @41 rva 0x13150
- SSL_CIPHER_get_protocol_id @42 rva 0x131f0
- SSL_CIPHER_get_version @43 rva 0x13120
- SSL_CIPHER_is_aead @44 rva 0x13610
- SSL_CIPHER_standard_name @45 rva 0x13170
- SSL_COMP_add_compression_method @46 rva 0x132c0
- SSL_COMP_get0_name @47 rva 0x13460
- SSL_COMP_get_compression_methods @48 rva 0x13270
- SSL_COMP_get_id @49 rva 0x13470
- SSL_COMP_get_name @50 rva 0x13440
- SSL_COMP_set0_compression_methods @51 rva 0x13290
- SSL_CONF_CTX_clear_flags @52 rva 0x14f80
- SSL_CONF_CTX_finish @53 rva 0x14dc0
- SSL_CONF_CTX_free @54 rva 0x14f10
- SSL_CONF_CTX_new @55 rva 0x14da0
- SSL_CONF_CTX_set1_prefix @56 rva 0x14f90
- SSL_CONF_CTX_set_flags @57 rva 0x14f70
- SSL_CONF_CTX_set_ssl @58 rva 0x15030
- SSL_CONF_CTX_set_ssl_ctx @59 rva 0x15110
- SSL_CONF_cmd @60 rva 0x14a10
- SSL_CONF_cmd_argv @61 rva 0x14c40
- SSL_CONF_cmd_value_type @62 rva 0x14d50
- SSL_CTX_SRP_CTX_free @63 rva 0x3bea0
- SSL_CTX_SRP_CTX_init @64 rva 0x3c350
- SSL_CTX_add1_to_CA_list @65 rva 0xea60
- SSL_CTX_add_client_CA @66 rva 0xeac0
- SSL_CTX_add_client_custom_ext @67 rva 0x8bb70
- SSL_CTX_add_custom_ext @68 rva 0x8bbb0
- SSL_CTX_add_server_custom_ext @69 rva 0x8bb30
- SSL_CTX_add_session @70 rva 0x292a0
- SSL_CTX_callback_ctrl @71 rva 0x1c130
- SSL_CTX_check_private_key @72 rva 0x1a480
- SSL_CTX_clear_options @73 rva 0x21330
- SSL_CTX_compress_certs @74 rva 0x10420
- SSL_CTX_config @75 rva 0x25190
- SSL_CTX_ct_is_enabled @76 rva 0x22120
- SSL_CTX_ctrl @77 rva 0x1be30
- SSL_CTX_dane_clear_flags @78 rva 0x18a00
- SSL_CTX_dane_enable @79 rva 0x188e0
- SSL_CTX_dane_mtype_set @80 rva 0x18d30
- SSL_CTX_dane_set_flags @81 rva 0x189f0
- SSL_CTX_enable_ct @82 rva 0x22360
- SSL_CTX_flush_sessions @83 rva 0x2aa10
- SSL_CTX_flush_sessions_ex @84 rva 0x2a900
- SSL_CTX_free @85 rva 0x1d0e0
- SSL_CTX_get0_CA_list @86 rva 0xe810
- SSL_CTX_get0_certificate @87 rva 0x1f370
- SSL_CTX_get0_client_cert_type @88 rva 0x24db0
- SSL_CTX_get0_ctlog_store @89 rva 0x22530
- SSL_CTX_get0_param @90 rva 0x18fe0
- SSL_CTX_get0_privatekey @91 rva 0x1f390
- SSL_CTX_get0_security_ex_data @92 rva 0x21160
- SSL_CTX_get0_server_cert_type @93 rva 0x24de0
- SSL_CTX_get1_compressed_cert @94 rva 0x10500
- SSL_CTX_get_cert_store @95 rva 0x200e0
- SSL_CTX_get_ciphers @96 rva 0x1c3d0
- SSL_CTX_get_client_CA_list @97 rva 0xe8c0
- SSL_CTX_get_client_cert_cb @98 rva 0x2ac10
- SSL_CTX_get_default_passwd_cb @99 rva 0x1d130
- SSL_CTX_get_default_passwd_cb_userdata @100 rva 0x1d140
- SSL_CTX_get_domain_flags @101 rva 0x24880
- SSL_CTX_get_ex_data @102 rva 0x200d0
- SSL_CTX_get_info_callback @103 rva 0x2abf0
- SSL_CTX_get_keylog_callback @104 rva 0x22bd0
- SSL_CTX_get_max_early_data @105 rva 0x23570
- SSL_CTX_get_num_tickets @106 rva 0x20db0
- SSL_CTX_get_options @107 rva 0x21170
- SSL_CTX_get_quiet_shutdown @108 rva 0x1f600
- SSL_CTX_get_record_padding_callback_arg @109 rva 0x20960
- SSL_CTX_get_recv_max_early_data @110 rva 0x23600
- SSL_CTX_get_security_callback @111 rva 0x21140
- SSL_CTX_get_security_level @112 rva 0x21120
- SSL_CTX_get_ssl_method @113 rva 0x1df40
- SSL_CTX_get_timeout @114 rva 0x2a700
- SSL_CTX_get_verify_callback @115 rva 0x19fa0
- SSL_CTX_get_verify_depth @116 rva 0x19f90
- SSL_CTX_get_verify_mode @117 rva 0x19f80
- SSL_CTX_has_client_custom_ext @118 rva 0x8b700
- SSL_CTX_load_verify_dir @119 rva 0x1fae0
- SSL_CTX_load_verify_file @120 rva 0x1fac0
- SSL_CTX_load_verify_locations @121 rva 0x1fb10
- SSL_CTX_load_verify_store @122 rva 0x1faf0
- SSL_CTX_new @123 rva 0x1d050
- SSL_CTX_new_ex @124 rva 0x1cfd0
- SSL_CTX_remove_session @125 rva 0x29dd0
- SSL_CTX_sess_get_get_cb @126 rva 0x2abd0
- SSL_CTX_sess_get_new_cb @127 rva 0x2ab90
- SSL_CTX_sess_get_remove_cb @128 rva 0x2abb0
- SSL_CTX_sess_set_get_cb @129 rva 0x2abc0
- SSL_CTX_sess_set_new_cb @130 rva 0x2ab80
- SSL_CTX_sess_set_remove_cb @131 rva 0x2aba0
- SSL_CTX_sessions @132 rva 0x1be20
- SSL_CTX_set0_CA_list @133 rva 0xe7e0
- SSL_CTX_set0_ctlog_store @134 rva 0x22500
- SSL_CTX_set0_security_ex_data @135 rva 0x21150
- SSL_CTX_set0_tmp_dh_pkey @136 rva 0x23e90
- SSL_CTX_set1_cert_comp_preference @137 rva 0x10350
- SSL_CTX_set1_cert_store @138 rva 0x20110
- SSL_CTX_set1_client_cert_type @139 rva 0x24c50
- SSL_CTX_set1_compressed_cert @140 rva 0x10560
- SSL_CTX_set1_param @141 rva 0x18f80
- SSL_CTX_set1_server_cert_type @142 rva 0x24c70
- SSL_CTX_set_allow_early_data_cb @143 rva 0x23af0
- SSL_CTX_set_alpn_protos @144 rva 0x1cb70
- SSL_CTX_set_alpn_select_cb @145 rva 0x1cdc0
- SSL_CTX_set_async_callback @146 rva 0x1a760
- SSL_CTX_set_async_callback_arg @147 rva 0x1a770
- SSL_CTX_set_block_padding @148 rva 0x20a30
- SSL_CTX_set_block_padding_ex @149 rva 0x20970
- SSL_CTX_set_cert_cb @150 rva 0x1d290
- SSL_CTX_set_cert_store @151 rva 0x200f0
- SSL_CTX_set_cert_verify_callback @152 rva 0x1d260
- SSL_CTX_set_cipher_list @153 rva 0x1c3e0
- SSL_CTX_set_ciphersuites @154 rva 0x11df0
- SSL_CTX_set_client_CA_list @155 rva 0xe890
- SSL_CTX_set_client_cert_cb @156 rva 0x2ac00
- SSL_CTX_set_client_cert_engine @157 rva 0x3b970
- SSL_CTX_set_client_hello_cb @158 rva 0x22540
- SSL_CTX_set_cookie_generate_cb @159 rva 0x2ac20
- SSL_CTX_set_cookie_verify_cb @160 rva 0x2ac30
- SSL_CTX_set_ct_validation_callback @161 rva 0x22050
- SSL_CTX_set_ctlog_list_file @162 rva 0x224f0
- SSL_CTX_set_default_ctlog_list_file @163 rva 0x224e0
- SSL_CTX_set_default_passwd_cb @164 rva 0x1d110
- SSL_CTX_set_default_passwd_cb_userdata @165 rva 0x1d120
- SSL_CTX_set_default_read_buffer_len @166 rva 0x74cf0
- SSL_CTX_set_default_verify_dir @167 rva 0x1f970
- SSL_CTX_set_default_verify_file @168 rva 0x1f9d0
- SSL_CTX_set_default_verify_paths @169 rva 0x1f950
- SSL_CTX_set_default_verify_store @170 rva 0x1fa50
- SSL_CTX_set_domain_flags @171 rva 0x247e0
- SSL_CTX_set_ex_data @172 rva 0x200c0
- SSL_CTX_set_generate_session_id @173 rva 0x18250
- SSL_CTX_set_info_callback @174 rva 0x2abe0
- SSL_CTX_set_keylog_callback @175 rva 0x22bc0
- SSL_CTX_set_max_early_data @176 rva 0x23560
- SSL_CTX_set_msg_callback @177 rva 0x208d0
- SSL_CTX_set_new_pending_conn_cb @178 rva 0x22550
- SSL_CTX_set_next_proto_select_cb @179 rva 0x1cb10
- SSL_CTX_set_next_protos_advertised_cb @180 rva 0x1cab0
- SSL_CTX_set_not_resumable_session_callback @181 rva 0x20900
- SSL_CTX_set_num_tickets @182 rva 0x20da0
- SSL_CTX_set_options @183 rva 0x211e0
- SSL_CTX_set_post_handshake_auth @184 rva 0x23790
- SSL_CTX_set_psk_client_callback @185 rva 0x207d0
- SSL_CTX_set_psk_find_session_callback @186 rva 0x20870
- SSL_CTX_set_psk_server_callback @187 rva 0x20820
- SSL_CTX_set_psk_use_session_callback @188 rva 0x208c0
- SSL_CTX_set_purpose @189 rva 0x185d0
- SSL_CTX_set_quiet_shutdown @190 rva 0x1f5f0
- SSL_CTX_set_record_padding_callback @191 rva 0x20940
- SSL_CTX_set_record_padding_callback_arg @192 rva 0x20950
- SSL_CTX_set_recv_max_early_data @193 rva 0x235f0
- SSL_CTX_set_security_callback @194 rva 0x21130
- SSL_CTX_set_security_level @195 rva 0x21110
- SSL_CTX_set_session_id_context @196 rva 0x17e40
- SSL_CTX_set_session_ticket_cb @197 rva 0x23ad0
- SSL_CTX_set_srp_cb_arg @198 rva 0x3d190
- SSL_CTX_set_srp_client_pwd_callback @199 rva 0x3d1b0
- SSL_CTX_set_srp_password @200 rva 0x3d160

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
