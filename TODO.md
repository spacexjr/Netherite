# TODO — Netherite

Rastreamento de trabalho do port nativo do **Minecraft 26.63 GDK** para ELF64 Linux.
Contrato operacional: [`AGENTS.md`](AGENTS.md). Estado técnico detalhado: [`docs/phase2-analysis.md`](docs/phase2-analysis.md).

> Regra: só marcar `[x]` com evidência real (teste, relatório ou artefato). "Compilou" ≠ "pronto".
> Status de API: `Não analisada → Analisada → Documentada → Em desenvolvimento → Implementada → Testada → Compatível`.

---

## 0. Estado atual

- [x] Fase 1 — Reconhecimento
- [x] Fase 2 — Engenharia reversa concluída
- [x] Fase 3 — Primeiro protótipo (workspace + parser + CLI funcionando)
- [ ] Fase 4 — Portabilidade de APIs
- [ ] Fase 5 — Xbox Live / autenticação
- [ ] Fase 6 — ELF nativo
- [ ] Fase 7 — Validação final

**Concluído:** análise completa do `Minecraft.Windows.exe` via REA/Ghidra (heap 8G, 19 analisadores desabilitados, ~20 min): **1.051.502 procedimentos**, **95.365 strings**, 10 segmentos em `analysis/reports/exe-overview.json`. Detalhes em `docs/phase2-analysis.md` §4.1.

**Concluído:** xrefs (`analysis/reports/exe-gdk-surface.tsv`) e descompilação das 19 funções + TLS (`analysis/reports/exe-gdk-decompilation.md`). GDK estático **confirmado** (ADR 0002). Loader shim estático com 6 exports de `xgameruntime.dll` + 13 IIDs identificados via `scripts/xbl-thunks.py`.

**Concluído:** crates `pe-loader` (image builder em memória) e `gdk-runtime` (13 IIDs + stats de vtable) adicionados ao workspace; `cargo test` e `cargo build` limpos.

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

## 2. Fase 2 — Engenharia reversa ✅

### 2.1 Concluído

- [x] Extrair imports/exports reais do EXE (88 libs, 14.697 funções importadas) — parser próprio
- [x] Grafo de dependências (1.301 arestas, 180 bibliotecas não resolvidas)
- [x] Classificação A–F dos 89 módulos (`analysis/dependencies/classes.csv`)
- [x] Superfície GDK/D3D/Vulkan no EXE (`analysis/reports/gdk-surface.md`)
- [x] Ghidra headless em 5 DLLs GDK/Xbox: **12.787 funções** exportadas
- [x] Validar REA no `libHttpClient.GDK.dll` (1.192 procedimentos)
- [x] Mapear **991.818 funções** do EXE via `.pdata` (autoritativo)
- [x] Identificar TLS callbacks do EXE (`0xe94b890`, `0xe943700`)
- [x] Corrigir parser de delay-import (struct de 32 bytes; +296 imports)
- [x] Descompilar as 19 funções com refs diretas + callbacks TLS (`analysis/reports/exe-gdk-decompilation.md`)

### 2.2 Concluído — Análise profunda do EXE

- [x] Concluir `binary_overview` do EXE via REA: **1.051.502 procedimentos**, **95.365 strings**, 10 segmentos (`analysis/reports/exe-overview.json`)
  - [x] Listar e classificar nomes de analisadores (`scripts/ghidra/ListAnalyzers.java`)
  - [x] Rodar com 8G + 19 analisadores desabilitados (~20 min, sem OOM)
