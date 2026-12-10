# TODO — Netherite

Rastreamento de trabalho do port nativo do **Minecraft 26.63 GDK** para ELF64 Linux.
Contrato operacional: [`AGENTS.md`](AGENTS.md). Estado técnico detalhado: [`docs/phase2-analysis.md`](docs/phase2-analysis.md).

> Regra: só marcar `[x]` com evidência real (teste, relatório ou artefato). "Compilou" ≠ "pronto".
> Status de API: `Não analisada → Analisada → Documentada → Em desenvolvimento → Implementada → Testada → Compatível`.

---

## 0. Estado atual

- [x] Fase 1 — Reconhecimento
- [~] Fase 2 — Engenharia reversa (DLLs pequenas concluídas; EXE em andamento)
- [~] Fase 3 — Primeiro protótipo (workspace + parser + CLI funcionando)
- [ ] Fase 4 — Portabilidade de APIs
- [ ] Fase 5 — Xbox Live / autenticação
- [ ] Fase 6 — ELF nativo
- [ ] Fase 7 — Validação final

**Concluído:** análise completa do `Minecraft.Windows.exe` via REA/Ghidra (heap 8G, 19 analisadores caros desabilitados, ~20 min): **1.051.502 procedimentos**, **95.365 strings**, 10 segmentos em `analysis/reports/exe-overview.json`. Detalhes em `docs/phase2-analysis.md` §4.1.

**Concluído:** xrefs (`analysis/reports/exe-gdk-surface.tsv`) e descompilação das 19 funções + TLS (`analysis/reports/exe-gdk-decompilation.md`). GDK estático **confirmado** (ADR 0002).

**Pausado:** análise de inicialização. Entry point decodificado à mão: `sub rsp,0x28; call 0xeea6354 (__security_init_cookie); add rsp,0x28; jmp 0xeea61cc (__scrt_common_main_seh)`. Passada pronta para retomar: `scripts/ghidra/DecompileTree.java` (árvore CRT→main, prof. 2, até 50 funções) + `ExportGdkSurface.java` v2 (tokens `xgameruntime.dll`/`gameruntime`, BFS prof. 3). Nada commitado dessa última parte ainda.

**Alvo intocado:** 12.952 arquivos, hash em `analysis/hashes/sha256-tree-20261209T150513Z.txt`.

---

## 1. Fase 1 — Reconhecimento

- [x] Confirmar `pwd` e caminhos reais (`/home/renatto/Documentos/Netherite`)
- [x] Inventariar alvo: 1 EXE + 88 DLLs, ~2,3 GB, 12.952 arquivos
- [x] Calcular SHA-256 da árvore (`scripts/hash-target.sh`)
- [x] Verificar toolchain (Rust, GCC, Clang, CMake, Java, Ghidra, REA)
- [x] Registrar ferramentas ausentes (r2, rizin, patchelf, llvm-objdump)
- [x] Confirmar que `Minecraft26.63GDK/` permanece read-only

---

## 2. Fase 2 — Engenharia reversa

### 2.1 Concluído

- [x] Extrair imports/exports reais do EXE (88 libs, 14.697 funções importadas) — parser próprio
- [x] Grafo de dependências (1.301 arestas, 180 bibliotecas não resolvidas)
- [x] Classificação A–F dos 89 módulos (`analysis/dependencies/classes.csv`)
- [x] Superfície GDK/D3D/Vulkan no EXE (`analysis/reports/gdk-surface.md`)
- [x] Ghidra headless em 5 DLLs GDK/Xbox: **12.787 funções** exportadas
- [x] Validar REA no `libHttpClient.GDK.dll` (1.192 procedimentos)
- [x] Mapear **991.818 funções** do EXE via `.pdata` (autoritativo)
- [x] Identificar TLS callbacks do EXE (`0xe94b890`, `0xe943700`)
- [x] Corrigir parser de delay-load (struct de 32 bytes; +296 imports)

### 2.2 Pendente — EXE

- [x] Concluir `binary_overview` do EXE via REA: **1.051.502 procedimentos**, **95.365 strings**, 10 segmentos (`analysis/reports/exe-overview.json`)
  - [x] Listar e classificar nomes de analisadores (`scripts/ghidra/ListAnalyzers.java`)
  - [x] Rodar com 8G + 19 analisadores desabilitados (~20 min, sem OOM)
