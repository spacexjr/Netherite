# libcares-2.dll

## Identity

- path: `./Minecraft26.63GDK/libcares-2.dll`
- size: 278136 bytes
- sha256: `0acf48c38681e40d13288e9dc0215cbaed214e2458651328d1b78ea113066214`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x3830c0000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783461599
- TLS: true
- TLS callbacks: 0x2e7e0, 0x2e7c0
- x64 exception-directory functions: 769
- relocation blocks (approx): 21

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x35200 | 0x400 | 0x35200 | XR |
| .data | 0x37000 | 0x120 | 0x35600 | 0x200 | RW |
| .rdata | 0x38000 | 0x4710 | 0x35800 | 0x4800 | R |
| .pdata | 0x3d000 | 0x240c | 0x3a000 | 0x2600 | R |
| .xdata | 0x40000 | 0x1ec0 | 0x3c600 | 0x2000 | R |
| .bss | 0x42000 | 0xb40 | 0x0 | 0x0 | RW |
| .edata | 0x43000 | 0x25b6 | 0x3e600 | 0x2600 | R |
| .idata | 0x46000 | 0x12c4 | 0x40c00 | 0x1400 | R |
| .tls | 0x48000 | 0x10 | 0x42000 | 0x200 | RW |
| .rsrc | 0x49000 | 0x408 | 0x42200 | 0x600 | R |
| .reloc | 0x4a000 | 0xd4 | 0x42800 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 8 | no |
| IPHLPAPI.DLL | 10 | no |
| KERNEL32.dll | 38 | no |
| msvcrt.dll | 49 | no |
| WS2_32.dll | 21 | no |

## Exports