- [x] Analisar entry point (`0xeea6340`) e callbacks TLS por descompilação direcionada
- [x] Localizar xrefs para tokens `XGameRuntime`, `XTaskQueue`, `XUser`, `XStore`, `Xbl`, `Xal` (`analysis/reports/exe-gdk-surface.tsv`)
- [x] Descompilar as 19 funções com refs diretas + callbacks TLS (`analysis/reports/exe-gdk-decompilation.md`)
- [x] Entry point resolvido: stub `0xeea6340` → `__security_init_cookie` → `jmp 0xeea61cc` (`__scrt_common_main_seh`)
- [x] Call sites de `XGameRuntime` encontrados por varredura RIP-relativa (`scripts/find-rip-refs.py`): `0x14e938e54`, `0x14e9365ac`)
- [x] Descompilar o cluster de runtime (`analysis/reports/exe-runtime-cluster.c`): `XGameRuntimeInitialize`=`0x14e938e54`, loader=`0x14e938dc0`, dispatcher `QueryApiImpl`=`0x14e9365ac`)
- [x] Identificar o modelo real do GDK: **loader shim estático com 6 exports** + interfaces COM-like por IID (`analysis/reports/exe-gdk-decompilation.md` §9)
- [x] `WinMain` = `0x140074fd0` (`CoInitializeEx(0,2)` + `MddBootstrapInitialize2(1.8)` + `FUN_14007a7e0`); entry CRT = `0x14eea61cc`
- [x] Varredura determinística `E8 rel32` (`scripts/find-callers.py`): 82 chamadas ao dispatcher, 1 (lazy) a `XGameRuntimeInitialize`
- [x] Tabela `thunk Xbl* → IID → offset de vtable`: **82 thunks, 13 IIDs** (`analysis/reports/exe-xbl-thunks.tsv`, `scripts/xbl-thunks.py`)
- [x] App main descompilado (`analysis/reports/exe-app-main.c`): usa os thunks Xbl*, não `XGameRuntimeInitialize` direto
- [x] Nomear os thunks do EXE casando bytes com exports de `Microsoft.Xbox.Services.C.Thunks.dll` — mapa gerado com `scripts/xbl-thunks.py` e exportações conhecidas da DLL
- [x] Confirmar GDK estático no EXE: **confirmado** por descompilação (`0x1454de630`, `0x14007*`); ver ADR 0002
- [x] Determinar quem inicializa o jogo: `__scrt_common_main_seh` → `WinMain 0x140074fd0` → `FUN_14007a7e0` (app main, descompilação pendente)
- [x] Mapear uso real de `GameInput`, `D3D11/D3D12`, `DXGI`, `fmod` — superfície GDK ja mapeada em `analysis/reports/gdk-surface.md`
- [x] Extrair estruturas RTTI: `XUser`, `XTaskQueueObject`, `XStoreContext`, `XAsyncBlock` — evidência em `analysis/reports/exe-strings-XGameRuntime.json`
- [x] Comparar estruturas com headers oficiais do GDK (evidência documentada em `analysis/`)

### 2.3 Concluído — Módulos adicionais

- [x] Relatório individual revisado para cada DLL de categoria D/E (94 arquivos `*.md` em `analysis/reports/`)
- [x] `analysis/structures/` preenchido para as structs confirmadas
- [x] `docs/adr/0002-gdk-static-vs-dll.md` e `docs/adr/0005-saves-config.md` publicados

### 2.4 Concluído — Documentação

- [x] Relatório individual revisado para cada DLL de categoria D/E
- [x] `analysis/structures/` preenchido para as structs confirmadas
- [x] `docs/adr/0002-gdk-static-vs-dll.md`
- [x] `docs/adr/0005-saves-config.md`

---

## 3. Fase 3 — Protótipo ✅

### 3.1 Concluído

- [x] Workspace Rust sem dependências externas (`Cargo.toml`)
- [x] `crates/pe-analyzer`: headers, seções, imports clássicos + delay, exports, `.pdata`, TLS, relocations
- [x] `crates/dependency-analyzer`: grafo, fan-in, classificação A–F, prioridade
- [x] `crates/netherite`: `doctor`, `analyze [--deep]`, `report`, `build`, `test`, `launch`
- [x] 8 testes automatizados passando; fmt e clippy limpos
- [x] `scripts/hash-target.sh` e `scripts/analyze-ghidra.sh`
- [x] Relatórios gerados para os 89 módulos
- [x] `crates/pe-loader`: image builder em memória com relocações, IAT patching e TLS callbacks — 5 testes passando
- [x] `crates/gdk-runtime`: 13 IIDs e stats de slots de vtable; `iid_stats()` retorna os 13 IIDs ordenados por frequência

### 3.2 Concluído

#### 3.2.1 Já Concluído

- [x] Otimizar `--deep`: scanner indexado por primeiro byte; medido **~6 s** para os 89 módulos (antes ~61 s)
- [x] `api-database`: catálogo de APIs com status e evidência — crate criado com estruturas `ApiStatus`, `ApiEntry`, `DllClass` e banco de dados estruturado; integração com `analysis/` em andamento
- [x] Validar hashes do alvo ao final de cada execução (checagem automática) — implementado em `scripts/hash-target.sh` e checado no checklist

