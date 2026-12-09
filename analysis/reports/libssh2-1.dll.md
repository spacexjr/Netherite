# libssh2-1.dll

## Identity

- path: `./Minecraft26.63GDK/libssh2-1.dll`
- size: 312147 bytes
- sha256: `a8e1cc06bfff6be779066c5dc34ce740ed0226dcb6f75f46d9c915aee19a21b1`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x212840000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1769693249
- TLS: true
- TLS callbacks: 0x31cb0, 0x31c90
- x64 exception-directory functions: 524
- relocation blocks (approx): 89

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x382b0 | 0x400 | 0x38400 | XR |
| .data | 0x3a000 | 0x370 | 0x38800 | 0x400 | RW |
| .rdata | 0x3b000 | 0xa360 | 0x38c00 | 0xa400 | R |
| .pdata | 0x46000 | 0x1890 | 0x43000 | 0x1a00 | R |
| .xdata | 0x48000 | 0x1aa4 | 0x44a00 | 0x1c00 | R |
| .bss | 0x4a000 | 0xb40 | 0x0 | 0x0 | RW |
| .edata | 0x4b000 | 0x13c8 | 0x46600 | 0x1400 | R |
| .idata | 0x4d000 | 0x1da4 | 0x47a00 | 0x1e00 | R |
| .tls | 0x4f000 | 0x10 | 0x49800 | 0x200 | RW |
| .rsrc | 0x50000 | 0x410 | 0x49a00 | 0x600 | R |
| .reloc | 0x51000 | 0x380 | 0x4a000 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libcrypto-3-x64.dll | 97 | no |
| KERNEL32.dll | 33 | no |
| msvcrt.dll | 49 | no |
| USER32.dll | 2 | no |
| WS2_32.dll | 7 | no |
| zlib1.dll | 6 | no |

## Exports

