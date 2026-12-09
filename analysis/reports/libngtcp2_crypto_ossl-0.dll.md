# libngtcp2_crypto_ossl-0.dll

## Identity

- path: `./Minecraft26.63GDK/libngtcp2_crypto_ossl-0.dll`
- size: 54767 bytes
- sha256: `11041b5a4fab9088f3bf8bbbc1f1f45bfb747280ac22284357cf016bb90d2a55`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x3b8420000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1782901518
- TLS: true
- TLS callbacks: 0x7830, 0x7810
- x64 exception-directory functions: 128
- relocation blocks (approx): 9

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x7aa0 | 0x400 | 0x7c00 | XR |
| .data | 0x9000 | 0xa0 | 0x8000 | 0x200 | RW |
| .rdata | 0xa000 | 0xdd0 | 0x8200 | 0xe00 | R |
| .pdata | 0xb000 | 0x600 | 0x9000 | 0x600 | R |
| .xdata | 0xc000 | 0x5d4 | 0x9600 | 0x600 | R |
| .bss | 0xd000 | 0x170 | 0x0 | 0x0 | RW |
| .edata | 0xe000 | 0x92f | 0x9c00 | 0xa00 | R |
| .idata | 0xf000 | 0x14c4 | 0xa600 | 0x1600 | R |
| .tls | 0x11000 | 0x10 | 0xbc00 | 0x200 | RW |
| .reloc | 0x12000 | 0x60 | 0xbe00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 15 | no |
| msvcrt.dll | 21 | no |
| libcrypto-3-x64.dll | 40 | no |
| libssl-3-x64.dll | 8 | no |
| libngtcp2-16.dll | 32 | no |

## Exports

- ngtcp2_crypto_aead_ctx_decrypt_init @1 rva 0x2370
- ngtcp2_crypto_aead_ctx_encrypt_init @2 rva 0x2150
- ngtcp2_crypto_aead_ctx_free @3 rva 0x2590
- ngtcp2_crypto_aead_keylen @4 rva 0x2110
- ngtcp2_crypto_aead_noncelen @5 rva 0x2130
- ngtcp2_crypto_client_initial_cb @6 rva 0x7090
- ngtcp2_crypto_ctx_tls @7 rva 0x1c30
- ngtcp2_crypto_ctx_tls_early @8 rva 0x1e90
- ngtcp2_crypto_decrypt @9 rva 0x2e00
- ngtcp2_crypto_decrypt_cb @10 rva 0x5e60
- ngtcp2_crypto_delete_crypto_aead_ctx_cb @11 rva 0x7430
- ngtcp2_crypto_delete_crypto_cipher_ctx_cb @12 rva 0x7440
- ngtcp2_crypto_derive_and_install_rx_key @13 rva 0x49a0
- ngtcp2_crypto_derive_and_install_tx_key @14 rva 0x4dc0
- ngtcp2_crypto_encrypt @15 rva 0x2c50
- ngtcp2_crypto_encrypt_cb @16 rva 0x34a0
- ngtcp2_crypto_generate_regular_token @17 rva 0x6c20
- ngtcp2_crypto_generate_regular_token2 @18 rva 0x6cd0
- ngtcp2_crypto_generate_retry_token @19 rva 0x6030
- ngtcp2_crypto_generate_retry_token2 @20 rva 0x65f0
- ngtcp2_crypto_generate_stateless_reset_token @21 rva 0x5f90
- ngtcp2_crypto_get_path_challenge_data2_cb @22 rva 0x3410
- ngtcp2_crypto_get_path_challenge_data_cb @23 rva 0x33e0
- ngtcp2_crypto_hkdf @24 rva 0x2a40
- ngtcp2_crypto_hkdf_expand @25 rva 0x2840
- ngtcp2_crypto_hkdf_extract @26 rva 0x2630
- ngtcp2_crypto_hp_mask @27 rva 0x3020
- ngtcp2_crypto_hp_mask_cb @28 rva 0x3500
- ngtcp2_crypto_md_hashlen @29 rva 0x20f0
- ngtcp2_crypto_md_init @30 rva 0x3e30
- ngtcp2_crypto_ossl_configure_client_session @31 rva 0x3480
- ngtcp2_crypto_ossl_configure_server_session @32 rva 0x3460
- ngtcp2_crypto_ossl_ctx_del @33 rva 0x1bb0
- ngtcp2_crypto_ossl_ctx_get_ssl @34 rva 0x1c20
- ngtcp2_crypto_ossl_ctx_new @35 rva 0x1b50
- ngtcp2_crypto_ossl_ctx_set_ssl @36 rva 0x1c10
- ngtcp2_crypto_ossl_free @37 rva 0x1820
- ngtcp2_crypto_ossl_from_ngtcp2_encryption_level @38 rva 0x33a0
- ngtcp2_crypto_ossl_from_ossl_encryption_level @39 rva 0x3380
- ngtcp2_crypto_ossl_init @40 rva 0x1720
- ngtcp2_crypto_packet_protection_ivlen @41 rva 0x4100
- ngtcp2_crypto_read_write_crypto_data @42 rva 0x3120
- ngtcp2_crypto_recv_client_initial_cb @43 rva 0x7190
- ngtcp2_crypto_recv_crypto_data_cb @44 rva 0x7450
- ngtcp2_crypto_recv_retry_cb @45 rva 0x7160
- ngtcp2_crypto_update_key @46 rva 0x59a0
- ngtcp2_crypto_update_key_cb @47 rva 0x5ec0
- ngtcp2_crypto_verify_regular_token @48 rva 0x6c50
- ngtcp2_crypto_verify_regular_token2 @49 rva 0x6d00
- ngtcp2_crypto_verify_retry_token @50 rva 0x6300
- ngtcp2_crypto_verify_retry_token2 @51 rva 0x68c0
- ngtcp2_crypto_version_negotiation_cb @52 rva 0x71c0
- ngtcp2_crypto_write_connection_close @53 rva 0x6d20
- ngtcp2_crypto_write_retry @54 rva 0x6f60

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
