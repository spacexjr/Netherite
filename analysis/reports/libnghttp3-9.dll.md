# libnghttp3-9.dll

## Identity

- path: `./Minecraft26.63GDK/libnghttp3-9.dll`
- size: 207346 bytes
- sha256: `73399c7ea82974407b3175e3aa01ee1bb8aa9ec05c0fb2a38d13b4dbe8862f69`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x1f5660000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1782901704
- TLS: true
- TLS callbacks: 0x1b0e0, 0x1b0c0
- x64 exception-directory functions: 488
- relocation blocks (approx): 54

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x21600 | 0x400 | 0x21600 | XR |
| .data | 0x23000 | 0x1d30 | 0x21a00 | 0x1e00 | RW |
| .rdata | 0x25000 | 0x9ec0 | 0x23800 | 0xa000 | R |
| .pdata | 0x2f000 | 0x16e0 | 0x2d800 | 0x1800 | R |
| .xdata | 0x31000 | 0x138c | 0x2f000 | 0x1400 | R |
| .bss | 0x33000 | 0xc50 | 0x0 | 0x0 | RW |
| .edata | 0x34000 | 0xe8c | 0x30400 | 0x1000 | R |
| .idata | 0x35000 | 0x728 | 0x31400 | 0x800 | R |
| .tls | 0x36000 | 0x10 | 0x31c00 | 0x200 | RW |
| .reloc | 0x37000 | 0x21c | 0x31e00 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 18 | no |
| msvcrt.dll | 32 | no |

## Exports

