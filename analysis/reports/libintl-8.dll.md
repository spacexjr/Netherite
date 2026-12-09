# libintl-8.dll

## Identity

- path: `./Minecraft26.63GDK/libintl-8.dll`
- size: 298731 bytes
- sha256: `0537c3dd2378218508ebe3cc416d72a99ee2d24ae1c5525e23458f32544ef861`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2209f0000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1769861809
- TLS: true
- TLS callbacks: 0x1ff80, 0x1ff60
- x64 exception-directory functions: 352
- relocation blocks (approx): 137

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x29750 | 0x400 | 0x29800 | XR |
| .data | 0x2b000 | 0x450 | 0x29c00 | 0x600 | RW |
| .rdata | 0x2c000 | 0x186a0 | 0x2a200 | 0x18800 | R |
| .pdata | 0x45000 | 0x1080 | 0x42a00 | 0x1200 | R |
| .xdata | 0x47000 | 0x1034 | 0x43c00 | 0x1200 | R |
| .bss | 0x49000 | 0x2e10 | 0x0 | 0x0 | RW |
| .edata | 0x4c000 | 0x143d | 0x44e00 | 0x1600 | R |
| .idata | 0x4e000 | 0xd94 | 0x46400 | 0xe00 | R |
| .tls | 0x4f000 | 0x10 | 0x47200 | 0x200 | RW |
| .rsrc | 0x50000 | 0x5e0 | 0x47400 | 0x600 | R |
| .reloc | 0x51000 | 0x560 | 0x47a00 | 0x600 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 3 | no |
| libiconv-2.dll | 2 | no |
| KERNEL32.dll | 28 | no |
| msvcrt.dll | 64 | no |

## Exports

