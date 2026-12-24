# XStore slot ABIs — análise Ghidra (completa)

## Alvo

- Interface: XStore (API-set IID `0DD112AC-7C24-448C-B92B-3960FB5BD30C`, seletor `B09D803C-…`).
- Total de thunks para esta interface: **28** (ver `analysis/reports/exe-xbl-thunks.tsv`).
- **28/28 thunks descompilados** via Ghidra (2026-12-23/24); ABIs confirmadas abaixo.

## Padrão observado

Cada thunk é um **dispatch shim** do GDK estático:

1. `QueryApiImpl(iid, iid, &iface)` (call a `0x14e9365ac`) para obter a interface.
2. Chamada ao slot correspondente da vtable retornada (`mov rax,[rcx]; call [rax+slot]`).
3. Tratamento de HRESULT (js se negativo).
4. Release (slot 0x10).

O slot real executado é o que o Netherite implementa em `gdkruntime.rs`.

## ABIs recuperadas (Ghidra, 2026-12-23/24) — 28/28

| Thunk RVA | Slot | Assinatura recuperada | Retorno | Args (incl. this) |
|---|---|---|---|---|
| 0x14e937c40 | 0x18 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e937cc4 | 0x20 | `void(this, a)` | void | 2 |
| 0x14e937d24 | 0x28 | `HRESULT(this, a, b:u32, c:u32, d)` | int (HRESULT) | 5 |
| 0x14e937dc4 | 0x30 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e937e40 | 0x40 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e937ebc | 0x48 | `HRESULT(this, a, b:u32, c:u32, d)` | int (HRESULT) | 5 |
| 0x14e937f5c | 0x78 | `HRESULT(this, a, b, c)` | int (HRESULT) | 4 |
| 0x14e937fe8 | 0x80 | `bool(this, a)` | bool (u8) | 2 |
| 0x14e938058 | 0x88 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e9380d8 | 0x90 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e938158 | 0x98 | `void(this, a)` | void | 2 |
| 0x14e9381bc | 0xe0 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e93823c | 0xe8 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e9382bc | 0x128 | `HRESULT(this, a, b, c, d)` | int (HRESULT) | 5 |
| 0x14e938360 | 0x130 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e9383e0 | 0x138 | `HRESULT(this, a, b, c)` | int (HRESULT) | 4 |
| 0x14e938470 | 0x140 | `HRESULT(this, a, b, c, d)` | int (HRESULT) | 5 |
| 0x14e938514 | 0x148 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e938594 | 0x150 | `HRESULT(this, a, b, c)` | int (HRESULT) | 4 |
| 0x14e938624 | 0x158 | `HRESULT(this, a, b, c, d, e)` | int (HRESULT) | 6 |
| 0x14e9386d4 | 0x160 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e938754 | 0x168 | `HRESULT(this, a, b, c)` | int (HRESULT) | 4 |
| 0x14e9387e4 | 0x188 | `HRESULT(this, a, b, c, d, e)` | int (HRESULT) | 6 |
| 0x14e938894 | 0x190 | `HRESULT(this, a)` | int (HRESULT) | 2 |
| 0x14e938904 | 0x198 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e938984 | 0x1a0 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e938a04 | 0x210 | `HRESULT(this, a, b, c, d, e)` | int (HRESULT) | 6 |
| 0x14e938ab4 | 0x218 | `bool(this, a, b, c)` | bool (u8) | 4 |

Todas as 28 ABIs recuperadas batem com as implementações existentes em `gdkruntime.rs`.

## Estado no Netherite

Todos os 28 slots já implementavam a ABI correta em `gdkruntime.rs` antes desta rodada. A descompilação confirmou que as assinaturas estão corretas. Nenhuma mudança de código foi necessária para os ABIs — apenas documentação.

Os slots continuam retornando `E_NOTIMPL` (honesto) até que a semântica real seja implementada. Para implementar semântica real, é necessário:
- Encontrar os callers de cada thunk (xrefs) no EXE.
- Descompilar cada caller para recuperar tipos e comportamento.
- Cruzar com o header oficial do GDK.

## Semântica — bloqueio

Implementar semântica real exige:
1. Encontrar xrefs para cada um dos 28 thunks no EXE (E8 rel32 scan, ~323 MB).
2. Descompilar cada caller com Ghidra (~3 min/função; centenas de callers).
3. Cruzar com `Microsoft.Xbox.Services.C.Thunks.dll` (84 imports) e header oficial do GDK.
4. Implementar lógica real (rede, auth, store, entitlements) em Rust.

Este trabalho é extenso e depende de headers oficiais do GDK que não estão no repo. Sem eles, os tipos dos parâmetros (handles, structs, callbacks) são inferidos de Ghidra (`undefined8`), insuficiente para implementação correta.

## Próximo passo

- Buscar xrefs para os 28 thunks para listar callers.
- Descompilar callers dos slots mais usados (0x18, 0x28, 0x48) para recuperar semântica.
- Cruzar com header oficial do GDK quando disponível.

## Bloqueio

- Semântica real dos slots exige descompilação de callers (Ghidra, ~3 min/função).
- Header oficial do GDK não disponível no repo; tipos inferidos de Ghidra.
- XStore real requer rede (Xbox Live) + auth (MSAL) + entitlements, ainda pendentes.
