# Fase 2 — Análise por Ghidra/REA

Data: 2026-12-09
Alvo: `Minecraft26.63GDK` (hash do EXE `882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8`)

Este documento registra **resultados medidos**, não suposições. O diretório original não foi modificado.

## 1. Metodologia

1. Ghidra Headless (`/opt/ghidra/support/analyzeHeadless`, Ghidra 12.1.4) nos módulos pequenos/médios, com `scripts/ghidra/ExportFunctions.java` exportando o inventário de funções para `analysis/functions/*.functions.csv`.
2. REA (servidor MCP) validado no `libHttpClient.GDK.dll`, usando o provider Ghidra efêmero.
3. EXE: tentativa de análise completa via REA e fallback determinístico pelo diretório de exceção x64 (`.pdata`), que enumera limites reais de função sem heurística.

Reprodução: `scripts/analyze-ghidra.sh`.

## 2. Ghidra Headless — resultados

| módulo | funções exportadas | observações |
|---|---:|---|
| `libHttpClient.GDK.dll` | 1.048 | `HCInitialize`, `HCHttpCallPerformAsync`, `HCWebSocket*` |
| `Microsoft.Xbox.Services.C.Thunks.dll` | 4.162 | exports reais `XblInitialize`, `XblCleanupAsync`, `XblGetAsyncQueue`, `XblMultiplayer*`, `XblAchievements*` |
| `PlayFabMultiplayerGDK.dll` | 5.224 | `PFMultiplayer*Lobby*`, matchmaking, server backfill |
| `xcurl_real.dll` | 2.200 | `curl_easy_*`, `curl_global_cleanup` |
| `XCurl.dll` | 133 | shim de 2 imports |
| **total** | **12.787** | CSV em `analysis/functions/` |

Nenhuma análise do EXE foi concluída nesta fase (ver §4).

## 3. REA — validação

- `open_binary` no `libHttpClient.GDK.dll`: OK, PE x86-64, sha256 `28848900…c8dc`.
- `binary_overview`: **1.192 procedimentos**, 712 strings definidas, 7 segmentos mapeados.
- `analysis_profile`: provider `ghidra 12.1.4`, `compiler_spec clangwindows`, análise padrão completa.
- Limitação registrada pelo REA: PDB `libHttpClient.GDK.pdb` (GUID `30f15ff5-…`) não está disponível; nomes/tipos podem faltar. Não foi possível admitir PDB externo.

## 4. EXE — bloqueio medido

Tentativa via REA (`open_binary` + `binary_overview`) no EXE de 323 MB:

```
provider_timeout: Ghidra did not finish importing and analyzing the target
within its 330000 ms startup deadline (REA_GHIDRA_STARTUP_TIMEOUT_MS).
configured_jvm_max_heap: 2G
```

Remediação sugerida pelo próprio REA: aumentar `REA_GHIDRA_STARTUP_TIMEOUT_MS` no ambiente que inicia o servidor MCP e/ou reduzir analisadores com `REA_GHIDRA_DISABLED_ANALYZERS`. O servidor MCP já estava em execução; alterar essas variáveis exige reiniciá-lo (fora do escopo desta sessão).

Análise completa do EXE com Ghidra headless também não foi executada: com 2 GB de heap o provider já não conclui; o binário tem ~250 MB de `.text` e **991.818 funções** só na tabela de exceção, o que torna a análise completa cara em tempo/RAM (máquina com 14 GB, ~7 GB disponíveis). Não foi declarado sucesso onde não houve.

## 5. Fallback determinístico: `.pdata`

O diretório de exceção x64 contém `RUNTIME_FUNCTION {BeginAddress, EndAddress, UnwindInfoAddress}`. Isso é metadado do linker, não descoberta heurística.

- EXE: **991.818 funções** (`analysis/functions/Minecraft.Windows.exe.pdata.tsv`).
- Todos os módulos somam **1.286.793** funções.
- TLS do EXE: callbacks em RVA `0xe94b890` e `0xe943700`; `TLS: true`.
- `.text` do EXE: RVA `0x1000`, tamanho `0xeec6a86`; entry point `0xeea6340`.

Isso dá o mapa de funções necessário para análise direcionada posterior (por endereço), sem exigir a descoberta completa.

## 6. Confirmação sobre o GDK estático

Evidência atual (forte, ainda não definitiva):

- O EXE **não importa** `XGameRuntime.dll`, `XTaskQueue`, `XUser` ou `XStore`.
- Tokens GDK existem no EXE: `XGameRuntime` (3), `XTaskQueue` (5), `XUser` (42), `XStore` (9), `Xbl` (322), `Xal` (44), `GameInput` (10).
- Os exports GDK reais aparecem em `Microsoft.Xbox.Services.C.Thunks.dll` (`Xbl*`), não no EXE.
- Conclusão provisória: parte do runtime GDK/Xbox está **linkada estaticamente** no EXE ou atrás de thunks; a estratégia de "substituir DLL" não cobre tudo. Confirmar por descompilação direcionada antes de implementar `gdk-runtime`.

## 7. Próximos passos

1. Reiniciar o servidor REA com `REA_GHIDRA_STARTUP_TIMEOUT_MS` maior e/ou analisadores desabilitados e confirmar análise do EXE.
2. Análise direcionada por endereço usando `.pdata` (TLS callbacks, entry point, funções que referenciam os tokens GDK).
3. Exportar estruturas RTTI (`XUser`, `XTaskQueueObject`, `XStoreContext`) e comparar com headers oficiais do GDK.
4. Só então iniciar `crates/gdk-runtime` e `crates/task-queue`.
