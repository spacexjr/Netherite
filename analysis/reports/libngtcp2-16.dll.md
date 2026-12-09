# libngtcp2-16.dll

## Identity

- path: `./Minecraft26.63GDK/libngtcp2-16.dll`
- size: 394195 bytes
- sha256: `f8a4fa2660529b90c892c558b219d01696e967e7dded742e9a862b21ff66dbec`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x33ea70000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1782901518
- TLS: true
- TLS callbacks: 0x49910, 0x498f0
- x64 exception-directory functions: 824
- relocation blocks (approx): 16

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x4fe30 | 0x400 | 0x50000 | XR |
| .data | 0x51000 | 0x120 | 0x50400 | 0x200 | RW |
| .rdata | 0x52000 | 0x82f0 | 0x50600 | 0x8400 | R |
| .pdata | 0x5b000 | 0x26a0 | 0x58a00 | 0x2800 | R |
| .xdata | 0x5e000 | 0x215c | 0x5b200 | 0x2200 | R |
| .bss | 0x61000 | 0xc50 | 0x0 | 0x0 | RW |
| .edata | 0x62000 | 0x1b35 | 0x5d400 | 0x1c00 | R |
| .idata | 0x64000 | 0x708 | 0x5f000 | 0x800 | R |
| .tls | 0x65000 | 0x10 | 0x5f800 | 0x200 | RW |
| .reloc | 0x66000 | 0xa8 | 0x5fa00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 18 | no |
| msvcrt.dll | 31 | no |

## Exports

