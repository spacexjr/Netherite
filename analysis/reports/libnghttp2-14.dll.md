# libnghttp2-14.dll

## Identity

- path: `./Minecraft26.63GDK/libnghttp2-14.dll`
- size: 214551 bytes
- sha256: `52edb463eddb5e7186a858789d33a2e46f1929a963f09dc0a4fa3d30bcd9b8db`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2c3f20000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1776646725
- TLS: true
- TLS callbacks: 0x1ba40, 0x1ba20
- x64 exception-directory functions: 543
- relocation blocks (approx): 62

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x21d00 | 0x400 | 0x21e00 | XR |
| .data | 0x23000 | 0x160 | 0x22200 | 0x200 | RW |
| .rdata | 0x24000 | 0xb7c0 | 0x22400 | 0xb800 | R |
| .pdata | 0x30000 | 0x1974 | 0x2dc00 | 0x1a00 | R |
| .xdata | 0x32000 | 0x1398 | 0x2f600 | 0x1400 | R |
| .bss | 0x34000 | 0xbb0 | 0x0 | 0x0 | RW |
| .edata | 0x35000 | 0x2022 | 0x30a00 | 0x2200 | R |
| .idata | 0x38000 | 0x74c | 0x32c00 | 0x800 | R |
| .tls | 0x39000 | 0x10 | 0x33400 | 0x200 | RW |
| .rsrc | 0x3a000 | 0x398 | 0x33600 | 0x400 | R |
| .reloc | 0x3b000 | 0x270 | 0x33a00 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 19 | no |
| msvcrt.dll | 32 | no |

## Exports

