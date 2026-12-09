# libp11-kit-0.dll

## Identity

- path: `./Minecraft26.63GDK/libp11-kit-0.dll`
- size: 1647166 bytes
- sha256: `a63f7c015458d04ba851b51be5ed05888927cbe57af4a87c354e589e84fee5eb`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x247be0000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783752284
- TLS: true
- TLS callbacks: 0xf1e10, 0xf1df0
- x64 exception-directory functions: 7772
- relocation blocks (approx): 2176

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xf9560 | 0x400 | 0xf9600 | XR |
| .data | 0xfb000 | 0xe860 | 0xf9a00 | 0xea00 | RW |
| .rdata | 0x10a000 | 0x5a120 | 0x108400 | 0x5a200 | R |
| .pdata | 0x165000 | 0x16c50 | 0x162600 | 0x16e00 | R |
| .xdata | 0x17c000 | 0xffe4 | 0x179400 | 0x10000 | R |
| .bss | 0x18c000 | 0x15e0 | 0x0 | 0x0 | RW |
| .edata | 0x18e000 | 0xe2f | 0x189400 | 0x1000 | R |
| .idata | 0x18f000 | 0x11fc | 0x18a400 | 0x1200 | R |
| .tls | 0x191000 | 0x10 | 0x18b600 | 0x200 | RW |
| .reloc | 0x192000 | 0x5504 | 0x18b800 | 0x5600 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libffi-8.dll | 6 | no |
| libintl-8.dll | 2 | no |
| KERNEL32.dll | 44 | no |
| msvcrt.dll | 74 | no |
| SHELL32.dll | 1 | no |

## Exports