- libssh2_agent_connect @1 rva 0x2200
- libssh2_agent_disconnect @2 rva 0x27b0
- libssh2_agent_free @3 rva 0x27d0
- libssh2_agent_get_identity @4 rva 0x2510
- libssh2_agent_get_identity_path @5 rva 0x2890
- libssh2_agent_init @6 rva 0x2170
- libssh2_agent_list_identities @7 rva 0x2240
- libssh2_agent_set_identity_path @8 rva 0x2820
- libssh2_agent_sign @9 rva 0x2660
- libssh2_agent_userauth @10 rva 0x2570
- libssh2_banner_set @11 rva 0x24270
- libssh2_base64_decode @12 rva 0x1b690
- libssh2_channel_close @13 rva 0x7070
- libssh2_channel_direct_streamlocal_ex @14 rva 0x4440
- libssh2_channel_direct_tcpip_ex @15 rva 0x4210
- libssh2_channel_eof @16 rva 0x6cd0
- libssh2_channel_flush_ex @17 rva 0x62c0
- libssh2_channel_forward_accept @18 rva 0x4b00
- libssh2_channel_forward_cancel @19 rva 0x7530
- libssh2_channel_forward_listen_ex @20 rva 0x4650
- libssh2_channel_free @21 rva 0x7590
- libssh2_channel_get_exit_signal @22 rva 0x5e60
- libssh2_channel_get_exit_status @23 rva 0x5e40
- libssh2_channel_handle_extended_data @24 rva 0x64d0
- libssh2_channel_handle_extended_data2 @25 rva 0x6470
- libssh2_channel_open_ex @26 rva 0x4150
- libssh2_channel_process_startup @27 rva 0x5d90
- libssh2_channel_read_ex @28 rva 0x67a0
- libssh2_channel_receive_window_adjust @29 rva 0x6320
- libssh2_channel_receive_window_adjust2 @30 rva 0x63d0
- libssh2_channel_request_auth_agent @31 rva 0x4f70
- libssh2_channel_request_pty_ex @32 rva 0x50c0
- libssh2_channel_request_pty_size_ex @33 rva 0x5430
- libssh2_channel_send_eof @34 rva 0x6c70
- libssh2_channel_set_blocking @35 rva 0x5e20
- libssh2_channel_setenv_ex @36 rva 0x4c00
- libssh2_channel_signal_ex @37 rva 0x76f0
- libssh2_channel_wait_closed @38 rva 0x70d0
- libssh2_channel_wait_eof @39 rva 0x6d60
- libssh2_channel_window_read_ex @40 rva 0x75f0
- libssh2_channel_window_write_ex @41 rva 0x76d0
- libssh2_channel_write_ex @42 rva 0x6bf0
- libssh2_channel_x11_req_ex @43 rva 0x5640
- libssh2_crypt_methods @44 rva 0x8af0
- libssh2_crypto_engine @45 rva 0x31810
- libssh2_exit @46 rva 0xf0d0
- libssh2_free @47 rva 0x1b920
- libssh2_hostkey_hash @48 rva 0x10320
- libssh2_hostkey_methods @49 rva 0x10310
- libssh2_init @50 rva 0xf080
- libssh2_keepalive_config @51 rva 0x10530
- libssh2_keepalive_send @52 rva 0x10560
- libssh2_knownhost_add @53 rva 0x1a270
- libssh2_knownhost_addc @54 rva 0x1a2d0
- libssh2_knownhost_check @55 rva 0x1a330
- libssh2_knownhost_checkp @56 rva 0x1a360
- libssh2_knownhost_del @57 rva 0x1a370
- libssh2_knownhost_free @58 rva 0x1a3f0
- libssh2_knownhost_get @59 rva 0x1a780
- libssh2_knownhost_init @60 rva 0x1a210
- libssh2_knownhost_readfile @61 rva 0x1a470
- libssh2_knownhost_readline @62 rva 0x1a440
- libssh2_knownhost_writefile @63 rva 0x1a5e0
- libssh2_knownhost_writeline @64 rva 0x1a5b0
- libssh2_poll @65 rva 0x25380
- libssh2_poll_channel_read @66 rva 0x252b0
- libssh2_publickey_add_ex @67 rva 0x21480
- libssh2_publickey_init @68 rva 0x20ea0
- libssh2_publickey_list_fetch @69 rva 0x21b80
- libssh2_publickey_list_free @70 rva 0x21b00
- libssh2_publickey_remove_ex @71 rva 0x21910
- libssh2_publickey_shutdown @72 rva 0x222a0
- libssh2_scp_recv @73 rva 0x23750
- libssh2_scp_recv2 @74 rva 0x23860
- libssh2_scp_send64 @75 rva 0x23990
- libssh2_scp_send_ex @76 rva 0x238e0
- libssh2_session_abstract @77 rva 0x25090
- libssh2_session_banner_get @78 rva 0x25a80
- libssh2_session_banner_set @79 rva 0x24180
- libssh2_session_block_directions @80 rva 0x25a70
- libssh2_session_callback_set @81 rva 0x24410
- libssh2_session_callback_set2 @82 rva 0x24350
- libssh2_session_disconnect_ex @83 rva 0x24d80
- libssh2_session_flag @84 rva 0x251f0
- libssh2_session_free @85 rva 0x247c0
- libssh2_session_get_blocking @86 rva 0x25250
- libssh2_session_get_read_timeout @87 rva 0x252a0
- libssh2_session_get_timeout @88 rva 0x25270
- libssh2_session_handshake @89 rva 0x24700
- libssh2_session_hostkey @90 rva 0x10390
- libssh2_session_init_ex @91 rva 0x24280
- libssh2_session_last_errno @92 rva 0x251d0
- libssh2_session_last_error @93 rva 0x250a0
- libssh2_session_method_pref @94 rva 0x184a0
- libssh2_session_methods @95 rva 0x24f90
- libssh2_session_set_blocking @96 rva 0x25240
- libssh2_session_set_last_error @97 rva 0x251e0
- libssh2_session_set_read_timeout @98 rva 0x25280
- libssh2_session_set_timeout @99 rva 0x25260
- libssh2_session_startup @100 rva 0x24760
- libssh2_session_supported_algs @101 rva 0x18890
- libssh2_sftp_close_handle @102 rva 0x29430
- libssh2_sftp_dtor @103 rva 0x25aa0
- libssh2_sftp_fstat_ex @104 rva 0x28ed0
- libssh2_sftp_fstatvfs @105 rva 0x2a320
- libssh2_sftp_fsync @106 rva 0x28b90
- libssh2_sftp_get_channel @107 rva 0x2bb70
- libssh2_sftp_init @108 rva 0x27210
- libssh2_sftp_last_error @109 rva 0x2bb50
- libssh2_sftp_mkdir_ex @110 rva 0x2abb0
- libssh2_sftp_open_ex @111 rva 0x27be0
- libssh2_sftp_open_ex_r @112 rva 0x27cb0
- libssh2_sftp_posix_rename_ex @113 rva 0x29f50
- libssh2_sftp_read @114 rva 0x27d70
- libssh2_sftp_readdir_ex @115 rva 0x285e0
- libssh2_sftp_rename_ex @116 rva 0x29b40
- libssh2_sftp_rmdir_ex @117 rva 0x2af30
- libssh2_sftp_seek @118 rva 0x29370
- libssh2_sftp_seek64 @119 rva 0x292f0
- libssh2_sftp_shutdown @120 rva 0x27940
- libssh2_sftp_stat_ex @121 rva 0x2b220
- libssh2_sftp_statvfs @122 rva 0x2a760
- libssh2_sftp_symlink_ex @123 rva 0x2b680
- libssh2_sftp_tell @124 rva 0x293f0
- libssh2_sftp_tell64 @125 rva 0x29410
- libssh2_sftp_unlink_ex @126 rva 0x29830
- libssh2_sftp_write @127 rva 0x286a0
- libssh2_sign_sk @128 rva 0x2d4c0
- libssh2_trace @129 rva 0x1b930
- libssh2_trace_sethandler @130 rva 0x1b940
- libssh2_userauth_authenticated @131 rva 0x2e570
- libssh2_userauth_banner @132 rva 0x2e530
- libssh2_userauth_hostbased_fromfile_ex @133 rva 0x2ec00
- libssh2_userauth_keyboard_interactive_ex @134 rva 0x30ac0
- libssh2_userauth_list @135 rva 0x2dfd0
- libssh2_userauth_password_ex @136 rva 0x2e580
- libssh2_userauth_publickey @137 rva 0x30a20
- libssh2_userauth_publickey_fromfile_ex @138 rva 0x30830
- libssh2_userauth_publickey_frommemory @139 rva 0x305d0
- libssh2_userauth_publickey_sk @140 rva 0x31180
- libssh2_version @141 rva 0x317f0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