- ares_array_at @1 rva 0x16790
- ares_array_at_const @2 rva 0x167c0
- ares_array_claim_at @3 rva 0x17450
- ares_array_create @4 rva 0x16730
- ares_array_destroy @5 rva 0x16840
- ares_array_finish @6 rva 0x168b0
- ares_array_first @7 rva 0x17390
- ares_array_first_const @8 rva 0x173f0
- ares_array_insert_at @9 rva 0x169e0
- ares_array_insert_first @10 rva 0x16d30
- ares_array_insert_last @11 rva 0x16b90
- ares_array_insertdata_at @12 rva 0x16ea0
- ares_array_insertdata_first @13 rva 0x17210
- ares_array_insertdata_last @14 rva 0x17060
- ares_array_last @15 rva 0x173c0
- ares_array_last_const @16 rva 0x17420
- ares_array_len @17 rva 0x16770
- ares_array_remove_at @18 rva 0x17550
- ares_array_remove_first @19 rva 0x17630
- ares_array_remove_last @20 rva 0x176b0
- ares_array_set_size @21 rva 0x16940
- ares_array_sort @22 rva 0x167f0
- ares_buf_append @23 rva 0x27050
- ares_buf_append_be16 @24 rva 0x27300
- ares_buf_append_be32 @25 rva 0x27430
- ares_buf_append_byte @26 rva 0x271d0
- ares_buf_append_finish @27 rva 0x276e0
- ares_buf_append_num_dec @28 rva 0x292b0
- ares_buf_append_num_hex @29 rva 0x29470
- ares_buf_append_start @30 rva 0x275b0
- ares_buf_append_str @31 rva 0x295e0
- ares_buf_begins_with @32 rva 0x28b80
- ares_buf_consume @33 rva 0x27c60
- ares_buf_consume_charset @34 rva 0x283e0
- ares_buf_consume_line @35 rva 0x28190
- ares_buf_consume_nonwhitespace @36 rva 0x28120
- ares_buf_consume_until_charset @37 rva 0x28210
- ares_buf_consume_until_seq @38 rva 0x28320
- ares_buf_consume_whitespace @39 rva 0x28080
- ares_buf_create @40 rva 0x26dc0
- ares_buf_create_const @41 rva 0x26de0
- ares_buf_destroy @42 rva 0x26e30
- ares_buf_fetch_be16 @43 rva 0x27c90
- ares_buf_fetch_be32 @44 rva 0x27ce0
- ares_buf_fetch_bytes @45 rva 0x27d30
- ares_buf_fetch_bytes_dup @46 rva 0x27dc0
- ares_buf_fetch_bytes_into_buf @47 rva 0x27fb0
- ares_buf_fetch_str_dup @48 rva 0x27ea0
- ares_buf_finish_bin @49 rva 0x276f0
- ares_buf_finish_str @50 rva 0x27810
- ares_buf_get_position @51 rva 0x28f00
- ares_buf_hexdump @52 rva 0x29740
- ares_buf_len @53 rva 0x28be0
- ares_buf_load_file @54 rva 0x29bf0
- ares_buf_parse_dns_binstr @55 rva 0x28f40
- ares_buf_parse_dns_str @56 rva 0x290d0
- ares_buf_peek @57 rva 0x28c00
- ares_buf_peek_byte @58 rva 0x28eb0
- ares_buf_reclaim @59 rva 0x26e60
- ares_buf_replace @60 rva 0x28c40
- ares_buf_set_length @61 rva 0x27010
- ares_buf_set_position @62 rva 0x28f20
- ares_buf_split @63 rva 0x28480
- ares_buf_split_str @64 rva 0x28ac0
- ares_buf_split_str_array @65 rva 0x28920
- ares_buf_tag @66 rva 0x27930
- ares_buf_tag_clear @67 rva 0x27970
- ares_buf_tag_fetch @68 rva 0x279a0
- ares_buf_tag_fetch_bytes @69 rva 0x27a10
- ares_buf_tag_fetch_constbuf @70 rva 0x27a80
- ares_buf_tag_fetch_strdup @71 rva 0x27bc0
- ares_buf_tag_fetch_string @72 rva 0x27b20
- ares_buf_tag_length @73 rva 0x279e0
- ares_buf_tag_rollback @74 rva 0x27940
- ares_cancel @75 rva 0x1e60
- ares_create_query @76 rva 0x1c090
- ares_destroy @77 rva 0x37c0
- ares_destroy_options @78 rva 0x8f40
- ares_dns_addr_to_ptr @79 rva 0x25230
- ares_dns_class_fromstr @80 rva 0x1f0d0
- ares_dns_class_tostr @81 rva 0x1e670
- ares_dns_opcode_tostr @82 rva 0x1e6d0
- ares_dns_opt_get_datatype @83 rva 0x1f210
- ares_dns_opt_get_name @84 rva 0x1f270
- ares_dns_parse @85 rva 0x22030
- ares_dns_pton @86 rva 0x6d60
- ares_dns_rcode_tostr @87 rva 0x1f420
- ares_dns_rec_type_fromstr @88 rva 0x1f150
- ares_dns_rec_type_tostr @89 rva 0x1e4e0
- ares_dns_record_create @90 rva 0x22d60
- ares_dns_record_destroy @91 rva 0x22f60
- ares_dns_record_duplicate @92 rva 0x25770
- ares_dns_record_get_flags @93 rva 0x22f00
- ares_dns_record_get_id @94 rva 0x22ec0
- ares_dns_record_get_opcode @95 rva 0x22f20
- ares_dns_record_get_rcode @96 rva 0x22f40
- ares_dns_record_query_add @97 rva 0x22fd0
- ares_dns_record_query_cnt @98 rva 0x22fb0
- ares_dns_record_query_get @99 rva 0x231a0
- ares_dns_record_query_set_name @100 rva 0x230c0
- ares_dns_record_query_set_type @101 rva 0x23140
- ares_dns_record_rr_add @102 rva 0x23330
- ares_dns_record_rr_cnt @103 rva 0x23220
- ares_dns_record_rr_del @104 rva 0x234c0
- ares_dns_record_rr_get @105 rva 0x23570
- ares_dns_record_rr_get_const @106 rva 0x23610
- ares_dns_record_set_id @107 rva 0x22ee0
- ares_dns_rr_add_abin @108 rva 0x241d0
- ares_dns_rr_del_abin @109 rva 0x24160
- ares_dns_rr_del_opt_byid @110 rva 0x25160
- ares_dns_rr_get_abin @111 rva 0x240e0
- ares_dns_rr_get_abin_cnt @112 rva 0x24080
- ares_dns_rr_get_addr @113 rva 0x23730
- ares_dns_rr_get_addr6 @114 rva 0x23ab0
- ares_dns_rr_get_bin @115 rva 0x23f50
- ares_dns_rr_get_class @116 rva 0x236f0
- ares_dns_rr_get_keys @117 rva 0x1ef30
- ares_dns_rr_get_name @118 rva 0x236b0
- ares_dns_rr_get_opt @119 rva 0x246f0
- ares_dns_rr_get_opt_byid @120 rva 0x247c0
- ares_dns_rr_get_opt_cnt @121 rva 0x24680
- ares_dns_rr_get_str @122 rva 0x24310
- ares_dns_rr_get_ttl @123 rva 0x23710
- ares_dns_rr_get_type @124 rva 0x236d0
- ares_dns_rr_get_u16 @125 rva 0x23e90
- ares_dns_rr_get_u32 @126 rva 0x23ef0
- ares_dns_rr_get_u8 @127 rva 0x23e30
- ares_dns_rr_key_datatype @128 rva 0x1ec20
- ares_dns_rr_key_to_rec_type @129 rva 0x1e460
- ares_dns_rr_key_tostr @130 rva 0x1e750
- ares_dns_rr_set_addr @131 rva 0x248c0
- ares_dns_rr_set_addr6 @132 rva 0x24940
- ares_dns_rr_set_bin @133 rva 0x24c70
- ares_dns_rr_set_opt @134 rva 0x25090
- ares_dns_rr_set_str @135 rva 0x24e10
- ares_dns_rr_set_u16 @136 rva 0x24a30
- ares_dns_rr_set_u32 @137 rva 0x24aa0
- ares_dns_rr_set_u8 @138 rva 0x249c0
- ares_dns_section_tostr @139 rva 0x1f1d0
- ares_dns_write @140 rva 0x26cb0
- ares_dup @141 rva 0x7f10
- ares_expand_name @142 rva 0x1c3d0
- ares_expand_string @143 rva 0x1c680
- ares_fds @144 rva 0x1c800
- ares_free @145 rva 0x8420
- ares_free_array @146 rva 0x2a6e0
- ares_free_data @147 rva 0x3660
- ares_free_hostent @148 rva 0x3af0
- ares_free_string @149 rva 0x3ba0
- ares_freeaddrinfo @150 rva 0x3c30
- ares_get_servers @151 rva 0x14750
- ares_get_servers_csv @152 rva 0x14d80
- ares_get_servers_ports @153 rva 0x14850
- ares_getaddrinfo @154 rva 0x4570
- ares_gethostbyaddr @155 rva 0x5020
- ares_gethostbyname @156 rva 0x55e0
- ares_gethostbyname_file @157 rva 0x56c0
- ares_getnameinfo @158 rva 0x6210
- ares_getsock @159 rva 0x1ca00
- ares_htable_asvp_create @160 rva 0x18210
- ares_htable_asvp_destroy @161 rva 0x181e0
- ares_htable_asvp_get @162 rva 0x18400
- ares_htable_asvp_get_direct @163 rva 0x18460
- ares_htable_asvp_insert @164 rva 0x18370
- ares_htable_asvp_keys @165 rva 0x18280
- ares_htable_asvp_num_keys @166 rva 0x184f0
- ares_htable_asvp_remove @167 rva 0x184c0
- ares_htable_dict_create @168 rva 0x185d0
- ares_htable_dict_destroy @169 rva 0x185a0
- ares_htable_dict_get @170 rva 0x186e0
- ares_htable_dict_get_direct @171 rva 0x18730
- ares_htable_dict_insert @172 rva 0x18640
- ares_htable_dict_keys @173 rva 0x187a0
- ares_htable_dict_num_keys @174 rva 0x18780
- ares_htable_dict_remove @175 rva 0x18760
- ares_htable_strvp_claim @176 rva 0x18b00
- ares_htable_strvp_create @177 rva 0x18960
- ares_htable_strvp_destroy @178 rva 0x18930
- ares_htable_strvp_get @179 rva 0x18a50
- ares_htable_strvp_get_direct @180 rva 0x18ab0
- ares_htable_strvp_insert @181 rva 0x189d0
- ares_htable_strvp_num_keys @182 rva 0x18b60
- ares_htable_strvp_remove @183 rva 0x18ae0
- ares_htable_szvp_create @184 rva 0x18c10
- ares_htable_szvp_destroy @185 rva 0x18be0
- ares_htable_szvp_get @186 rva 0x18d10
- ares_htable_szvp_get_direct @187 rva 0x18d70
- ares_htable_szvp_insert @188 rva 0x18c80
- ares_htable_szvp_num_keys @189 rva 0x18e00
- ares_htable_szvp_remove @190 rva 0x18dd0
- ares_htable_vpstr_create @191 rva 0x18eb0
- ares_htable_vpstr_destroy @192 rva 0x18e80
- ares_htable_vpstr_get @193 rva 0x18fa0
- ares_htable_vpstr_get_direct @194 rva 0x18ff0
- ares_htable_vpstr_insert @195 rva 0x18f20
- ares_htable_vpstr_num_keys @196 rva 0x19040
- ares_htable_vpstr_remove @197 rva 0x19020
- ares_htable_vpvp_create @198 rva 0x19110
- ares_htable_vpvp_destroy @199 rva 0x190e0
- ares_htable_vpvp_get @200 rva 0x19220

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
