# XStore slot ABIs — análise Ghidra + IDL (completa)

## Alvo

- Interface: XStore (API-set IID `0DD112AC-7C24-448C-B92B-3960FB5BD30C`, seletor `B09D803C-…`).
- Total de thunks para esta interface: **28** (ver `analysis/reports/exe-xbl-thunks.tsv`).
- **28/28 thunks descompilados** via Ghidra (2026-12-23/24); ABIs confirmadas.
- **IDL oficial** disponível em `analysis/xgameruntime/xstore.idl` — mapeamento slot→método confirmado.

## Padrão observado

Cada thunk é um **dispatch shim** do GDK estático:

1. `QueryApiImpl(iid, iid, &iface)` (call a `0x14e9365ac`) para obter a interface.
2. Chamada ao slot correspondente da vtable retornada (`mov rax,[rcx]; call [rax+slot]`).
3. Tratamento de HRESULT (js se negativo).
4. Release (slot 0x10).

## Slot → método (IDL `IXStoreImpl`)

| Slot | Método (IDL) | Thunk RVA | Args | Retorno |
|---|---|---|---|---|
| 0x18 | XStoreCreateContext | 0x14e937c40 | 3 | HRESULT |
| 0x20 | XStoreCloseContextHandle | 0x14e937cc4 | 2 | void |
| 0x28 | XStoreQueryAssociatedProductsAsync | 0x14e937d24 | 5 | HRESULT |
| 0x30 | XStoreQueryAssociatedProductsResult | 0x14e937dc4 | 3 | HRESULT |
| 0x38 | XStoreQueryProductsAsync | (não thunkado) | — | — |
| 0x40 | XStoreQueryProductsResult | 0x14e937e40 | 3 | HRESULT |
| 0x48 | XStoreQueryEntitledProductsAsync | 0x14e937ebc | 5 | HRESULT |
| 0x50 | XStoreQueryEntitledProductsResult | (não thunkado) | — | — |
| 0x78 | XStoreEnumerateProductsQuery | 0x14e937f5c | 4 | HRESULT |
| 0x80 | XStoreProductsQueryHasMorePages | 0x14e937fe8 | 2 | bool |
| 0x88 | XStoreProductsQueryNextPageAsync | 0x14e938058 | 3 | HRESULT |
| 0x90 | XStoreProductsQueryNextPageResult | 0x14e9380d8 | 3 | HRESULT |
| 0x98 | XStoreCloseProductsQueryHandle | 0x14e938158 | 2 | void |
| 0xe0 | XStoreQueryGameLicenseAsync | 0x14e9381bc | 3 | HRESULT |
| 0xe8 | XStoreQueryGameLicenseResult | 0x14e93823c | 3 | HRESULT |
| 0x128 | XStoreGetUserCollectionsIdAsync | 0x14e9382bc | 5 | HRESULT |
| 0x130 | XStoreGetUserCollectionsIdResultSize | 0x14e938360 | 3 | HRESULT |
| 0x138 | XStoreGetUserCollectionsIdResult | 0x14e9383e0 | 4 | HRESULT |
| 0x140 | XStoreGetUserPurchaseIdAsync | 0x14e938470 | 5 | HRESULT |
| 0x148 | XStoreGetUserPurchaseIdResultSize | 0x14e938514 | 3 | HRESULT |
| 0x150 | XStoreGetUserPurchaseIdResult | 0x14e938594 | 4 | HRESULT |
| 0x158 | XStoreQueryLicenseTokenAsync | 0x14e938624 | 6 | HRESULT |
| 0x160 | XStoreQueryLicenseTokenResultSize | 0x14e9386d4 | 3 | HRESULT |
| 0x168 | XStoreQueryLicenseTokenResult | 0x14e938754 | 4 | HRESULT |
| 0x188 | XStoreShowPurchaseUIAsync | 0x14e9387e4 | 6 | HRESULT |
| 0x190 | XStoreShowPurchaseUIResult | 0x14e938894 | 2 | HRESULT |
| 0x198 | XStoreShowRateAndReviewUIAsync | 0x14e938904 | 3 | HRESULT |
| 0x1a0 | XStoreShowRateAndReviewUIResult | 0x14e938984 | 3 | HRESULT |
| 0x210 | XStoreRegisterGameLicenseChanged | 0x14e938a04 | 6 | HRESULT |
| 0x218 | XStoreUnregisterGameLicenseChanged | 0x14e938ab4 | 4 | bool |

## Estado no Netherite

Todos os 28 slots implementavam a ABI correta em `gdkruntime.rs` antes desta rodada. A descompilação + IDL confirmaram que as assinaturas estão corretas. Nenhuma mudança de código foi necessária para os ABIs.

Os slots continuam retornando `E_NOTIMPL` (honesto) ou S_OK stub para os que têm implementação parcial. Para implementar semântica real, é necessário:
- Integração com Xbox Live / Microsoft Store (rede).
- AsyncBlock callback handling (já parcialmente implementado em `store_slot_async`).
- Product/license/entitlements management.

## Bloqueio para semântica real

- Rede Xbox Live (XSTS tokens, service endpoints) — pendente.
- Headers oficiais do GDK — agora disponíveis em `analysis/xgameruntime/` (IDL).
- AsyncBlock handling — parcialmente implementado (callback dispatch via task-queue).

## Próximo passo

- Implementar XStoreCreateContext (slot 0x18) com handle real (já parcial).
- Implementar XStoreQueryGameLicenseAsync/Result (slots 0xe0/0xe8) com licença real (requer rede).
- Implementar XStoreQueryEntitledProductsAsync (slot 0x48) com entitlements (requer rede + auth).