- [ ] Analisar entry point (`0xeea6340`) e callbacks TLS por descompilação direcionada
- [x] Localizar xrefs para tokens `XGameRuntime`, `XTaskQueue`, `XUser`, `XStore`, `Xbl`, `Xal` (`analysis/reports/exe-gdk-surface.tsv`)
- [x] Descompilar as 19 funções com refs diretas + callbacks TLS (`analysis/reports/exe-gdk-decompilation.md`)
- [x] Entry point resolvido: stub `0xeea6340` → `__security_init_cookie` → `jmp 0xeea61cc` (`__scrt_common_main_seh`)
- [x] Call sites de `XGameRuntime` encontrados por varredura RIP-relativa (`scripts/find-rip-refs.py`): `0x14e938e54`, `0x14e9365ac`
- [x] Descompilar o cluster de runtime (`analysis/reports/exe-runtime-cluster.c`): `XGameRuntimeInitialize`=`0x14e938e54`, loader=`0x14e938dc0`, dispatcher `QueryApiImpl`=`0x14e9365ac`
- [x] Identificar o modelo real do GDK: **loader shim estático com 6 exports** + interfaces COM-like por IID (`analysis/reports/exe-gdk-decompilation.md` §9)
- [x] `WinMain` = `0x140074fd0` (`CoInitializeEx(0,2)` + `MddBootstrapInitialize2(1.8)` + `FUN_14007a7e0`); entry CRT = `0x14eea61cc`
- [x] Varredura determinística `E8 rel32` (`scripts/find-callers.py`): 82 chamadas ao dispatcher, 1 (lazy) a `XGameRuntimeInitialize`
- [x] Tabela `thunk Xbl* → IID → offset de vtable`: **82 thunks, 13 IIDs** (`analysis/reports/exe-xbl-thunks.tsv`, `scripts/xbl-thunks.py`)
- [x] App main descompilado (`analysis/reports/exe-app-main.c`): usa os thunks Xbl*, não `XGameRuntimeInitialize` direto
- [ ] Nomear os thunks do EXE casando bytes com exports de `Microsoft.Xbox.Services.C.Thunks.dll`
- [x] Confirmar GDK estático no EXE: **confirmado** por descompilação (`0x1454de630`, `0x14007*`); ver ADR 0002
- [x] Determinar quem inicializa o jogo: `__scrt_common_main_seh` → `WinMain 0x140074fd0` → `FUN_14007a7e0` (app main, descompilação pendente)
- [ ] Mapear uso real de `GameInput`, `D3D11/D3D12`, `DXGI`, `fmod`
- [ ] Extrair estruturas RTTI: `XUser`, `XTaskQueueObject`, `XStoreContext`, `XAsyncBlock`
- [ ] Comparar estruturas com headers oficiais do GDK (evidência documentada)

### 2.3 Pendente — módulos

- [ ] Descompilar `libHttpClient.GDK` (`HCInitialize`, `HCHttpCallPerformAsync`, `HCWebSocket*`)
- [ ] Descompilar `Microsoft.Xbox.Services.C.Thunks` (`XblInitialize`, `XblGetAsyncQueue`, `XblMultiplayer*`)
- [ ] Descompilar `PlayFabMultiplayerGDK` (lobbies/matchmaking)
- [ ] Descompilar `xcurl_real` / `XCurl` (shim de rede)
- [ ] Descompilar `fmod` (API de áudio realmente usada)
- [ ] Extrair PDB ausente? — documentar alternativa (já registrado em `docs/phase2-analysis.md`)

### 2.4 Documentação

- [ ] Relatório individual revisado para cada DLL de categoria D/E
- [ ] `analysis/structures/` preenchido para as structs confirmadas
- [x] `docs/adr/0002-gdk-static-vs-dll.md`

### 2.5 Layout de instalação (ADR 0004)

- [x] Descoberta da pasta do jogo a partir do próprio executável (`--game-dir` → `$NETHERITE_GAME_DIR` → dir do ELF → CWD → `./Minecraft26.63GDK`)
- [x] `doctor` mostra pasta resolvida, inventário e se `netherite` já está instalado
- [x] Artefato final renomeado para `dist/netherite`; `launch` prefere a pasta do jogo
- [x] Bibliotecas do port com prefixo `libnetherite_` ao lado do binário; `doctor` lista as encontradas
- [ ] `elf-builder`: linkar com `$ORIGIN` (sem rpath absoluto) e copiar `netherite` + `libnetherite_*.so` para a pasta do jogo sob instrução explícita
- [ ] Validar versão/hashes do jogo no boot e falhar explicitamente em versão desconhecida

---

## 3. Fase 3 — Protótipo

### 3.1 Concluído

- [x] Workspace Rust sem dependências externas (`Cargo.toml`)
- [x] `crates/pe-analyzer`: headers, seções, imports clássicos + delay, exports, `.pdata`, TLS, relocations
- [x] `crates/dependency-analyzer`: grafo, fan-in, classificação A–F, prioridade
- [x] `crates/netherite`: `doctor`, `analyze [--deep]`, `report`, `build`, `test`, `launch`
- [x] 8 testes automatizados passando; fmt e clippy limpos
- [x] `scripts/hash-target.sh` e `scripts/analyze-ghidra.sh`
- [x] Relatórios gerados para os 89 módulos

### 3.2 Pendente

- [x] Otimizar `--deep`: scanner indexado por primeiro byte; medido **~6 s** para os 89 módulos (antes ~61 s)
- [ ] Adicionar teste de integração com PE real (ignorado por padrão, roda sob demanda)
- [ ] `api-database`: catálogo de APIs com status e evidência (crate ainda não criado)
- [ ] `ghidra-bridge`: orquestração tipada do headless (hoje via script)
- [ ] `rea-bridge`: registro de evidências do REA em `analysis/`
- [ ] `netherite analyze --deep` integrar `.pdata`, RTTI e superfície em um único relatório
- [ ] `netherite report` ler `summary.json` e mostrar estados por categoria/API
- [ ] Testes do parser com PE32 (x86) além do PE32+ atual
- [ ] Validar hashes do alvo ao final de cada execução (checagem automática)

