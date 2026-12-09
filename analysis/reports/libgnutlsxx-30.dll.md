# libgnutlsxx-30.dll

## Identity

- path: `./Minecraft26.63GDK/libgnutlsxx-30.dll`
- size: 55444 bytes
- sha256: `1ea13715e463fb5ed2d2e9ac227ed38fe3dcc7bcdc8eb692a4fdfc5f34bf231c`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x251a90000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783321993
- TLS: true
- TLS callbacks: 0x2da0, 0x2d80
- x64 exception-directory functions: 200
- relocation blocks (approx): 23

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x3070 | 0x400 | 0x3200 | XR |
| .data | 0x5000 | 0x90 | 0x3600 | 0x200 | RW |
| .rdata | 0x6000 | 0xec8 | 0x3800 | 0x1000 | R |
| .pdata | 0x7000 | 0x960 | 0x4800 | 0xa00 | R |
| .xdata | 0x8000 | 0x6ac | 0x5200 | 0x800 | R |
| .bss | 0x9000 | 0x130 | 0x0 | 0x0 | RW |
| .edata | 0xa000 | 0x30a3 | 0x5a00 | 0x3200 | R |
| .idata | 0xe000 | 0x2278 | 0x8c00 | 0x2400 | R |
| .tls | 0x11000 | 0x10 | 0xb000 | 0x200 | RW |
| .reloc | 0x12000 | 0xec | 0xb200 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libgnutls-30.dll | 128 | no |
| libgcc_s_seh-1.dll | 1 | no |
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 15 | no |
| libstdc++-6.dll | 13 | no |

## Exports