- nghttp3_buf_free @1 rva 0x19b0
- nghttp3_buf_init @2 rva 0x1980
- nghttp3_buf_left @3 rva 0x19c0
- nghttp3_buf_len @4 rva 0x19d0
- nghttp3_buf_reset @5 rva 0x1a00
- nghttp3_check_header_name @6 rva 0x17f30
- nghttp3_check_header_value @7 rva 0x17fa0
- nghttp3_conn_add_ack_offset @8 rva 0x126b0
- nghttp3_conn_add_write_offset @9 rva 0x12560
- nghttp3_conn_bind_control_stream @10 rva 0x11c00
- nghttp3_conn_bind_qpack_streams @11 rva 0x11ed0
- nghttp3_conn_block_stream @12 rva 0x134b0
- nghttp3_conn_client_new_versioned @13 rva 0xee20
- nghttp3_conn_close_stream @14 rva 0x13810
- nghttp3_conn_del @15 rva 0xeec0
- nghttp3_conn_get_frame_payload_left @16 rva 0x13c20
- nghttp3_conn_get_frame_payload_left2 @17 rva 0x13d20
- nghttp3_conn_get_stream_priority2_versioned @18 rva 0x13f10
- nghttp3_conn_get_stream_priority_versioned @19 rva 0x13e20
- nghttp3_conn_get_stream_user_data @20 rva 0x13b90
- nghttp3_conn_is_drained @21 rva 0x14310
- nghttp3_conn_is_drained2 @22 rva 0x143a0
- nghttp3_conn_is_stream_flushed @23 rva 0x14430
- nghttp3_conn_is_stream_writable @24 rva 0x136c0
- nghttp3_conn_is_stream_writable2 @25 rva 0x13700
- nghttp3_conn_read_stream @26 rva 0x11ae0
- nghttp3_conn_read_stream2 @27 rva 0x11570
- nghttp3_conn_resume_stream @28 rva 0x13740
- nghttp3_conn_server_new_versioned @29 rva 0xee70
- nghttp3_conn_set_client_stream_priority @30 rva 0x14000
- nghttp3_conn_set_max_client_streams_bidi @31 rva 0x13ad0
- nghttp3_conn_set_max_concurrent_streams @32 rva 0x13b50
- nghttp3_conn_set_server_stream_priority_versioned @33 rva 0x141c0
- nghttp3_conn_set_stream_user_data @34 rva 0x13b60
- nghttp3_conn_shutdown @35 rva 0x13310
- nghttp3_conn_shutdown_stream_read @36 rva 0x138d0
- nghttp3_conn_shutdown_stream_write @37 rva 0x13550
- nghttp3_conn_submit_info @38 rva 0x12c90
- nghttp3_conn_submit_request @39 rva 0x128e0
- nghttp3_conn_submit_response @40 rva 0x12e50
- nghttp3_conn_submit_shutdown_notice @41 rva 0x13210
- nghttp3_conn_submit_trailers @42 rva 0x13060
- nghttp3_conn_unblock_stream @43 rva 0x135f0
- nghttp3_conn_update_ack_offset @44 rva 0x126f0
- nghttp3_conn_writev_stream @45 rva 0x122a0
- nghttp3_err_infer_quic_app_error_code @46 rva 0xde40
- nghttp3_err_is_fatal @47 rva 0xdfe0
- nghttp3_get_uvarint @48 rva 0x15e0
- nghttp3_get_uvarintlen @49 rva 0x1680
- nghttp3_get_varint @50 rva 0x1690
- nghttp3_mem_default @51 rva 0x1510
- nghttp3_pri_parse_priority_versioned @52 rva 0x17d10
- nghttp3_put_uvarint @53 rva 0x17e0
- nghttp3_put_uvarintlen @54 rva 0x1910
- nghttp3_qpack_decoder_cancel_stream @55 rva 0xbcd0
- nghttp3_qpack_decoder_del @56 rva 0xd8c0
- nghttp3_qpack_decoder_get_decoder_streamlen @57 rva 0xba20
- nghttp3_qpack_decoder_get_decoder_streamlen2 @58 rva 0xbaa0
- nghttp3_qpack_decoder_get_icnt @59 rva 0xd980
- nghttp3_qpack_decoder_new @60 rva 0xd7d0
- nghttp3_qpack_decoder_read_encoder @61 rva 0xab30
- nghttp3_qpack_decoder_read_request @62 rva 0xc3b0
- nghttp3_qpack_decoder_set_max_concurrent_streams @63 rva 0xb6a0
- nghttp3_qpack_decoder_set_max_dtable_capacity @64 rva 0xa560
- nghttp3_qpack_decoder_write_decoder @65 rva 0xbb20
- nghttp3_qpack_encoder_ack_everything @66 rva 0x95d0
- nghttp3_qpack_encoder_del @67 rva 0xd590
- nghttp3_qpack_encoder_encode @68 rva 0x9aa0
- nghttp3_qpack_encoder_get_num_blocked_streams @69 rva 0x97a0
- nghttp3_qpack_encoder_get_num_blocked_streams2 @70 rva 0x97b0
- nghttp3_qpack_encoder_new @71 rva 0xd430
- nghttp3_qpack_encoder_new2 @72 rva 0xd2c0
- nghttp3_qpack_encoder_read_decoder @73 rva 0x9fa0
- nghttp3_qpack_encoder_set_indexing_strat @74 rva 0x65f0
- nghttp3_qpack_encoder_set_max_blocked_streams @75 rva 0x65e0
- nghttp3_qpack_encoder_set_max_dtable_capacity @76 rva 0x65a0
- nghttp3_qpack_stream_context_del @77 rva 0xd780
- nghttp3_qpack_stream_context_get_ricnt @78 rva 0xb800
- nghttp3_qpack_stream_context_get_ricnt2 @79 rva 0xb810
- nghttp3_qpack_stream_context_new @80 rva 0xd660
- nghttp3_qpack_stream_context_reset @81 rva 0xb770
- nghttp3_rcbuf_decref @82 rva 0x1420
- nghttp3_rcbuf_get_buf @83 rva 0x14a0
- nghttp3_rcbuf_incref @84 rva 0x1410
- nghttp3_rcbuf_is_static @85 rva 0x14c0
- nghttp3_set_debug_vprintf_callback @86 rva 0xdff0
- nghttp3_settings_default_versioned @87 rva 0x18d20
- nghttp3_strerror @88 rva 0xdc00
- nghttp3_vec_len @89 rva 0x17400
- nghttp3_version @90 rva 0x18980

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