- ngtcp2_accept @1 rva 0xfd00
- ngtcp2_addr_copy_byte @2 rva 0x44760
- ngtcp2_addr_init @3 rva 0x44720
- ngtcp2_ccerr_default @4 rva 0x12f10
- ngtcp2_ccerr_set_application_error @5 rva 0x130a0
- ngtcp2_ccerr_set_liberr @6 rva 0x12f50
- ngtcp2_ccerr_set_tls_alert @7 rva 0x13080
- ngtcp2_ccerr_set_transport_error @8 rva 0x12f30
- ngtcp2_cid_eq @9 rva 0x3e3f0
- ngtcp2_cid_init @10 rva 0x3e380
- ngtcp2_conn_after_retry @11 rva 0x2c1a0
- ngtcp2_conn_after_retry2 @12 rva 0x2c1b0
- ngtcp2_conn_client_new_versioned @13 rva 0xf4d0
- ngtcp2_conn_continue_handshake @14 rva 0x29380
- ngtcp2_conn_decode_and_set_0rtt_transport_params @15 rva 0x12340
- ngtcp2_conn_decode_and_set_remote_transport_params @16 rva 0x12120
- ngtcp2_conn_del @17 rva 0xf810
- ngtcp2_conn_encode_0rtt_transport_params @18 rva 0x12330
- ngtcp2_conn_encode_0rtt_transport_params2 @19 rva 0x121d0
- ngtcp2_conn_encode_local_transport_params @20 rva 0x12c80
- ngtcp2_conn_encode_local_transport_params2 @21 rva 0x12ca0
- ngtcp2_conn_extend_max_offset @22 rva 0x14190
- ngtcp2_conn_extend_max_stream_offset @23 rva 0x14020
- ngtcp2_conn_extend_max_streams_bidi @24 rva 0x141e0
- ngtcp2_conn_extend_max_streams_uni @25 rva 0x14220
- ngtcp2_conn_get_0rtt_crypto_ctx @26 rva 0x2c090
- ngtcp2_conn_get_0rtt_crypto_ctx2 @27 rva 0x2c0a0
- ngtcp2_conn_get_active_dcid @28 rva 0x2a9b0
- ngtcp2_conn_get_active_dcid2 @29 rva 0x2ab30
- ngtcp2_conn_get_active_dcid3 @30 rva 0x2a680
- ngtcp2_conn_get_ccerr @31 rva 0x2c0e0
- ngtcp2_conn_get_ccerr2 @32 rva 0x2c0f0
- ngtcp2_conn_get_client_chosen_version @33 rva 0x142a0
- ngtcp2_conn_get_client_chosen_version2 @34 rva 0x142b0
- ngtcp2_conn_get_client_initial_dcid @35 rva 0x14280
- ngtcp2_conn_get_client_initial_dcid2 @36 rva 0x14290
- ngtcp2_conn_get_conn_info2_versioned @37 rva 0x14910
- ngtcp2_conn_get_conn_info_versioned @38 rva 0x148f0
- ngtcp2_conn_get_crypto_ctx @39 rva 0x2c040
- ngtcp2_conn_get_crypto_ctx2 @40 rva 0x2c050
- ngtcp2_conn_get_cwnd_left @41 rva 0x2b6d0
- ngtcp2_conn_get_cwnd_left2 @42 rva 0x2b700
- ngtcp2_conn_get_dcid @43 rva 0x14260
- ngtcp2_conn_get_dcid2 @44 rva 0x14270
- ngtcp2_conn_get_expiry @45 rva 0x114c0
- ngtcp2_conn_get_expiry2 @46 rva 0x11220
- ngtcp2_conn_get_handshake_completed @47 rva 0xfca0
- ngtcp2_conn_get_handshake_completed2 @48 rva 0xfcd0
- ngtcp2_conn_get_initial_crypto_ctx @49 rva 0x2be60
- ngtcp2_conn_get_initial_crypto_ctx2 @50 rva 0x2bec0
- ngtcp2_conn_get_local_transport_params @51 rva 0x12c60
- ngtcp2_conn_get_local_transport_params2 @52 rva 0x12c70
- ngtcp2_conn_get_max_data_left @53 rva 0x2b550
- ngtcp2_conn_get_max_data_left2 @54 rva 0x2b560
- ngtcp2_conn_get_max_stream_data_left @55 rva 0x2b570
- ngtcp2_conn_get_max_stream_data_left2 @56 rva 0x2b5a0
- ngtcp2_conn_get_max_tx_udp_payload_size @57 rva 0x2abe0
- ngtcp2_conn_get_max_tx_udp_payload_size2 @58 rva 0x2abf0
- ngtcp2_conn_get_negotiated_version @59 rva 0x142c0
- ngtcp2_conn_get_negotiated_version2 @60 rva 0x142d0
- ngtcp2_conn_get_path @61 rva 0x2abc0
- ngtcp2_conn_get_path2 @62 rva 0x2abd0
- ngtcp2_conn_get_path_max_tx_udp_payload_size @63 rva 0x2ac00
- ngtcp2_conn_get_path_max_tx_udp_payload_size2 @64 rva 0x2ac20
- ngtcp2_conn_get_pto @65 rva 0x2bce0
- ngtcp2_conn_get_pto2 @66 rva 0x2bd60
- ngtcp2_conn_get_remote_transport_params @67 rva 0x12190
- ngtcp2_conn_get_remote_transport_params2 @68 rva 0x121b0
- ngtcp2_conn_get_scid @69 rva 0x2a670
- ngtcp2_conn_get_scid2 @70 rva 0x2a4c0
- ngtcp2_conn_get_send_quantum @71 rva 0x2c330
- ngtcp2_conn_get_send_quantum2 @72 rva 0x2c340
- ngtcp2_conn_get_stream_loss_count @73 rva 0x2c350
- ngtcp2_conn_get_stream_loss_count2 @74 rva 0x2c380
- ngtcp2_conn_get_stream_user_data @75 rva 0x2c1f0
- ngtcp2_conn_get_stream_user_data2 @76 rva 0x2c220
- ngtcp2_conn_get_streams_bidi_left @77 rva 0x2b5d0
- ngtcp2_conn_get_streams_bidi_left2 @78 rva 0x2b610
- ngtcp2_conn_get_streams_uni_left @79 rva 0x2b650
- ngtcp2_conn_get_streams_uni_left2 @80 rva 0x2b690
- ngtcp2_conn_get_timestamp @81 rva 0x2ca00
- ngtcp2_conn_get_tls_alert @82 rva 0x2c140
- ngtcp2_conn_get_tls_alert2 @83 rva 0x2c150
- ngtcp2_conn_get_tls_early_data_rejected @84 rva 0x14440
- ngtcp2_conn_get_tls_early_data_rejected2 @85 rva 0x14450
- ngtcp2_conn_get_tls_error @86 rva 0x2c110
- ngtcp2_conn_get_tls_error2 @87 rva 0x2c120
- ngtcp2_conn_get_tls_native_handle @88 rva 0x2c0b0
- ngtcp2_conn_get_tls_native_handle2 @89 rva 0x2c0c0
- ngtcp2_conn_handle_expiry @90 rva 0x2b830
- ngtcp2_conn_in_closing_period @91 rva 0x130c0
- ngtcp2_conn_in_closing_period2 @92 rva 0x130d0
- ngtcp2_conn_in_draining_period @93 rva 0x130e0
- ngtcp2_conn_in_draining_period2 @94 rva 0x130f0
- ngtcp2_conn_initiate_immediate_migration @95 rva 0x2ac40
- ngtcp2_conn_initiate_key_update @96 rva 0x10af0
- ngtcp2_conn_initiate_migration @97 rva 0x2b1a0
- ngtcp2_conn_install_0rtt_key @98 rva 0x10580
- ngtcp2_conn_install_initial_key @99 rva 0xfda0
- ngtcp2_conn_install_rx_handshake_key @100 rva 0x10430
- ngtcp2_conn_install_rx_key @101 rva 0x106d0
- ngtcp2_conn_install_tx_handshake_key @102 rva 0x12ae0
- ngtcp2_conn_install_tx_key @103 rva 0x108e0
- ngtcp2_conn_install_vneg_initial_key @104 rva 0x10100
- ngtcp2_conn_is_local_stream @105 rva 0x2c160
- ngtcp2_conn_is_local_stream2 @106 rva 0x2c170
- ngtcp2_conn_is_server @107 rva 0x2c180
- ngtcp2_conn_is_server2 @108 rva 0x2c190
- ngtcp2_conn_open_bidi_stream @109 rva 0x12cc0
- ngtcp2_conn_open_uni_stream @110 rva 0x12de0
- ngtcp2_conn_read_pkt_versioned @111 rva 0x29590
- ngtcp2_conn_server_new_versioned @112 rva 0xf740
- ngtcp2_conn_set_0rtt_crypto_ctx @113 rva 0x2c060
- ngtcp2_conn_set_crypto_ctx @114 rva 0x2bf90
- ngtcp2_conn_set_initial_crypto_ctx @115 rva 0x2bde0
- ngtcp2_conn_set_keep_alive_timeout @116 rva 0xf830
- ngtcp2_conn_set_local_addr @117 rva 0x2ab40
- ngtcp2_conn_set_local_transport_params_versioned @118 rva 0x127e0
- ngtcp2_conn_set_path_user_data @119 rva 0x2abb0
- ngtcp2_conn_set_retry_aead @120 rva 0x2bf20
- ngtcp2_conn_set_stream_user_data @121 rva 0x2c1c0
- ngtcp2_conn_set_tls_alert @122 rva 0x2c130
- ngtcp2_conn_set_tls_error @123 rva 0x2c100
- ngtcp2_conn_set_tls_native_handle @124 rva 0x2c0d0
- ngtcp2_conn_shutdown_stream @125 rva 0x13b40
- ngtcp2_conn_shutdown_stream_read @126 rva 0x13ea0
- ngtcp2_conn_shutdown_stream_write @127 rva 0x13db0
- ngtcp2_conn_submit_crypto_data @128 rva 0x2a070
- ngtcp2_conn_submit_new_token @129 rva 0x2a2d0
- ngtcp2_conn_tls_early_data_rejected @130 rva 0x142e0
- ngtcp2_conn_tls_handshake_completed @131 rva 0xfc70
- ngtcp2_conn_update_pkt_tx_time @132 rva 0x2c250
- ngtcp2_conn_write_aggregate_pkt2_versioned @133 rva 0x2c780
- ngtcp2_conn_write_aggregate_pkt_versioned @134 rva 0x2c3f0
- ngtcp2_conn_write_connection_close_versioned @135 rva 0x170d0
- ngtcp2_conn_write_datagram_versioned @136 rva 0x20660
- ngtcp2_conn_write_pkt_versioned @137 rva 0x204f0
- ngtcp2_conn_write_stream_versioned @138 rva 0x208c0
- ngtcp2_conn_writev_datagram_versioned @139 rva 0x202b0
- ngtcp2_conn_writev_stream_versioned @140 rva 0x1ffb0
- ngtcp2_err_infer_quic_transport_error_code @141 rva 0x2f110
- ngtcp2_err_is_fatal @142 rva 0x2f100
- ngtcp2_is_bidi_stream @143 rva 0x2cd60
- ngtcp2_is_reserved_version @144 rva 0x5ff0
- ngtcp2_is_supported_version @145 rva 0x5fd0
- ngtcp2_mem_default @146 rva 0x2ce40
- ngtcp2_path_copy @147 rva 0x44960
- ngtcp2_path_eq @148 rva 0x44990
- ngtcp2_path_storage_init @149 rva 0x449d0
- ngtcp2_path_storage_zero @150 rva 0x44ab0
- ngtcp2_pkt_decode_hd_long @151 rva 0x16c0
- ngtcp2_pkt_decode_hd_short @152 rva 0x1aa0
- ngtcp2_pkt_decode_version_cid @153 rva 0x13f0
- ngtcp2_pkt_write_connection_close @154 rva 0x2cad0
- ngtcp2_pkt_write_retry @155 rva 0x53b0
- ngtcp2_pkt_write_stateless_reset @156 rva 0x5280
- ngtcp2_pkt_write_stateless_reset2 @157 rva 0x5330
- ngtcp2_pkt_write_version_negotiation @158 rva 0x4ee0
- ngtcp2_secure_clear @159 rva 0x6ec0
- ngtcp2_select_version @160 rva 0x2cd70
- ngtcp2_settings_default_versioned @161 rva 0x47880
- ngtcp2_strerror @162 rva 0x2ef60
- ngtcp2_transport_params_decode_new @163 rva 0x47570
- ngtcp2_transport_params_decode_versioned @164 rva 0x469d0
- ngtcp2_transport_params_default_versioned @165 rva 0x45ac0
- ngtcp2_transport_params_del @166 rva 0x476a0
- ngtcp2_transport_params_encode_versioned @167 rva 0x45b20
- ngtcp2_version @168 rva 0x453a0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
