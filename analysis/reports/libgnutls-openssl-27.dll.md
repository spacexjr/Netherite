# libgnutls-openssl-27.dll

## Identity

- path: `./Minecraft26.63GDK/libgnutls-openssl-27.dll`
- size: 210838 bytes
- sha256: `6415be465e3ecb26d8fd1eb8f0b6f1bd47374301f5f6e91c86de018e2ae05805`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x38fda0000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783321993
- TLS: true
- TLS callbacks: 0x110d0, 0x110b0
- x64 exception-directory functions: 576
- relocation blocks (approx): 32

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x17c40 | 0x400 | 0x17e00 | XR |
| .data | 0x19000 | 0x1a0 | 0x18200 | 0x200 | RW |
| .rdata | 0x1a000 | 0x14080 | 0x18400 | 0x14200 | R |
| .pdata | 0x2f000 | 0x1b00 | 0x2c600 | 0x1c00 | R |
| .xdata | 0x31000 | 0x1604 | 0x2e200 | 0x1800 | R |
| .bss | 0x33000 | 0xe20 | 0x0 | 0x0 | RW |
| .edata | 0x34000 | 0x823 | 0x2fa00 | 0xa00 | R |
| .idata | 0x35000 | 0x162c | 0x30400 | 0x1800 | R |
| .tls | 0x37000 | 0x10 | 0x31c00 | 0x200 | RW |
| .reloc | 0x38000 | 0x144 | 0x31e00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libgnutls-30.dll | 41 | no |
| KERNEL32.dll | 38 | no |
| msvcrt.dll | 62 | no |
| WS2_32.dll | 4 | no |

## Exports

- BIO_get_fd @1 rva 0x1f90
- BIO_new_socket @2 rva 0x1fb0
- ERR_error_string @3 rva 0x2000
- ERR_get_error @4 rva 0x1fe0
- MD5 @5 rva 0x20f0
- MD5_Final @6 rva 0x20e0
- MD5_Init @7 rva 0x20b0
- MD5_Update @8 rva 0x20d0
- OpenSSL_add_all_algorithms @9 rva 0x1350
- RAND_bytes @10 rva 0x2030
- RAND_egd_bytes @11 rva 0x20a0
- RAND_file_name @12 rva 0x2070
- RAND_load_file @13 rva 0x2080
- RAND_pseudo_bytes @14 rva 0x2050
- RAND_seed @15 rva 0x2020
- RAND_status @16 rva 0x2010
- RAND_write_file @17 rva 0x2090
- RIPEMD160 @18 rva 0x2160
- RIPEMD160_Final @19 rva 0x2150
- RIPEMD160_Init @20 rva 0x2120
- RIPEMD160_Update @21 rva 0x2140
- SSL_CIPHER_description @22 rva 0x1d50
- SSL_CIPHER_get_bits @23 rva 0x1cd0
- SSL_CIPHER_get_name @24 rva 0x1ca0
- SSL_CIPHER_get_version @25 rva 0x1d10
- SSL_CTX_free @26 rva 0x1390
- SSL_CTX_new @27 rva 0x1360
- SSL_CTX_sess_accept @28 rva 0x1520
- SSL_CTX_sess_accept_good @29 rva 0x1530
- SSL_CTX_sess_accept_renegotiate @30 rva 0x1540
- SSL_CTX_sess_connect @31 rva 0x14f0
- SSL_CTX_sess_connect_good @32 rva 0x1500
- SSL_CTX_sess_connect_renegotiate @33 rva 0x1510
- SSL_CTX_sess_hits @34 rva 0x1550
- SSL_CTX_sess_misses @35 rva 0x1560
- SSL_CTX_sess_number @36 rva 0x14e0
- SSL_CTX_sess_timeouts @37 rva 0x1570
- SSL_CTX_set_cipher_list @38 rva 0x14d0
- SSL_CTX_set_default_verify_paths @39 rva 0x13b0
- SSL_CTX_set_mode @40 rva 0x14c0
- SSL_CTX_set_options @41 rva 0x14b0
- SSL_CTX_set_verify @42 rva 0x14a0
- SSL_CTX_use_PrivateKey_file @43 rva 0x1430
- SSL_CTX_use_certificate_file @44 rva 0x13c0
- SSL_accept @45 rva 0x1900
- SSL_connect @46 rva 0x17d0
- SSL_free @47 rva 0x1660
- SSL_get_current_cipher @48 rva 0x1c30
- SSL_get_error @49 rva 0x16a0
- SSL_get_peer_certificate @50 rva 0x1780
- SSL_library_init @51 rva 0x1330
- SSL_load_error_strings @52 rva 0x1690
- SSL_new @53 rva 0x1580
- SSL_pending @54 rva 0x1750
- SSL_read @55 rva 0x1960
- SSL_set_bio @56 rva 0x1730
- SSL_set_connect_state @57 rva 0x1740
- SSL_set_fd @58 rva 0x16b0
- SSL_set_rfd @59 rva 0x16d0
- SSL_set_verify @60 rva 0x1770
- SSL_set_wfd @61 rva 0x1700
- SSL_shutdown @62 rva 0x1910
- SSL_want @63 rva 0x19e0
- SSL_write @64 rva 0x19a0
- SSLv23_client_method @65 rva 0x19f0
- SSLv23_server_method @66 rva 0x1a30
- SSLv3_client_method @67 rva 0x1a70
- SSLv3_server_method @68 rva 0x1ae0
- TLSv1_client_method @69 rva 0x1b50
- TLSv1_server_method @70 rva 0x1bc0
- X509_NAME_oneline @71 rva 0x1ef0
- X509_free @72 rva 0x1f80
- X509_get_issuer_name @73 rva 0x1ea0
- X509_get_subject_name @74 rva 0x1e50

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