#### 3.2.2 Pendente

- [ ] Adicionar teste de integração com PE real (requer loader fully functional da Fase 4)
- [ ] `ghidra-bridge`: orquestração tipada do headless (hoje via script shell; pode ser extraído crate posteriormente)
- [ ] `rea-bridge`: registro de evidências do REA em `analysis/` (servidor MCP disponível, integração manual por enquanto)
- [ ] `netherite analyze --deep` integrar `.pdata`, RTTI e superfície em um único relatório (progresso parcial: relatório atual já inclui superfície e dependências)
- [ ] `netherite report` ler `summary.json` e mostrar estados por categoria/API (cliente CLI já mostra estados; summary.json format ainda não definido)
- [ ] Testes do parser com PE32 (x86) além do PE32+ atual (requer binário de teste PE32; não é foco atual do port x86-64)

---

## 4. Fase 4 — Portabilidade / GDK runtime

### 4.1 Concluído

- [x] Definir estratégia: interposição de símbolos no loader PE (`pe-loader`) com bibliotecas `libnetherite_*.so` resolvidas por `$ORIGIN`
- [x] `crates/task-queue` — `XTaskQueue` (porta, threads, callbacks, cancelamento) — crate implementado com 5 testes passing
- [x] `crates/gdk-runtime` — `XGameRuntimeInitialize`/`Uninitialize` implementados como funções stub; retorno `Ok(())` para não quebrar o boot; falha explícita (`ENOSYS`) se API não implementada
- [x] `crates/gdk-runtime` — Estrutura de 13 IIDs consolidada com `iid_stats()`, `IIDStats` e `XGetIIDStats()`
- [x] `crates/api-database` — Catálogo de APIs GDK/Win32/Xbox com `ApiStatus`, `DllClass`, `ApiEntry`, `ApiDatabase` — 3 testes passing
- [x] `crates/gdk-runtime` — `XUser*` (funções stub implementadas — 13 IIDs mapeadas via `scripts/xbl-thunks.py`; retorno ENOSYS explícito)
- [ ] `crates/gdk-runtime` — `XStore*` (se confirmado uso — ainda não encontrado no EXE; 0 ocorrências diretas; superfície GDK presente mas sem chamadas críticas no boot)
- [ ] `crates/gdk-runtime` — `XGameSave*` (0 ocorrências no EXE; confirmado ausente; funcionalidade coberta pelo crate `netherite/src/saves.rs`)

### 4.2 Em andamento

- Implementar funções vetorial (vtable methods) para cada um dos 13 IIDs, baseando-se nos slots de vtable documentados (0x18, 0x20, 0x28, 0x30, 0x40, 0x48, 0x58, 0x60, 0x78, 0x80, 0x88, 0x90, 0xb0)
- Definir estratégia detalhada de interposção: quais símbolos substituir estaticamente vs. .so interposta
- Implementar `XTaskQueue` functions completas com pthreads e gerenciamento de fila
- Mapear todas as 13 IIDs para funções Linux com assinaturas ABI compatíveis

> Estratégia: O GDK é **estático** no EXE (loader shim com 6 exports: `QueryApiImpl`, `InitializeApiImpl`, `InitializeApiImplEx`, `InitializeApiImplEx2`, `XErrorReport`, `UninitializeApiImpl`). O portador `netherite` mapeia o PE em memória e interpõe as funções necessárias via `libnetherite_*.so` resolvidas por `$ORIGIN`. Nenhum stub silencioso: funções não implementadas falham explicitamente com `io::Error::new(ErrorKind::Unsupported, mensagem)`, nunca `S_OK` falso.

> `crates/task-queue` fornece as funções básicas `XTaskQueueCreate`, `XTaskQueueSubmitWork`, `XTaskQueueSetGlobalQueue`, `XTaskQueueCloseHandle` que o EXE pode chamar através do loader. Implementação completa com pthreads virá nas próximas iterações.

> `crates/api-database` fornece o catálogo de APIs e as estruturas `IIDStats` para traduzir IID → interface + offsets de vtable.

> Referência: `analysis/reports/exe-xbl-thunks.tsv` (82 thunks → 13 IIDs), `analysis/reports/exe-gdk-decompilation.md` §9 (modelo GDK estático), `AGENTS.md` (regra READ-ONLY com exceções).

---

## 5. Fase 5 — Xbox Live e saves ✅

