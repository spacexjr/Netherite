# xcurl_real.dll

## Identity

- path: `./Minecraft26.63GDK/xcurl_real.dll`
- size: 1379962 bytes
- sha256: `013cf02eccf220ae58c8b681392e617502fa498aeaad916092c4615b9279add2`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2bf3c0000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783323591
- TLS: true
- TLS callbacks: 0x10b390, 0x10b370
- x64 exception-directory functions: 2044
- relocation blocks (approx): 312

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x112710 | 0x400 | 0x112800 | XR |
| .data | 0x114000 | 0xf50 | 0x112c00 | 0x1000 | RW |
| .rdata | 0x115000 | 0x20860 | 0x113c00 | 0x20a00 | R |
| .pdata | 0x136000 | 0x5fd0 | 0x134600 | 0x6000 | R |
| .xdata | 0x13c000 | 0x5f58 | 0x13a600 | 0x6000 | R |
| .bss | 0x142000 | 0x1030 | 0x0 | 0x0 | RW |
| .edata | 0x144000 | 0xae7 | 0x140600 | 0xc00 | R |
| .idata | 0x145000 | 0x71b0 | 0x141200 | 0x7200 | R |
| .tls | 0x14d000 | 0x10 | 0x148400 | 0x200 | RW |
| .rsrc | 0x14e000 | 0x3f8 | 0x148600 | 0x400 | R |
| .reloc | 0x14f000 | 0xc30 | 0x148a00 | 0xe00 | R |

## Imports

| library | functions | delay |
|---|---|---|
| bcrypt.dll | 1 | no |
| libbrotlidec.dll | 5 | no |
| CRYPT32.dll | 6 | no |
| libidn2-0.dll | 4 | no |
| IPHLPAPI.DLL | 1 | no |
| KERNEL32.dll | 48 | no |
| msvcrt.dll | 82 | no |
| libnghttp2-14.dll | 47 | no |
| libnghttp3-9.dll | 21 | no |
| libngtcp2-16.dll | 42 | no |
| libngtcp2_crypto_ossl-0.dll | 15 | no |
| libpsl-5.dll | 5 | no |
| Secur32.dll | 1 | no |
| libssh2-1.dll | 63 | no |
| WLDAP32.dll | 18 | no |
| WS2_32.dll | 36 | no |
| libzstd.dll | 5 | no |
| libcrypto-3-x64.dll | 181 | no |
| libssl-3-x64.dll | 66 | no |
| zlib1.dll | 6 | no |

## Exports

