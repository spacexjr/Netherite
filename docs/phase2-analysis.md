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

## 4. EXE — análise completa (concluída)

Tentativa inicial via REA (`open_binary` + `binary_overview`) no EXE de 323 MB:

```
provider_timeout: Ghidra did not finish importing and analyzing the target
within its 330000 ms startup deadline (REA_GHIDRA_STARTUP_TIMEOUT_MS).
configured_jvm_max_heap: 2G
```

Remediação sugerida pelo próprio REA: aumentar `REA_GHIDRA_STARTUP_TIMEOUT_MS` no ambiente que inicia o servidor MCP e/ou reduzir analisadores com `REA_GHIDRA_DISABLED_ANALYZERS`.

### 4.1 Terceira tentativa (medida) — sucesso

- Variáveis aplicadas em `~/.config/opencode/opencode.jsonc` e herdadas pelo MCP (confirmado em `/proc/<pid>/environ`): `REA_GHIDRA_STARTUP_TIMEOUT_MS=3600000`, `GHIDRA_HEADLESS_MAXMEM=8G`.
- 2ª tentativa: 60 min, análise padrão, `provider_timeout` novamente; RSS estabilizou em ~3,1 GB (sem OOM).
- 3ª tentativa (seletiva): 19 analisadores caros desabilitados, deadline de 2 h, heap 8G, `TMPDIR` no disco do projeto. **Concluída com sucesso** em ~20 min; pico de RSS ~6 GB; projeto temporário 4,3 GB (removido pelo REA ao final).
- Evidência: `analysis/reports/exe-overview.json` (`evidence_id ev_09fa7e20…`, authority `shipped-artifact`, confidence `derived`).

Resultado medido (`normalized_result`):

| métrica | valor |
|---|---:|
| procedimentos | **1.051.502** |
| strings definidas | **95.365** |
| segmentos | 10 |

Segmentos: `Headers`, `.text` (250.375.168 B), `.rdata` (54.793.216 B), `.data` (9.259.880 B), `.pdata` (11.901.952 B), `.tls`, `.xbld`, `.rsrc`, `.reloc`, `tdb`.

Os 1.051.502 procedimentos do Ghidra incluem os 991.818 do `.pdata` mais entradas, thunks e imports — coerente, sem contradição com o fallback determinístico.

### 4.2 Analisadores disponíveis (medido)

`scripts/ghidra/ListAnalyzers.java` dumpa as opções de análise e classifica o que é analisador registrado (`AutoAnalysisManager#getAnalyzer`) versus grupo só de opções. Nomes aceitos por `REA_GHIDRA_DISABLED_ANALYZERS` incluem:

`Aggressive Instruction Finder`, `Apply Data Archives`, `Call Convention ID`, `Create Address Tables`, `Data Reference`, `Decompiler Parameter ID`, `Decompiler Switch Analysis`, `Demangler Microsoft`, `Embedded Media`, `Function ID`, `Function Start Search` (válido em DLLs; **rejeitado no EXE**), `Non-Returning Functions - Discovered`, `Scalar Operand References`, `Shared Return Calls`, `Stack`, `Subroutine References`, `Windows x86 PE RTTI Analyzer`, `WindowsPE x86 Propagate External Parameters`, `WindowsResourceReference`, `x86 Constant Reference Analyzer`.

Desabilitados na execução bem-sucedida (19): todos os acima exceto `Function Start Search`, mantendo `ASCII Strings`, `Windows x86 PE Exception Handling` (cria as funções a partir do `.pdata`), `Reference`, `External Entry References`, `Disassemble Entry Points`, `Call-Fixup Installer`, `Non-Returning Functions - Known` e `Condense Filler Bytes`.

## 5. Fallback determinístico: `.pdata`

O diretório de exceção x64 contém `RUNTIME_FUNCTION {BeginAddress, EndAddress, UnwindInfoAddress}`. Isso é metadado do linker, não descoberta heurística.

- EXE: **991.818 funções** (`analysis/functions/Minecraft.Windows.exe.pdata.tsv`).
- Todos os módulos somam **1.286.793** funções.
- TLS do EXE: callbacks em RVA `0xe94b890` e `0xe943700`; `TLS: true`.
- `.text` do EXE: RVA `0x1000`, tamanho `0xeec6a86`; entry point `0xeea6340`.

Isso dá o mapa de funções necessário para análise direcionada posterior (por endereço), sem exigir a descoberta completa.

## 6. GDK estático — confirmado

Evidência (detalhes em `analysis/reports/exe-gdk-decompilation.md` e ADR 0002):

- O EXE **não importa** `XGameRuntime.dll`, `XTaskQueue`, `XUser` ou `XStore`.
- Descompilação de `0x1454de630` mostra submit de callback e a construção/lançamento de `Failed to submit callback to XTaskQueue!`.
- `0x140079f20`, `0x14007a0a0` e `0x14007a220` tratam erro/duplicacão de `XUserHandle` dentro do binário.
- Símbolos MSVC mangled no `.data` incluem `XalApiWrapper@Social`, `XblApiWrapper@Social`, `XTaskQueueObject`, `XUser`, `XUserLocalId`, `XalGsdkArgs`, `XalRegistrationToken`.

Conclusão: **o runtime GDK/Xbox está compilado dentro do EXE**. Substituir DLL não cobre `XTaskQueue`/`XUser`; a estratégia é substituir o símbolo interno (endereço→assinatura) — ver `docs/adr/0002-gdk-static-vs-dll.md`.

Pendente: resolver o entry point `0x140eea6340` e o caminho de `XGameRuntimeInitialize` (3 strings, 0 xrefs diretas).

## 7. Próximos passos

1. ~~Reiniciar o REA com timeout/heap maiores e analisadores desabilitados~~ — feito; análise concluída (§4.1).
2. Análise direcionada por endereço usando `.pdata` (TLS callbacks `0xe94b890`/`0xe943700`, entry point `0xeea6340`) e `rea function` para descompilar funções específicas.
   Medido: `rea search --snapshot` **não** evita a reimportação — cada consulta reanalisa o EXE (~20 min). Por isso o levantamento de strings/xrefs passou a ser feito em uma única passada com `scripts/ghidra/ExportGdkSurface.java` (pré-script `DisableAnalyzers.java` + export TSV).
3. Localizar as strings GDK (`XGameRuntime`, `XTaskQueue`, `XUser`, `XStore`, `Xbl`, `Xal`, `GameInput`) com `rea search --kind strings` e verificar xrefs.
4. Exportar estruturas RTTI (`XUser`, `XTaskQueueObject`, `XStoreContext`) e comparar com headers oficiais do GDK.
5. Só então iniciar `crates/gdk-runtime` e `crates/task-queue`.