- C_GetFunctionList @1 rva 0x5dd0
- C_GetInterface @2 rva 0x5f60
- C_GetInterfaceList @3 rva 0x5e60
- p11_kit_be_loud @4 rva 0x10650
- p11_kit_be_quiet @5 rva 0x10620
- p11_kit_check_version @6 rva 0x107e0
- p11_kit_config_option @7 rva 0x25bb0
- p11_kit_finalize_module @8 rva 0x26720
- p11_kit_finalize_registered @9 rva 0x24f00
- p11_kit_initialize_module @10 rva 0x263f0
- p11_kit_initialize_registered @11 rva 0x250e0
- p11_kit_iter_add_callback @12 rva 0x12420
- p11_kit_iter_add_filter @13 rva 0x124d0
- p11_kit_iter_begin @14 rva 0x12550
- p11_kit_iter_begin_with @15 rva 0x125f0
- p11_kit_iter_destroy_object @16 rva 0x12dd0
- p11_kit_iter_free @17 rva 0x13380
- p11_kit_iter_get_attributes @18 rva 0x12e60
- p11_kit_iter_get_kind @19 rva 0x12b70
- p11_kit_iter_get_module @20 rva 0x12bd0
- p11_kit_iter_get_object @21 rva 0x12d90
- p11_kit_iter_get_session @22 rva 0x12d20
- p11_kit_iter_get_slot @23 rva 0x12c30
- p11_kit_iter_get_slot_info @24 rva 0x12ca0
- p11_kit_iter_get_token @25 rva 0x12ce0
- p11_kit_iter_keep_session @26 rva 0x132d0
- p11_kit_iter_load_attributes @27 rva 0x12f70
- p11_kit_iter_new @28 rva 0x12300
- p11_kit_iter_next @29 rva 0x12760
- p11_kit_iter_set_uri @30 rva 0x120a0
- p11_kit_load_initialize_module @31 rva 0x269b0
- p11_kit_message @32 rva 0x10680
- p11_kit_module_finalize @33 rva 0x268f0
- p11_kit_module_for_name @34 rva 0x259d0
- p11_kit_module_get_filename @35 rva 0x25560
- p11_kit_module_get_flags @36 rva 0x25620
- p11_kit_module_get_name @37 rva 0x25460
- p11_kit_module_initialize @38 rva 0x26840
- p11_kit_module_load @39 rva 0x265a0
- p11_kit_module_release @40 rva 0x22f80
- p11_kit_modules_finalize @41 rva 0x26030
- p11_kit_modules_finalize_and_release @42 rva 0x26260
- p11_kit_modules_initialize @43 rva 0x25ff0
- p11_kit_modules_load @44 rva 0x25ed0
- p11_kit_modules_load_and_initialize @45 rva 0x26210
- p11_kit_modules_release @46 rva 0x26100
- p11_kit_override_system_files @47 rva 0x24420
- p11_kit_pin_file_callback @48 rva 0x27160
- p11_kit_pin_get_length @49 rva 0x27480
- p11_kit_pin_get_value @50 rva 0x27460
- p11_kit_pin_new @51 rva 0x27300
- p11_kit_pin_new_for_buffer @52 rva 0x273f0
- p11_kit_pin_new_for_string @53 rva 0x273d0
- p11_kit_pin_ref @54 rva 0x27490
- p11_kit_pin_register_callback @55 rva 0x26be0
- p11_kit_pin_request @56 rva 0x26f50
- p11_kit_pin_unref @57 rva 0x274c0
- p11_kit_pin_unregister_callback @58 rva 0x26e20
- p11_kit_registered_module_to_name @59 rva 0x25520
- p11_kit_registered_modules @60 rva 0x25320
- p11_kit_registered_name_to_module @61 rva 0x258c0
- p11_kit_registered_option @62 rva 0x25ae0
- p11_kit_remote_serve_module @63 rva 0xfa30
- p11_kit_remote_serve_token @64 rva 0xfcd0
- p11_kit_remote_serve_tokens @65 rva 0xfe00
- p11_kit_set_progname @66 rva 0x106d0
- p11_kit_space_strdup @67 rva 0x10570
- p11_kit_space_strlen @68 rva 0x10500
- p11_kit_strerror @69 rva 0x27520
- p11_kit_uri_any_unrecognized @70 rva 0x39c90
- p11_kit_uri_clear_attribute @71 rva 0x39980
- p11_kit_uri_clear_attributes @72 rva 0x39b30
- p11_kit_uri_format @73 rva 0x3a2a0
- p11_kit_uri_free @74 rva 0x3be50
- p11_kit_uri_get_attribute @75 rva 0x398c0
- p11_kit_uri_get_attributes @76 rva 0x399f0
- p11_kit_uri_get_module_info @77 rva 0x39240
- p11_kit_uri_get_module_name @78 rva 0x39eb0
- p11_kit_uri_get_module_path @79 rva 0x39f50
- p11_kit_uri_get_pin_source @80 rva 0x39d70
- p11_kit_uri_get_pin_value @81 rva 0x39cd0
- p11_kit_uri_get_pinfile @82 rva 0x39db0
- p11_kit_uri_get_slot_id @83 rva 0x39650
- p11_kit_uri_get_slot_info @84 rva 0x39390
- p11_kit_uri_get_token_info @85 rva 0x396c0
- p11_kit_uri_get_vendor_query @86 rva 0x39ff0
- p11_kit_uri_match_attributes @87 rva 0x39b80
- p11_kit_uri_match_module_info @88 rva 0x39320
- p11_kit_uri_match_slot_info @89 rva 0x39520
- p11_kit_uri_match_token_info @90 rva 0x39850
- p11_kit_uri_message @91 rva 0x3bec0
- p11_kit_uri_new @92 rva 0x3a210
- p11_kit_uri_parse @93 rva 0x3ab30
- p11_kit_uri_set_attribute @94 rva 0x39910
- p11_kit_uri_set_attributes @95 rva 0x39a80
- p11_kit_uri_set_module_name @96 rva 0x39ef0
- p11_kit_uri_set_module_path @97 rva 0x39f90
- p11_kit_uri_set_pin_source @98 rva 0x39df0
- p11_kit_uri_set_pin_value @99 rva 0x39d10
- p11_kit_uri_set_pinfile @100 rva 0x39e50
- p11_kit_uri_set_slot_id @101 rva 0x39690
- p11_kit_uri_set_unrecognized @102 rva 0x39c60
- p11_kit_uri_set_vendor_query @103 rva 0x3a080

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