- curl_easy_cleanup @1 rva 0xe6bc0
- curl_easy_duphandle @2 rva 0x97c20
- curl_easy_escape @3 rva 0x20bb0
- curl_easy_getinfo @4 rva 0x59120
- curl_easy_header @5 rva 0x22cd0
- curl_easy_init @6 rva 0x981a0
- curl_easy_nextheader @7 rva 0x22ff0
- curl_easy_option_by_id @8 rva 0x20b40
- curl_easy_option_by_name @9 rva 0x20a50
- curl_easy_option_next @10 rva 0x20b80
- curl_easy_pause @11 rva 0x95d50
- curl_easy_perform @12 rva 0x1019a0
- curl_easy_recv @13 rva 0x5b160
- curl_easy_reset @14 rva 0xe7db0
- curl_easy_send @15 rva 0x5c830
- curl_easy_setopt @16 rva 0xe6a10
- curl_easy_ssls_export @17 rva 0x209a0
- curl_easy_ssls_import @18 rva 0x20990
- curl_easy_strerror @19 rva 0x82050
- curl_easy_unescape @20 rva 0x21070
- curl_easy_upkeep @21 rva 0x5c7f0
- curl_escape @22 rva 0x20e70
- curl_formadd @23 rva 0x28490
- curl_formfree @24 rva 0x21260
- curl_formget @25 rva 0x57b50
- curl_free @26 rva 0x1b50
- curl_getdate @27 rva 0x7bae0
- curl_getenv @28 rva 0x217e0
- curl_global_cleanup @29 rva 0x208c0
- curl_global_init @30 rva 0x89fe0
- curl_global_init_mem @31 rva 0x89ee0
- curl_global_sslset @32 rva 0xa7740
- curl_global_trace @33 rva 0x7f2f0
- curl_maprintf @34 rva 0x58250
- curl_mfprintf @35 rva 0x5a3f0
- curl_mime_addpart @36 rva 0x26740
- curl_mime_data @37 rva 0x26880
- curl_mime_data_cb @38 rva 0x26e10
- curl_mime_encoder @39 rva 0x26ca0
- curl_mime_filedata @40 rva 0x269c0
- curl_mime_filename @41 rva 0x26820
- curl_mime_free @42 rva 0x263f0
- curl_mime_headers @43 rva 0x26d80
- curl_mime_init @44 rva 0x265f0
- curl_mime_name @45 rva 0x267c0
- curl_mime_subparts @46 rva 0x27bf0
- curl_mime_type @47 rva 0x26c40
- curl_mprintf @48 rva 0x5a380
- curl_msnprintf @49 rva 0x291d0
- curl_msprintf @50 rva 0x5a320
- curl_multi_add_handle @51 rva 0xec2d0
- curl_multi_assign @52 rva 0x5cdb0
- curl_multi_cleanup @53 rva 0xebaf0
- curl_multi_fdset @54 rva 0x76750
- curl_multi_get_handles @55 rva 0x5cf00
- curl_multi_get_offt @56 rva 0x5d000
- curl_multi_info_read @57 rva 0x5ca80
- curl_multi_init @58 rva 0xe7840
- curl_multi_notify_disable @59 rva 0x5f8f0
- curl_multi_notify_enable @60 rva 0x5f880
- curl_multi_perform @61 rva 0x101980
- curl_multi_poll @62 rva 0x77db0
- curl_multi_remove_handle @63 rva 0xed0c0
- curl_multi_setopt @64 rva 0x9b980
- curl_multi_socket @65 rva 0x100c80
- curl_multi_socket_action @66 rva 0x100f30
- curl_multi_socket_all @67 rva 0x101cc0
- curl_multi_strerror @68 rva 0x862e0
- curl_multi_timeout @69 rva 0x5f300
- curl_multi_wait @70 rva 0x77d90
- curl_multi_waitfds @71 rva 0x76ce0
- curl_multi_wakeup @72 rva 0x5ca30
- curl_mvaprintf @73 rva 0x56470
- curl_mvfprintf @74 rva 0x5abb0
- curl_mvprintf @75 rva 0x5ab80
- curl_mvsnprintf @76 rva 0x2cb30
- curl_mvsprintf @77 rva 0x5ab60
- curl_pushheader_byname @78 rva 0x253d0
- curl_pushheader_bynum @79 rva 0x25390
- curl_share_cleanup @80 rva 0xe6aa0
- curl_share_init @81 rva 0xe5a20
- curl_share_setopt @82 rva 0xa9d20
- curl_share_strerror @83 rva 0x863e0
- curl_slist_append @84 rva 0x705e0
- curl_slist_free_all @85 rva 0x70730
- curl_strequal @86 rva 0x79100
- curl_strnequal @87 rva 0x797b0
- curl_unescape @88 rva 0x20ff0
- curl_url @89 rva 0x9e0f0
- curl_url_cleanup @90 rva 0x9e110
- curl_url_dup @91 rva 0x9e140
- curl_url_get @92 rva 0xd17a0
- curl_url_set @93 rva 0xd3da0
- curl_url_strerror @94 rva 0x86460
- curl_version @95 rva 0x9e610
- curl_version_info @96 rva 0x9e910
- curl_ws_meta @97 rva 0xa0440
- curl_ws_recv @98 rva 0x9f140
- curl_ws_send @99 rva 0x9fb80
- curl_ws_start_frame @100 rva 0xa0500

## Portability

- category: **B** (Reimplementable)
- rationale: no known direct Linux equivalent; candidate for Rust reconstruction
- priority: 10

## Status

- analysis: parsed
- implementation: not started
- validation: none