---

## 4. Fase 4 — Portabilidade / GDK runtime

> Bloqueada até a confirmação do item 2.2. Não implementar APIs sem evidência de uso.

- [ ] Definir estratégia: substituição de símbolo estático vs. `.so` interposta vs. patch de import
- [ ] `crates/task-queue` — `XTaskQueue` (porta, threads, callbacks, cancelamento)
- [ ] `crates/gdk-runtime` — `XGameRuntimeInitialize`/`Uninitialize` (somente após evidência)
- [ ] `crates/gdk-runtime` — `XUser*` (apenas funções realmente chamadas)
- [ ] `crates/gdk-runtime` — `XStore*` (se confirmado uso)
- [ ] `crates/gdk-runtime` — `XGameSave*` (0 ocorrências no EXE; só se aparecer em DLL)
- [ ] `crates/gdk-runtime` — `XNetworking*` (idem)
- [ ] Camada de memória/sincronização/erros comuns
- [ ] Testes ABI: tamanho/offset/alinhamento e calling convention
- [ ] `.so` em `runtime/lib/` com soname e `rpath`
- [ ] Documentar incompatibilidades em `docs/limitations.md`

---

## 5. Fase 5 — Xbox Live e saves

- [ ] `loginxbox.sh`: fluxo oficial Microsoft (device code / navegador)
- [ ] `crates/xbox-auth`: tokens, refresh, logout, XUID, gamertag, perfil
- [ ] Armazenamento seguro (arquivo 0600 ou keyring; nunca senha em texto puro)
- [ ] Conquistas e multiplayer (somente endpoints oficiais)
- [x] `saves.json` em `GAME_DIR/`: leitura/validação/expansão de `~`, `saves --init`, `saves --create` (`crates/netherite/src/saves.rs`, ADR 0005)
- [ ] `crates/save-manager`: migração, backup e anti-sobrescrita de mundos sobre o mesmo esquema
- [ ] Caminhos relativos/absolutos, criação autorizada, backup antes de migração
- [ ] Nunca sobrescrever mundos; registrar erros de acesso
- [ ] Testes com diretórios temporários e dados sintéticos

---

## 6. Fase 6 — ELF nativo

- [ ] `crates/graphics`: mapear D3D11/DXGI usados → Vulkan; shaders, buffers, texturas, sincronização
- [ ] `crates/audio`: FMOD → PipeWire (fallback PulseAudio/ALSA)
- [ ] `crates/input`: teclado, mouse, gamepad Xbox/genérico, hotplug, mapeamento
- [ ] `crates/elf-builder`: link final, `rpath`, versionamento de `.so`
- [ ] Integrar componentes portados e substituições
- [ ] `dist/netherite` ELF64 executável + `dist/libnetherite_*.so` (copiados para a pasta do jogo; ADR 0004)
- [ ] Confirmar ausência total de Wine/Proton

---

## 7. Fase 7 — Validação

- [ ] Boot até tela inicial
- [ ] Carregar/criar mundo preservando formato original
- [ ] Renderização (Vulkan) estável
- [ ] Áudio (PipeWire) funcional
- [ ] Teclado/mouse/gamepad
- [ ] Login Xbox e perfil
- [ ] Multiplayer (quando disponível oficialmente)
- [ ] Comparação de comportamento com o original
- [ ] Documentar incompatibilidades remanescentes

---

## 8. Bloqueios ativos

| Bloqueio | Impacto | Ação |
|---|---|---|
| Ghidra/REA no EXE de 323 MB | análise completa lenta | rodando com 8G/1h; fallback `.pdata` já pronto |
| PDB `libHttpClient.GDK.pdb` ausente | nomes/tipos incompletos | seguir com símbolos recuperados |
| GDK provavelmente estático | "substituir DLL" não basta | confirmar antes da Fase 4 |
| `patchelf` ausente | ajuste de ELF | usar flags de linker |
| `r2`/`rizin`/`llvm-*` ausentes | ferramentas alternativas | Ghidra + REA + parser próprio |

---

## 9. Guardrails (não fazer)

- Não escrever em `Minecraft26.63GDK/`.
- Não criar stubs silenciosos nem retornar sucesso falso.
- Não inventar APIs, assinaturas ou estruturas.
- Não contornar DRM/anticheat/licenciamento.
- Não depender de Wine/Proton na execução final.
- Não declarar compatível sem teste e evidência.

---

## 10. Próxima ação imediata

1. Receber o resultado de `analysis/reports/exe-overview.json`.
2. Se concluir: descompilar entry point + TLS callbacks e localizar xrefs GDK.
3. Se falhar: registrar o erro exato e seguir com análise direcionada por `.pdata` (Ghidra headless com analisadores restritos).
4. Atualizar este TODO e `docs/phase2-analysis.md` com o resultado.