- nghttp2_check_authority @1 rva 0x14450
- nghttp2_check_header_name @2 rva 0x14270
- nghttp2_check_header_value @3 rva 0x142e0
- nghttp2_check_header_value_rfc9113 @4 rva 0x14320
- nghttp2_check_method @5 rva 0x14390
- nghttp2_check_path @6 rva 0x143f0
- nghttp2_extpri_parse_priority @7 rva 0x1a0f0
- nghttp2_hd_deflate_bound @8 rva 0x171c0
- nghttp2_hd_deflate_change_table_size @9 rva 0x162e0
- nghttp2_hd_deflate_del @10 rva 0x17430
- nghttp2_hd_deflate_get_dynamic_table_size @11 rva 0x187d0
- nghttp2_hd_deflate_get_max_dynamic_table_size @12 rva 0x187e0
- nghttp2_hd_deflate_get_num_table_entries @13 rva 0x18750
- nghttp2_hd_deflate_get_table_entry @14 rva 0x18760
- nghttp2_hd_deflate_hd @15 rva 0x16f00
- nghttp2_hd_deflate_hd2 @16 rva 0x16fb0
- nghttp2_hd_deflate_hd_vec @17 rva 0x17060
- nghttp2_hd_deflate_hd_vec2 @18 rva 0x17110
- nghttp2_hd_deflate_new @19 rva 0x17210
- nghttp2_hd_deflate_new2 @20 rva 0x17310
- nghttp2_hd_inflate_change_table_size @21 rva 0x163f0
- nghttp2_hd_inflate_del @22 rva 0x183f0
- nghttp2_hd_inflate_end_headers @23 rva 0x18180
- nghttp2_hd_inflate_get_dynamic_table_size @24 rva 0x18870
- nghttp2_hd_inflate_get_max_dynamic_table_size @25 rva 0x18880
- nghttp2_hd_inflate_get_num_table_entries @26 rva 0x187f0
- nghttp2_hd_inflate_get_table_entry @27 rva 0x18800
- nghttp2_hd_inflate_hd @28 rva 0x18020
- nghttp2_hd_inflate_hd2 @29 rva 0x180d0
- nghttp2_hd_inflate_hd3 @30 rva 0x17f70
- nghttp2_hd_inflate_new @31 rva 0x181c0
- nghttp2_hd_inflate_new2 @32 rva 0x182d0
- nghttp2_http2_strerror @33 rva 0x144e0
- nghttp2_is_fatal @34 rva 0x64d0
- nghttp2_nv_compare_name @35 rva 0x37a0
- nghttp2_option_del @36 rva 0x18c50
- nghttp2_option_new @37 rva 0x18c20
- nghttp2_option_set_builtin_recv_extension_type @38 rva 0x18ce0
- nghttp2_option_set_glitch_rate_limit @39 rva 0x18dc0
- nghttp2_option_set_max_continuations @40 rva 0x18db0
- nghttp2_option_set_max_deflate_dynamic_table_size @41 rva 0x18d40
- nghttp2_option_set_max_outbound_ack @42 rva 0x18d60
- nghttp2_option_set_max_reserved_remote_streams @43 rva 0x18ca0
- nghttp2_option_set_max_send_header_block_length @44 rva 0x18d30
- nghttp2_option_set_max_settings @45 rva 0x18d70
- nghttp2_option_set_no_auto_ping_ack @46 rva 0x18d20
- nghttp2_option_set_no_auto_window_update @47 rva 0x18c60
- nghttp2_option_set_no_closed_streams @48 rva 0x18d50
- nghttp2_option_set_no_http_messaging @49 rva 0x18c90
- nghttp2_option_set_no_recv_client_magic @50 rva 0x18c80
- nghttp2_option_set_no_rfc9113_leading_and_trailing_ws_validation @51 rva 0x18d90
- nghttp2_option_set_peer_max_concurrent_streams @52 rva 0x18c70
- nghttp2_option_set_server_fallback_rfc7540_priorities @53 rva 0x18d80
- nghttp2_option_set_stream_reset_rate_limit @54 rva 0x18da0
- nghttp2_option_set_user_recv_extension_type @55 rva 0x18cb0
- nghttp2_pack_settings_payload @56 rva 0x13ba0
- nghttp2_pack_settings_payload2 @57 rva 0x13c10
- nghttp2_priority_spec_check_default @58 rva 0x18bc0
- nghttp2_priority_spec_default_init @59 rva 0x18bb0
- nghttp2_priority_spec_init @60 rva 0x18ba0
- nghttp2_rcbuf_decref @61 rva 0x1a030
- nghttp2_rcbuf_get_buf @62 rva 0x1a090
- nghttp2_rcbuf_incref @63 rva 0x1a020
- nghttp2_rcbuf_is_static @64 rva 0x1a0b0
- nghttp2_select_alpn @65 rva 0x146b0
- nghttp2_select_next_protocol @66 rva 0x145e0
- nghttp2_session_callbacks_del @67 rva 0x18e00
- nghttp2_session_callbacks_new @68 rva 0x18dd0
- nghttp2_session_callbacks_set_before_frame_send_callback @69 rva 0x18e80
- nghttp2_session_callbacks_set_data_source_read_length_callback @70 rva 0x18f30
- nghttp2_session_callbacks_set_data_source_read_length_callback2 @71 rva 0x18f40
- nghttp2_session_callbacks_set_error_callback @72 rva 0x18fb0
- nghttp2_session_callbacks_set_error_callback2 @73 rva 0x18fc0
- nghttp2_session_callbacks_set_on_begin_frame_callback @74 rva 0x18f50
- nghttp2_session_callbacks_set_on_begin_headers_callback @75 rva 0x18ec0
- nghttp2_session_callbacks_set_on_data_chunk_recv_callback @76 rva 0x18e70
- nghttp2_session_callbacks_set_on_extension_chunk_recv_callback @77 rva 0x18fa0
- nghttp2_session_callbacks_set_on_frame_not_send_callback @78 rva 0x18ea0
- nghttp2_session_callbacks_set_on_frame_recv_callback @79 rva 0x18e50
- nghttp2_session_callbacks_set_on_frame_send_callback @80 rva 0x18e90
- nghttp2_session_callbacks_set_on_header_callback @81 rva 0x18ed0
- nghttp2_session_callbacks_set_on_header_callback2 @82 rva 0x18ee0
- nghttp2_session_callbacks_set_on_invalid_frame_recv_callback @83 rva 0x18e60
- nghttp2_session_callbacks_set_on_invalid_header_callback @84 rva 0x18ef0
- nghttp2_session_callbacks_set_on_invalid_header_callback2 @85 rva 0x18f00
- nghttp2_session_callbacks_set_on_stream_close_callback @86 rva 0x18eb0
- nghttp2_session_callbacks_set_pack_extension_callback @87 rva 0x18f70
- nghttp2_session_callbacks_set_pack_extension_callback2 @88 rva 0x18f80
- nghttp2_session_callbacks_set_rand_callback @89 rva 0x18fd0
- nghttp2_session_callbacks_set_recv_callback @90 rva 0x18e30
- nghttp2_session_callbacks_set_recv_callback2 @91 rva 0x18e40
- nghttp2_session_callbacks_set_select_padding_callback @92 rva 0x18f10
- nghttp2_session_callbacks_set_select_padding_callback2 @93 rva 0x18f20
- nghttp2_session_callbacks_set_send_callback @94 rva 0x18e10
- nghttp2_session_callbacks_set_send_callback2 @95 rva 0x18e20
- nghttp2_session_callbacks_set_send_data_callback @96 rva 0x18f60
- nghttp2_session_callbacks_set_unpack_extension_callback @97 rva 0x18f90
- nghttp2_session_change_extpri_stream_priority @98 rva 0x122f0
- nghttp2_session_change_stream_priority @99 rva 0x122a0
- nghttp2_session_check_request_allowed @100 rva 0x81b0
- nghttp2_session_check_server_session @101 rva 0x12290
- nghttp2_session_client_new @102 rva 0x6540
- nghttp2_session_client_new2 @103 rva 0x69e0
- nghttp2_session_client_new3 @104 rva 0x6a50
- nghttp2_session_consume @105 rva 0xe9f0
- nghttp2_session_consume_connection @106 rva 0x11eb0
- nghttp2_session_consume_stream @107 rva 0x12030
- nghttp2_session_create_idle_stream @108 rva 0x122b0
- nghttp2_session_del @109 rva 0x7060
- nghttp2_session_find_stream @110 rva 0x12260
- nghttp2_session_get_effective_local_window_size @111 rva 0xe250
- nghttp2_session_get_effective_recv_data_length @112 rva 0xe240
- nghttp2_session_get_extpri_stream_priority @113 rva 0x12440
- nghttp2_session_get_hd_deflate_dynamic_table_size @114 rva 0x122d0
- nghttp2_session_get_hd_inflate_dynamic_table_size @115 rva 0x122c0
- nghttp2_session_get_last_proc_stream_id @116 rva 0x12250
- nghttp2_session_get_local_settings @117 rva 0xe380
- nghttp2_session_get_local_window_size @118 rva 0xe260
- nghttp2_session_get_next_stream_id @119 rva 0x12240
- nghttp2_session_get_outbound_queue_size @120 rva 0xe170
- nghttp2_session_get_remote_settings @121 rva 0xe2c0
- nghttp2_session_get_remote_window_size @122 rva 0xe2b0
- nghttp2_session_get_root_stream @123 rva 0x12280
- nghttp2_session_get_stream_effective_local_window_size @124 rva 0xe1c0
- nghttp2_session_get_stream_effective_recv_data_length @125 rva 0xe180
- nghttp2_session_get_stream_local_close @126 rva 0xe970
- nghttp2_session_get_stream_local_window_size @127 rva 0xe200
- nghttp2_session_get_stream_remote_close @128 rva 0xe9b0
- nghttp2_session_get_stream_remote_window_size @129 rva 0xe270
- nghttp2_session_get_stream_user_data @130 rva 0xe000
- nghttp2_session_mem_recv @131 rva 0x11d80
- nghttp2_session_mem_recv2 @132 rva 0xec20
- nghttp2_session_mem_send @133 rva 0xdfb0
- nghttp2_session_mem_send2 @134 rva 0xde90
- nghttp2_session_recv @135 rva 0x11d90
- nghttp2_session_resume_data @136 rva 0xe0f0
- nghttp2_session_send @137 rva 0xdee0
- nghttp2_session_server_new @138 rva 0x6ac0
- nghttp2_session_server_new2 @139 rva 0x6f80
- nghttp2_session_server_new3 @140 rva 0x6ff0
- nghttp2_session_set_local_window_size @141 rva 0x12b20
- nghttp2_session_set_next_stream_id @142 rva 0x12200
- nghttp2_session_set_stream_user_data @143 rva 0xe030
- nghttp2_session_set_user_data @144 rva 0x122e0
- nghttp2_session_terminate_session @145 rva 0x7970
- nghttp2_session_terminate_session2 @146 rva 0x7860
- nghttp2_session_upgrade @147 rva 0xe440
- nghttp2_session_upgrade2 @148 rva 0xe6d0
- nghttp2_session_want_read @149 rva 0x8650
- nghttp2_session_want_write @150 rva 0x86a0
- nghttp2_set_debug_vprintf_callback @151 rva 0x1a1c0
- nghttp2_stream_get_first_child @152 rva 0x51e0
- nghttp2_stream_get_next_sibling @153 rva 0x51c0
- nghttp2_stream_get_parent @154 rva 0x51b0
- nghttp2_stream_get_previous_sibling @155 rva 0x51d0
- nghttp2_stream_get_state @156 rva 0x5130
- nghttp2_stream_get_stream_id @157 rva 0x5210
- nghttp2_stream_get_sum_dependency_weight @158 rva 0x5200
- nghttp2_stream_get_weight @159 rva 0x51f0
- nghttp2_strerror @160 rva 0x13f50
- nghttp2_submit_altsvc @161 rva 0x12c70
- nghttp2_submit_data @162 rva 0x13960
- nghttp2_submit_data2 @163 rva 0x13a80
- nghttp2_submit_extension @164 rva 0x13c80
- nghttp2_submit_goaway @165 rva 0x127f0
- nghttp2_submit_headers @166 rva 0x125c0
- nghttp2_submit_origin @167 rva 0x12e30
- nghttp2_submit_ping @168 rva 0x127b0
- nghttp2_submit_priority @169 rva 0x127c0
- nghttp2_submit_priority_update @170 rva 0x12fd0
- nghttp2_submit_push_promise @171 rva 0x12890
- nghttp2_submit_request @172 rva 0x13130
- nghttp2_submit_request2 @173 rva 0x13320
- nghttp2_submit_response @174 rva 0x13510
- nghttp2_submit_response2 @175 rva 0x136d0
- nghttp2_submit_rst_stream @176 rva 0x127d0
- nghttp2_submit_settings @177 rva 0x12880
- nghttp2_submit_shutdown_notice @178 rva 0x12830
- nghttp2_submit_trailer @179 rva 0x124a0
- nghttp2_submit_window_update @180 rva 0x12a30
- nghttp2_version @181 rva 0x18b80

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