- _ZN6gnutls11credentials7set_ptrEPv @1 rva 0x25a0
- _ZN6gnutls11credentialsC1E25gnutls_credentials_type_t @2 rva 0x2560
- _ZN6gnutls11credentialsC2E25gnutls_credentials_type_t @3 rva 0x2560
- _ZN6gnutls11credentialsD0Ev @4 rva 0x3e60
- _ZN6gnutls11credentialsD1Ev @5 rva 0x3e70
- _ZN6gnutls14client_session15set_server_nameE25gnutls_server_name_type_tPKvy @6 rva 0x1d30
- _ZN6gnutls14client_session15set_verify_certEPKcj @7 rva 0x1d20
- _ZN6gnutls14client_session18get_request_statusEv @8 rva 0x1d50
- _ZN6gnutls14client_sessionC1Ei @9 rva 0x1ce0
- _ZN6gnutls14client_sessionC1Ev @10 rva 0x1ca0
- _ZN6gnutls14client_sessionC2Ei @11 rva 0x1ce0
- _ZN6gnutls14client_sessionC2Ev @12 rva 0x1ca0
- _ZN6gnutls14client_sessionD0Ev @13 rva 0x1400
- _ZN6gnutls14client_sessionD1Ev @14 rva 0x1380
- _ZN6gnutls14client_sessionD2Ev @15 rva 0x1380
- _ZN6gnutls14server_session11rehandshakeEv @16 rva 0x18b0
- _ZN6gnutls14server_session23set_certificate_requestE28gnutls_certificate_request_t @17 rva 0x2020
- _ZN6gnutls14server_session23set_db_cache_expirationEj @18 rva 0x1e00
- _ZN6gnutls14server_session6set_dbERKNS_2DBE @19 rva 0x1db0
- _ZN6gnutls14server_sessionC1Ei @20 rva 0x1870
- _ZN6gnutls14server_sessionC1Ev @21 rva 0x1830
- _ZN6gnutls14server_sessionC2Ei @22 rva 0x1870
- _ZN6gnutls14server_sessionC2Ev @23 rva 0x1830
- _ZN6gnutls14server_sessionD0Ev @24 rva 0x13d0
- _ZN6gnutls14server_sessionD1Ev @25 rva 0x1360
- _ZN6gnutls14server_sessionD2Ev @26 rva 0x1360
- _ZN6gnutls22psk_client_credentials15set_credentialsEPKcRK14gnutls_datum_t20gnutls_psk_key_flags @27 rva 0x2530
- _ZN6gnutls22psk_client_credentials24set_credentials_functionEPFiP18gnutls_session_intPPcP14gnutls_datum_tE @28 rva 0x2550
- _ZN6gnutls22psk_client_credentialsC1Ev @29 rva 0x24e0
- _ZN6gnutls22psk_client_credentialsC2Ev @30 rva 0x24e0
- _ZN6gnutls22psk_client_credentialsD0Ev @31 rva 0x1750
- _ZN6gnutls22psk_client_credentialsD1Ev @32 rva 0x1730
- _ZN6gnutls22psk_client_credentialsD2Ev @33 rva 0x1730
- _ZN6gnutls22psk_server_credentials13set_dh_paramsERKNS_9dh_paramsE @34 rva 0x24c0
- _ZN6gnutls22psk_server_credentials19set_params_functionEPFiP18gnutls_session_int20gnutls_params_type_tP16gnutls_params_stE @35 rva 0x24d0
- _ZN6gnutls22psk_server_credentials20set_credentials_fileEPKc @36 rva 0x2490
- _ZN6gnutls22psk_server_credentials24set_credentials_functionEPFiP18gnutls_session_intPKcP14gnutls_datum_tE @37 rva 0x24b0
- _ZN6gnutls22psk_server_credentialsC1Ev @38 rva 0x2440
- _ZN6gnutls22psk_server_credentialsC2Ev @39 rva 0x2440
- _ZN6gnutls22psk_server_credentialsD0Ev @40 rva 0x1700
- _ZN6gnutls22psk_server_credentialsD1Ev @41 rva 0x16e0
- _ZN6gnutls22psk_server_credentialsD2Ev @42 rva 0x16e0
- _ZN6gnutls22srp_client_credentials15set_credentialsEPKcS2_ @43 rva 0x23e0
- _ZN6gnutls22srp_client_credentials24set_credentials_functionEPFiP18gnutls_session_intPPcS4_E @44 rva 0x2430
- _ZN6gnutls22srp_client_credentialsC1Ev @45 rva 0x2390
- _ZN6gnutls22srp_client_credentialsC2Ev @46 rva 0x2390
- _ZN6gnutls22srp_client_credentialsD0Ev @47 rva 0x16b0
- _ZN6gnutls22srp_client_credentialsD1Ev @48 rva 0x1690
- _ZN6gnutls22srp_client_credentialsD2Ev @49 rva 0x1690
- _ZN6gnutls22srp_server_credentials20set_credentials_fileEPKcS2_ @50 rva 0x2400
- _ZN6gnutls22srp_server_credentials24set_credentials_functionEPFiP18gnutls_session_intPKcP14gnutls_datum_tS6_S6_S6_E @51 rva 0x2420
- _ZN6gnutls22srp_server_credentialsC1Ev @52 rva 0x2340
- _ZN6gnutls22srp_server_credentialsC2Ev @53 rva 0x2340
- _ZN6gnutls22srp_server_credentialsD0Ev @54 rva 0x1660
- _ZN6gnutls22srp_server_credentialsD1Ev @55 rva 0x1640
- _ZN6gnutls22srp_server_credentialsD2Ev @56 rva 0x1640
- _ZN6gnutls23anon_client_credentialsC1Ev @57 rva 0x2130
- _ZN6gnutls23anon_client_credentialsC2Ev @58 rva 0x2130
- _ZN6gnutls23anon_client_credentialsD0Ev @59 rva 0x1610
- _ZN6gnutls23anon_client_credentialsD1Ev @60 rva 0x15f0
- _ZN6gnutls23anon_client_credentialsD2Ev @61 rva 0x15f0
- _ZN6gnutls23anon_server_credentials13set_dh_paramsERKNS_9dh_paramsE @62 rva 0x2110
- _ZN6gnutls23anon_server_credentials19set_params_functionEPFiP18gnutls_session_int20gnutls_params_type_tP16gnutls_params_stE @63 rva 0x2120
- _ZN6gnutls23anon_server_credentialsC1Ev @64 rva 0x20c0
- _ZN6gnutls23anon_server_credentialsC2Ev @65 rva 0x20c0
- _ZN6gnutls23anon_server_credentialsD0Ev @66 rva 0x15c0
- _ZN6gnutls23anon_server_credentialsD1Ev @67 rva 0x15a0
- _ZN6gnutls23anon_server_credentialsD2Ev @68 rva 0x15a0
- _ZN6gnutls23certificate_credentials12set_x509_crlEPP19gnutls_x509_crl_inti @69 rva 0x2310
- _ZN6gnutls23certificate_credentials12set_x509_crlERK14gnutls_datum_t21gnutls_x509_crt_fmt_t @70 rva 0x2250
- _ZN6gnutls23certificate_credentials12set_x509_keyEPP19gnutls_x509_crt_intiP23gnutls_x509_privkey_int @71 rva 0x22d0
- _ZN6gnutls23certificate_credentials12set_x509_keyERK14gnutls_datum_tS3_21gnutls_x509_crt_fmt_t @72 rva 0x2290
- _ZN6gnutls23certificate_credentials13free_ca_namesEv @73 rva 0x21a0
- _ZN6gnutls23certificate_credentials13set_dh_paramsERKNS_9dh_paramsE @74 rva 0x21c0
- _ZN6gnutls23certificate_credentials14set_x509_trustEPP19gnutls_x509_crt_inti @75 rva 0x22f0
- _ZN6gnutls23certificate_credentials14set_x509_trustERK14gnutls_datum_t21gnutls_x509_crt_fmt_t @76 rva 0x2210
- _ZN6gnutls23certificate_credentials16set_verify_flagsEj @77 rva 0x21d0
- _ZN6gnutls23certificate_credentials17set_verify_limitsEjj @78 rva 0x21e0
- _ZN6gnutls23certificate_credentials17set_x509_crl_fileEPKc21gnutls_x509_crt_fmt_t @79 rva 0x2230
- _ZN6gnutls23certificate_credentials17set_x509_key_fileEPKcS2_21gnutls_x509_crt_fmt_t @80 rva 0x2270
- _ZN6gnutls23certificate_credentials19set_x509_trust_fileEPKc21gnutls_x509_crt_fmt_t @81 rva 0x21f0
- _ZN6gnutls23certificate_credentials21set_retrieve_functionEPFiP18gnutls_session_intPK14gnutls_datum_tiPK21gnutls_pk_algorithm_tiP15gnutls_retr2_stE @82 rva 0x2330
- _ZN6gnutls23certificate_credentials22set_simple_pkcs12_fileEPKc21gnutls_x509_crt_fmt_tS2_ @83 rva 0x22b0
- _ZN6gnutls23certificate_credentials8free_casEv @84 rva 0x2190
- _ZN6gnutls23certificate_credentials9free_crlsEv @85 rva 0x21b0
- _ZN6gnutls23certificate_credentials9free_keysEv @86 rva 0x2180
- _ZN6gnutls23certificate_credentialsC1Ev @87 rva 0x2060
- _ZN6gnutls23certificate_credentialsC2Ev @88 rva 0x2060
- _ZN6gnutls23certificate_credentialsD0Ev @89 rva 0x1570
- _ZN6gnutls23certificate_credentialsD1Ev @90 rva 0x1550
- _ZN6gnutls23certificate_credentialsD2Ev @91 rva 0x1550
- _ZN6gnutls30certificate_server_credentials19set_params_functionEPFiP18gnutls_session_int20gnutls_params_type_tP16gnutls_params_stE @92 rva 0x20b0
- _ZN6gnutls7session10send_alertE20gnutls_alert_level_t26gnutls_alert_description_t @93 rva 0x18e0
- _ZN6gnutls7session12set_max_sizeEy @94 rva 0x1a10
- _ZN6gnutls7session12set_priorityEP18gnutls_priority_st @95 rva 0x1af0
- _ZN6gnutls7session12set_priorityEPKcPS2_ @96 rva 0x1ad0
- _ZN6gnutls7session12set_user_ptrEPv @97 rva 0x1f40
- _ZN6gnutls7session15set_credentialsERKNS_11credentialsE @98 rva 0x1e70
- _ZN6gnutls7session17clear_credentialsEv @99 rva 0x1e60
- _ZN6gnutls7session17send_openpgp_certE27gnutls_openpgp_crt_status_t @100 rva 0x1f60
- _ZN6gnutls7session17set_dh_prime_bitsEj @101 rva 0x1f70
- _ZN6gnutls7session17set_transport_ptrEPv @102 rva 0x1ec0
- _ZN6gnutls7session17set_transport_ptrEPvS1_ @103 rva 0x1ed0
- _ZN6gnutls7session19set_transport_lowatEy @104 rva 0x3fb6
- _ZN6gnutls7session22send_appropriate_alertEi @105 rva 0x1900
- _ZN6gnutls7session22set_private_extensionsEb @106 rva 0x1970
- _ZN6gnutls7session27set_transport_pull_functionEPFxPvS1_yE @107 rva 0x1f20
- _ZN6gnutls7session27set_transport_push_functionEPFxPvPKvyE @108 rva 0x1f00
- _ZN6gnutls7session31set_max_handshake_packet_lengthEy @109 rva 0x1e50
- _ZN6gnutls7session31set_transport_vec_push_functionEPFxPvPK8giovec_tiE @110 rva 0x1f10
- _ZN6gnutls7session35set_transport_pull_timeout_functionEPFiPvjE @111 rva 0x1f30
- _ZN6gnutls7session3byeE22gnutls_close_request_t @112 rva 0x17f0
- _ZN6gnutls7session3prfEyPKciyS2_yPc @113 rva 0x1a40
- _ZN6gnutls7session3ptrEv @114 rva 0x17e0
- _ZN6gnutls7session4recvEPvy @115 rva 0x19c0
- _ZN6gnutls7session4sendEPKvy @116 rva 0x19a0
- _ZN6gnutls7session7prf_rawEyPKcyS2_yPc @117 rva 0x1a90
- _ZN6gnutls7session8set_dataEPKvy @118 rva 0x1b20
- _ZN6gnutls7session9handshakeEv @119 rva 0x1810
- _ZN6gnutls7sessionC1Ej @120 rva 0x17b0
- _ZN6gnutls7sessionC2Ej @121 rva 0x17b0
- _ZN6gnutls7sessionD0Ev @122 rva 0x13a0
- _ZN6gnutls7sessionD1Ev @123 rva 0x1340
- _ZN6gnutls7sessionD2Ev @124 rva 0x1340
- _ZN6gnutls9dh_params10export_rawER14gnutls_datum_tS2_ @125 rva 0x2690
- _ZN6gnutls9dh_params10import_rawERK14gnutls_datum_tS3_ @126 rva 0x2610
- _ZN6gnutls9dh_params12export_pkcs3E21gnutls_x509_crt_fmt_tPhPy @127 rva 0x2670
- _ZN6gnutls9dh_params12import_pkcs3ERK14gnutls_datum_t21gnutls_x509_crt_fmt_t @128 rva 0x2630
- _ZN6gnutls9dh_params8generateEj @129 rva 0x2650
- _ZN6gnutls9dh_paramsC1Ev @130 rva 0x25d0
- _ZN6gnutls9dh_paramsC2Ev @131 rva 0x25d0
- _ZN6gnutls9dh_paramsD1Ev @132 rva 0x25f0
- _ZN6gnutls9dh_paramsD2Ev @133 rva 0x25f0
- _ZN6gnutls9dh_paramsaSERKS0_ @134 rva 0x26c0
- _ZN6gnutls9exception8get_codeEv @135 rva 0x25c0
- _ZN6gnutls9exceptionC1Ei @136 rva 0x25b0
- _ZN6gnutls9exceptionC2Ei @137 rva 0x25b0
- _ZN6gnutls9exceptionD0Ev @138 rva 0x3e80
- _ZN6gnutls9exceptionD1Ev @139 rva 0x3eb0
- _ZNK6gnutls11credentials3ptrEv @140 rva 0x2590
- _ZNK6gnutls11credentials8get_typeEv @141 rva 0x2580
- _ZNK6gnutls14server_session14db_check_entryERK14gnutls_datum_t @142 rva 0x1e20
- _ZNK6gnutls14server_session15get_server_nameEPvPyPjj @143 rva 0x1d80
- _ZNK6gnutls14server_session16get_psk_usernameEv @144 rva 0x1eb0
- _ZNK6gnutls14server_session16get_srp_usernameEv @145 rva 0x1ea0
- _ZNK6gnutls14server_session9db_removeEv @146 rva 0x1e10
- _ZNK6gnutls7session10get_cipherEv @147 rva 0x1920
- _ZNK6gnutls7session10is_resumedEv @148 rva 0x1bb0
- _ZNK6gnutls7session12get_dh_groupER14gnutls_datum_tS2_ @149 rva 0x1fe0
- _ZNK6gnutls7session12get_max_sizeEv @150 rva 0x1a00
- _ZNK6gnutls7session12get_user_ptrEv @151 rva 0x1f50
- _ZNK6gnutls7session13check_pendingEv @152 rva 0x1a30
- _ZNK6gnutls7session13get_auth_typeEv @153 rva 0x2030
- _ZNK6gnutls7session13get_dh_pubkeyER14gnutls_datum_t @154 rva 0x2000
- _ZNK6gnutls7session15get_compressionEv @155 rva 0x1950
- _ZNK6gnutls7session17get_dh_prime_bitsEv @156 rva 0x1fc0
- _ZNK6gnutls7session17get_transport_ptrERPvS2_ @157 rva 0x1ef0
- _ZNK6gnutls7session17get_transport_ptrEv @158 rva 0x1ee0
- _ZNK6gnutls7session18get_dh_secret_bitsEv @159 rva 0x1f80
- _ZNK6gnutls7session19get_our_certificateER14gnutls_datum_t @160 rva 0x1c00
- _ZNK6gnutls7session20get_certificate_typeEv @161 rva 0x1960
- _ZNK6gnutls7session20get_client_auth_typeEv @162 rva 0x2050
- _ZNK6gnutls7session20get_protocol_versionEv @163 rva 0x1b10
- _ZNK6gnutls7session20get_record_directionEv @164 rva 0x19e0
- _ZNK6gnutls7session20get_server_auth_typeEv @165 rva 0x2040
- _ZNK6gnutls7session21get_handshake_last_inEv @166 rva 0x1990
- _ZNK6gnutls7session21get_peers_certificateEPPK14gnutls_datum_tPj @167 rva 0x1bd0
- _ZNK6gnutls7session21get_peers_certificateERSt6vectorI14gnutls_datum_tSaIS2_EE @168 rva 0x2780
- _ZNK6gnutls7session22get_handshake_last_outEv @169 rva 0x1980
- _ZNK6gnutls7session24get_dh_peers_public_bitsEv @170 rva 0x1fa0
- _ZNK6gnutls7session24verify_peers_certificateERj @171 rva 0x1c80
- _ZNK6gnutls7session37get_peers_certificate_activation_timeEv @172 rva 0x1c60
- _ZNK6gnutls7session37get_peers_certificate_expiration_timeEv @173 rva 0x1c70
- _ZNK6gnutls7session6get_idEPvPy @174 rva 0x1b90
- _ZNK6gnutls7session6get_kxEv @175 rva 0x1930
- _ZNK6gnutls7session7get_macEv @176 rva 0x1940
- _ZNK6gnutls7session8get_dataEP18gnutls_session_intR14gnutls_datum_t @177 rva 0x1b60
- _ZNK6gnutls7session8get_dataEPvPy @178 rva 0x1b40
- _ZNK6gnutls7session9get_alertEv @179 rva 0x18d0
- _ZNK6gnutls9dh_params12get_params_tEv @180 rva 0x26b0
- _ZNK6gnutls9exception4whatEv @181 rva 0x1780
- _ZNSt6vectorI14gnutls_datum_tSaIS0_EE17_M_realloc_appendIJRKS0_EEEvDpOT_ @182 rva 0x3ec0
- _ZTIN6gnutls11credentialsE @183 rva 0x6360
- _ZTIN6gnutls11noncopyableE @184 rva 0x6390
- _ZTIN6gnutls14client_sessionE @185 rva 0x63a0
- _ZTIN6gnutls14server_sessionE @186 rva 0x63c0
- _ZTIN6gnutls22psk_client_credentialsE @187 rva 0x63e0
- _ZTIN6gnutls22psk_server_credentialsE @188 rva 0x6400
- _ZTIN6gnutls22srp_client_credentialsE @189 rva 0x6420
- _ZTIN6gnutls22srp_server_credentialsE @190 rva 0x6440
- _ZTIN6gnutls23anon_client_credentialsE @191 rva 0x6460
- _ZTIN6gnutls23anon_server_credentialsE @192 rva 0x6480
- _ZTIN6gnutls23certificate_credentialsE @193 rva 0x64a0
- _ZTIN6gnutls7sessionE @194 rva 0x64c0
- _ZTIN6gnutls9exceptionE @195 rva 0x64f0
- _ZTISt9exception @196 rva 0x6510
- _ZTSN6gnutls11credentialsE @197 rva 0x6520
- _ZTSN6gnutls11noncopyableE @198 rva 0x6540
- _ZTSN6gnutls14client_sessionE @199 rva 0x6560
- _ZTSN6gnutls14server_sessionE @200 rva 0x6580

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
