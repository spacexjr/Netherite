# libngtcp2_crypto_gnutls-8.dll

## Identity

- path: `./Minecraft26.63GDK/libngtcp2_crypto_gnutls-8.dll`
- size: 47837 bytes
- sha256: `93782652b88e354c8aa983856352612522f96f4edbad80ae1949ca9db2119aa5`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x280eb0000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1782901518
- TLS: true
- TLS callbacks: 0x6500, 0x64e0
- x64 exception-directory functions: 121
- relocation blocks (approx): 8

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x6760 | 0x400 | 0x6800 | XR |
| .data | 0x8000 | 0xa0 | 0x6c00 | 0x200 | RW |
| .rdata | 0x9000 | 0xd90 | 0x6e00 | 0xe00 | R |
| .pdata | 0xa000 | 0x5ac | 0x7c00 | 0x600 | R |
| .xdata | 0xb000 | 0x540 | 0x8200 | 0x600 | R |
| .bss | 0xc000 | 0x130 | 0x0 | 0x0 | RW |
| .edata | 0xd000 | 0x862 | 0x8800 | 0xa00 | R |
| .idata | 0xe000 | 0x11ec | 0x9200 | 0x1200 | R |
| .tls | 0x10000 | 0x10 | 0xa400 | 0x200 | RW |
| .reloc | 0x11000 | 0x54 | 0xa600 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 20 | no |
| libgnutls-30.dll | 29 | no |
| libngtcp2-16.dll | 32 | no |

## Exports

- ngtcp2_crypto_aead_ctx_decrypt_init @1 rva 0x1910
- ngtcp2_crypto_aead_ctx_encrypt_init @2 rva 0x1890
- ngtcp2_crypto_aead_ctx_free @3 rva 0x1990
- ngtcp2_crypto_aead_keylen @4 rva 0x1860
- ngtcp2_crypto_aead_noncelen @5 rva 0x1870
- ngtcp2_crypto_client_initial_cb @6 rva 0x5e00
- ngtcp2_crypto_ctx_tls @7 rva 0x16a0
- ngtcp2_crypto_ctx_tls_early @8 rva 0x1770
- ngtcp2_crypto_decrypt @9 rva 0x1d60
- ngtcp2_crypto_decrypt_cb @10 rva 0x4bd0
- ngtcp2_crypto_delete_crypto_aead_ctx_cb @11 rva 0x61a0
- ngtcp2_crypto_delete_crypto_cipher_ctx_cb @12 rva 0x61b0
- ngtcp2_crypto_derive_and_install_rx_key @13 rva 0x3710
- ngtcp2_crypto_derive_and_install_tx_key @14 rva 0x3b30
- ngtcp2_crypto_encrypt @15 rva 0x1cb0
- ngtcp2_crypto_encrypt_cb @16 rva 0x2210
- ngtcp2_crypto_generate_regular_token @17 rva 0x5990
- ngtcp2_crypto_generate_regular_token2 @18 rva 0x5a40
- ngtcp2_crypto_generate_retry_token @19 rva 0x4da0
- ngtcp2_crypto_generate_retry_token2 @20 rva 0x5360
- ngtcp2_crypto_generate_stateless_reset_token @21 rva 0x4d00
- ngtcp2_crypto_get_path_challenge_data2_cb @22 rva 0x2080
- ngtcp2_crypto_get_path_challenge_data_cb @23 rva 0x2050
- ngtcp2_crypto_gnutls_configure_client_session @24 rva 0x2170
- ngtcp2_crypto_gnutls_configure_server_session @25 rva 0x20d0
- ngtcp2_crypto_gnutls_from_gnutls_record_encryption_level @26 rva 0x1f40
- ngtcp2_crypto_gnutls_from_ngtcp2_encryption_level @27 rva 0x1f60
- ngtcp2_crypto_hkdf @28 rva 0x1b60
- ngtcp2_crypto_hkdf_expand @29 rva 0x1ad0
- ngtcp2_crypto_hkdf_extract @30 rva 0x1a50
- ngtcp2_crypto_hp_mask @31 rva 0x1e30
- ngtcp2_crypto_hp_mask_cb @32 rva 0x2270
- ngtcp2_crypto_md_hashlen @33 rva 0x1840
- ngtcp2_crypto_md_init @34 rva 0x2ba0
- ngtcp2_crypto_packet_protection_ivlen @35 rva 0x2e70
- ngtcp2_crypto_read_write_crypto_data @36 rva 0x1f80
- ngtcp2_crypto_recv_client_initial_cb @37 rva 0x5f00
- ngtcp2_crypto_recv_crypto_data_cb @38 rva 0x61c0
- ngtcp2_crypto_recv_retry_cb @39 rva 0x5ed0
- ngtcp2_crypto_update_key @40 rva 0x4710
- ngtcp2_crypto_update_key_cb @41 rva 0x4c30
- ngtcp2_crypto_verify_regular_token @42 rva 0x59c0
- ngtcp2_crypto_verify_regular_token2 @43 rva 0x5a70
- ngtcp2_crypto_verify_retry_token @44 rva 0x5070
- ngtcp2_crypto_verify_retry_token2 @45 rva 0x5630
- ngtcp2_crypto_version_negotiation_cb @46 rva 0x5f30
- ngtcp2_crypto_write_connection_close @47 rva 0x5a90
- ngtcp2_crypto_write_retry @48 rva 0x5cd0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