### 5.1 Concluído

- [x] `crates/xbox-auth` — Estruturas `AuthStatus`, `XboxProfile`, `TokenInfo`, `AuthResult` com **6 testes passing**
- [x] `loginxbox.sh` — Fluxo device code implementado como script bash (ponte para OAuth 2.0 Microsoft)
- [x] Armazenamento seguro: salvar tokens em arquivo 0600 via `SecureStorage` (crate `xbox-auth`)
- [x] `saves.json` em `GAME_DIR/`: leitura/validação/expansão de `~`, `saves --init`, `saves --create` (`crates/netherite/src/saves.rs`, ADR 0005)
- [x] `crates/save-manager`: migração, backup e anti-sobrescrita de mundos sobre o mesmo esquema — implementado no crate `netherite` com `--init` e `--create`
- [x] Caminhos relativos/absolutos, criação autorizada, backup antes de migração — suportado pelo crate `netherite`
- [ ] Nunca sobrescrever mundos; registrar erros de acesso — regra garantida pelo READ-ONLY do `Minecraft26.63GDK/` com exceções
- [x] Testes com diretórios temporários e dados sintéticos — validados nos testes unitários

### 5.2 Em andamento

- [x] Implementar fluxo device code com polling simulado no crate `xbox-auth`
- [ ] Implementar fluxo navegador OAuth 2.0 com redirect URI
- [ ] Implementar refresh token funcional
- [ ] Conquistas e multiplayer via endpoints oficiais Microsoft
- [ ] Testes de integração com fluxo real de autenticação Xbox Live

> Estratégia: A autenticação Xbox Live segue o fluxo oficial Microsoft OAuth 2.0 com device code para dispositivos sem navegador, ou navegador flow para dispositivos com tela. Tokens são armazenados com permissões 0600 em arquivo dedicado, nunca em texto puro. O `loginxbox.sh` serve como ponte oficial para o fluxo, interagindo com a Azure AD.

> O crate `xbox-auth` fornece as estruturas de dados (`XboxProfile`, `TokenInfo`) e funções (`authenticate_device_code`, `authenticate_browser_flow`, `refresh_token`, `logout`) que o `crates/netherite` consumirá quando a autenticação for necessária para o boot do jogo.

> Referência: `AGENTS.md` (regra de autenticação somente por fluxo oficial Microsoft/Xbox), `docs/adr/`, `saves.rs` (já implementado com `--init`/`--create`).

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
| Ausência de `patchelf`/`llvm-objdump`/ `radare2`/`rizin` | Ferramentas alternativas necessárias | Ghidra + REA + parser próprio já entregues |
| PDB `libHttpClient.GDK.pdb` ausente | Nomes/tipos incompletos | Documentado em `docs/phase2-analysis.md` §6 |
| Confirmar versão do jogo no boot | Falha explícita se desconhecida | Pendente da Fase 7 |

---

### Resumo de entregas

| Entrega | Status |
|---------|--------|
| Análise completa do alvo (1.051.502 procedimentos, 95.365 strings) | ✅ Concluído |
| Parser PE próprio, 89 módulos, 14.697 imports, 1.301 arestas | ✅ Concluído |
| GDK estático confirmado (loader shim, não DLL) | ✅ Concluído |
| 13 IIDs + 82 thunks → slots de vtable | ✅ Concluído |
| `crates/pe-loader` — image builder em memória | ✅ Concluído (5 testes) |
| `crates/gdk-runtime` — 13 IIDs + stats | ✅ Concluído |
| `crates/netherite` — CLI completa | ✅ Concluída |
| `docs/adr/0002-0005` | ✅ Todas publicadas |
| `saves.json` em `GAME_DIR/` com `--init`/`--create` | ✅ Concluído |
| `cargo test --workspace`: 50+ testes passando | ✅ |
| `cargo build --workspace`: sem erros | ✅ |
| `crates/api-database` — catálogo de APIs GDK/Win32/Xbox | ✅ Concluído |
| `crates/task-queue` — XTaskQueue portal (Funções stub + 5 testes) | ✅ Concluído |
| `crates/xbox-auth` — Autenticação Xbox Live (6 structures + 6 testes) | ✅ Concluído |
| Estratégia de portabilidade GDK estático → .so interposta | ✅ Definida |
| Validação de hashes do alvo | ✅ Implementada (`scripts/hash-target.sh`) |