- __imp_libintl_version @1 rva 0x2b270
- __printf__ @2 rva 0x6ac0
- _libintl_asnprintf @3 rva 0x17ee0
- _libintl_asnwprintf @4 rva 0x16d00
- _libintl_explode_name @5 rva 0x3d60
- _libintl_find_domain @6 rva 0x1c20
- _libintl_find_msg @7 rva 0x4340
- _libintl_free @8 rva 0x83b0
- _libintl_gettext_extract_plural @9 rva 0x61e0
- _libintl_gettext_free_exp @10 rva 0x55a0
- _libintl_gettext_germanic_plural @11 rva 0x2ca40
- _libintl_gettextparse @12 rva 0x5600
- _libintl_glwthread_mutex_destroy @13 rva 0x173b0
- _libintl_glwthread_mutex_init @14 rva 0x17240
- _libintl_glwthread_mutex_lock @15 rva 0x17270
- _libintl_glwthread_mutex_trylock @16 rva 0x172f0
- _libintl_glwthread_mutex_unlock @17 rva 0x17380
- _libintl_glwthread_once @18 rva 0x173e0
- _libintl_glwthread_recmutex_destroy @19 rva 0x176a0
- _libintl_glwthread_recmutex_init @20 rva 0x174e0
- _libintl_glwthread_recmutex_lock @21 rva 0x17510
- _libintl_glwthread_recmutex_trylock @22 rva 0x175b0
- _libintl_glwthread_recmutex_unlock @23 rva 0x17640
- _libintl_glwthread_rwlock_destroy @24 rva 0x17e10
- _libintl_glwthread_rwlock_init @25 rva 0x177e0
- _libintl_glwthread_rwlock_rdlock @26 rva 0x17840
- _libintl_glwthread_rwlock_tryrdlock @27 rva 0x17b10
- _libintl_glwthread_rwlock_trywrlock @28 rva 0x17bf0
- _libintl_glwthread_rwlock_unlock @29 rva 0x17cf0
- _libintl_glwthread_rwlock_wrlock @30 rva 0x179b0
- _libintl_hard_locale @31 rva 0x86f0
- _libintl_hash_string @32 rva 0x2040
- _libintl_language_preferences_default @33 rva 0x6310
- _libintl_load_domain @34 rva 0x20c0
- _libintl_locale_name @35 rva 0x8c50
- _libintl_locale_name_canonicalize @36 rva 0x8fa0
- _libintl_locale_name_default @37 rva 0xc8e0
- _libintl_locale_name_environ @38 rva 0x8ca0
- _libintl_locale_name_from_win32_LANGID @39 rva 0x9030
- _libintl_locale_name_from_win32_LCID @40 rva 0xc830
- _libintl_locale_name_posix @41 rva 0x8c20
- _libintl_locale_name_posix_unsafe @42 rva 0xc860
- _libintl_locale_name_thread @43 rva 0x8bf0
- _libintl_locale_name_thread_unsafe @44 rva 0xc840
- _libintl_locale_name_unsafe @45 rva 0xc900
- _libintl_log_untranslated @46 rva 0x67d0
- _libintl_make_l10nflist @47 rva 0x3600
- _libintl_mbsinit @48 rva 0xcfc0
- _libintl_mbszero @49 rva 0xd1a0
- _libintl_normalize_codeset @50 rva 0x3c30
- _libintl_printf_fetchargs @51 rva 0x17f30
- _libintl_printf_frexp @52 rva 0xd1b0
- _libintl_printf_frexpl @53 rva 0xd220
- _libintl_printf_parse @54 rva 0x18040
- _libintl_setlocale_null @55 rva 0xd370
- _libintl_setlocale_null_r @56 rva 0xd360
- _libintl_setlocale_null_r_unlocked @57 rva 0xd390
- _libintl_setlocale_null_unlocked @58 rva 0xd380
- _libintl_state_lock @59 rva 0x2b120
- _libintl_vasnprintf @60 rva 0x1a670
- _libintl_vasnwprintf @61 rva 0x10a10
- _libintl_wprintf_parse @62 rva 0xdf60
- _libintl_xmax @63 rva 0x17ed0
- _libintl_xsum @64 rva 0x17e80
- _libintl_xsum3 @65 rva 0x17e90
- _libintl_xsum4 @66 rva 0x17eb0
- _nl_expand_alias @67 rva 0x34b0
- _nl_msg_cat_cntr @68 rva 0x49030
- bind_textdomain_codeset @69 rva 0x80a0
- bindtextdomain @70 rva 0x8090
- c32isalnum @71 rva 0x80c0
- c32isalpha @72 rva 0x80f0
- c32isblank @73 rva 0x8120
- c32iscntrl @74 rva 0x8170
- c32isdigit @75 rva 0x81a0
- c32isgraph @76 rva 0x81d0
- c32islower @77 rva 0x8200
- c32isprint @78 rva 0x8230
- c32ispunct @79 rva 0x8280
- c32isspace @80 rva 0x82b0
- c32isupper @81 rva 0x82e0
- c32isxdigit @82 rva 0x8310
- c32tolower @83 rva 0x8350
- c32width @84 rva 0x8370
- dcgettext @85 rva 0x8040
- dcngettext @86 rva 0x8070
- dgettext @87 rva 0x8030
- dngettext @88 rva 0x8060
- fseterr @89 rva 0x8430
- getlocalename_l_unsafe @90 rva 0x8640
- gettext @91 rva 0x8020
- gl_consolesafe_fprintf @92 rva 0xd530
- gl_consolesafe_fwrite @93 rva 0xd4b0
- gl_consolesafe_printf @94 rva 0xd5c0
- gl_consolesafe_vfprintf @95 rva 0xd660
- gl_consolesafe_vprintf @96 rva 0xd6e0
- libintl_asprintf @97 rva 0x6de0
- libintl_bind_textdomain_codeset @98 rva 0x1b90
- libintl_bindtextdomain @99 rva 0x1b10
- libintl_dcgettext @100 rva 0x1bd0
- libintl_dcigettext @101 rva 0x4bf0
- libintl_dcngettext @102 rva 0x5520
- libintl_dgettext @103 rva 0x1c00
- libintl_dngettext @104 rva 0x5550
- libintl_fprintf @105 rva 0x6a40
- libintl_fwprintf @106 rva 0x6f40
- libintl_gettext @107 rva 0x1c10
- libintl_ngettext @108 rva 0x5570
- libintl_nl_current_default_domain @109 rva 0x2b188
- libintl_nl_default_default_domain @110 rva 0x2c5c8
- libintl_nl_default_dirname @111 rva 0x2c5b0
- libintl_nl_domain_bindings @112 rva 0x49040
- libintl_set_relocation_prefix @113 rva 0x80b0
- libintl_setlocale @114 rva 0x7880
- libintl_snprintf @115 rva 0x6d10
- libintl_sprintf @116 rva 0x6bd0
- libintl_swprintf @117 rva 0x70e0
- libintl_textdomain @118 rva 0x34c0
- libintl_vasprintf @119 rva 0x6d60
- libintl_version @120 rva 0x2b260
- libintl_vfprintf @121 rva 0x69a0
- libintl_vfwprintf @122 rva 0x6e70
- libintl_vprintf @123 rva 0x6a90
- libintl_vsnprintf @124 rva 0x6c70
- libintl_vsprintf @125 rva 0x6b30
- libintl_vswprintf @126 rva 0x7030
- libintl_vwprintf @127 rva 0x6f90
- libintl_wbindtextdomain @128 rva 0x1b50
- libintl_wprintf @129 rva 0x6fc0
- locale_charset @130 rva 0x8780
- mb_copy @131 rva 0xc980
- mb_width_aux @132 rva 0xc940
- mbiterf_next @133 rva 0xc9a0
- mbrtoc32 @134 rva 0xcb50
- mbsnlen @135 rva 0xcfe0
- memeq @136 rva 0xd770
- ngettext @137 rva 0x8050
- rpl_getcwd @138 rva 0x8440
- rpl_iswalnum @139 rva 0x16d50
- rpl_iswalpha @140 rva 0x16d70
- rpl_iswblank @141 rva 0x16d90
- rpl_iswcntrl @142 rva 0x16dd0
- rpl_iswdigit @143 rva 0x16df0
- rpl_iswgraph @144 rva 0x16e00
- rpl_iswlower @145 rva 0x16e20
- rpl_iswprint @146 rva 0x16e40
- rpl_iswpunct @147 rva 0x16e80
- rpl_iswspace @148 rva 0x16ea0
- rpl_iswupper @149 rva 0x16ec0
- rpl_iswxdigit @150 rva 0x16ee0
- rpl_localeconv @151 rva 0x8960
- rpl_pthread_once @152 rva 0xd300
- rpl_towlower @153 rva 0x16f10
- rpl_towupper @154 rva 0x16f30
- setlocale_messages @155 rva 0xd310
- setlocale_messages_null @156 rva 0xd350
- streq @157 rva 0xd790
- textdomain @158 rva 0x8080
- uc_is_alnum @159 rva 0xd810
- uc_is_alpha @160 rva 0xd870
- uc_is_blank @161 rva 0xd8d0
- uc_is_cntrl @162 rva 0xd920
- uc_is_digit @163 rva 0xd970
- uc_is_graph @164 rva 0xd9c0
- uc_is_lower @165 rva 0xda20
- uc_is_print @166 rva 0xda80
- uc_is_punct @167 rva 0xdae0
- uc_is_space @168 rva 0xdb40
- uc_is_upper @169 rva 0xdb90
- uc_is_xdigit @170 rva 0xdbf0
- uc_tolower @171 rva 0xd7b0
- uc_width @172 rva 0xdc40
- wcwidth @173 rva 0x16f50
- wgetcwd @174 rva 0x16fe0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
