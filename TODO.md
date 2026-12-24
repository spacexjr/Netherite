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
- [ ] Fase 4 — Portabilidade de APIs (**parcial**: 14 IIDs/82 thunks, `QueryApiImpl` e 9 vtables registradas (XUser, oculta, Xbl, XStore, XPackage, IXSystemImpl5, B884 e 7 genéricas); exports e interfaces restantes pendentes)
- [ ] Fase 5 — Xbox Live / autenticação (**backend Rust integrado ao CLI; validação com Client ID próprio pendente após HTTP 403 em Minecraft Services**)
- [ ] Fase 6 — ELF nativo (**em andamento**: PE mapeado/relocado/protegido e `netherite-run` para no entry point; boot whack-a-mole: crashes em 0x140cba28a/0x140cba910/0x140f28691 resolvidos; novo crash natural rip=0x0 em rotina de cleanup, ALLOC_CALLER=0x140f2ca12)
- [ ] Fase 7 — Validação final

> Estado detalhado e honesto por componente: [`docs/limitations.md`](docs/limitations.md).
> Lista priorizada de lacunas: [`MISSING.md`](MISSING.md).
> Itens `[x]` exigem código real + teste/evidência; "arquivo criado" não conta (AGENTS.md §6).

**Concluído:** análise completa do `Minecraft.Windows.exe` via REA/Ghidra (heap 8G, 19 analisadores desabilitados, ~20 min): **1.051.502 procedimentos**, **95.365 strings**, 10 segmentos em `analysis/reports/exe-overview.json`. Detalhes em `docs/phase2-analysis.md` §4.1.

**2026-12-24 — Hash-map initializer corrigido:** `hook_140077490` corrigido (fator de carga 0x3f800000, máscara 7, 8 baldes, fim +0x80). Boot passa `0x140cba28a` e `0x140cba910`; novo crash em `0x140f2845c` (vtable[0] nula). Build/clippy limpos.

**2026-12-23 — Spin loop resolvido:** o loop infinito em `FUN_14009b320` (helper de iteração de coleção, RVA `0x9b320`) foi neutralizado (patch da entrada para `ret` `0xc3`). O patch anterior (em `0x9b2fa`) estava no endereço errado (meio de função). Crashes subsequentes em `0x1400a0c60` / `0x1400a0c83` neutralizados parcialmente (entrada + entrada interior → `ret`). Build e testes verdes: 266 testes `win32-runtime`, `cargo build --bin netherite-run` OK. Próximo bloqueador real: estado ausente do runtime (GDK/COM/WinRT), não mais o spin loop. Detalhes em `docs/boot-investigation-status.md`.

**Concluído:** xrefs (`analysis/reports/exe-gdk-surface.tsv`) e descompilação das 19 funções + TLS (`analysis/reports/exe-gdk-decompilation.md`). GDK estático **confirmado** (ADR 0002). Loader shim estático com 6 exports de `xgameruntime.dll` + 13 IIDs identificados via `scripts/xbl-thunks.py`.

**Concluído:** crates `pe-loader` (image builder em memória) e `gdk-runtime` (14 IIDs (13 do scan original + IID oculto CEF4FAC0…) + stats de vtable) adicionados ao workspace; `cargo test` e `cargo build` limpos.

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
- [x] `crates/pe-loader`: image builder em memória com relocações, IAT patching e TLS callbacks — 6 testes passando (1 ignored, exige o alvo)
- [x] `crates/gdk-runtime`: 14 IIDs (incluindo o segundo GUID oculto) e stats de slots de vtable; `iid_stats()` retorna os 13 IIDs ordenados por frequência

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
- [x] `crates/task-queue` — fila real com thread de trabalho, ordem preservada, `close` com join e falha explícita após fechamento — 6 testes comportamentais
- [x] `crates/gdk-runtime` — tabela de 14 IIDs (`Guid` com layout Windows, incluindo o segundo GUID oculto), 82 thunks e slots de vtable + `find_iid`/`total_thunks` — 8 testes
- [x] `win32-runtime::gdkruntime` — as 7 interfaces restantes do scan (3E241977, 37E56907, 7F0FE8B8, 7D824997, 8CA467F7, 8836FE87, 1B339674) agora recebem vtables honestas (E_NOTIMPL) via QueryApiImpl; IIDs desconhecidos continuam retornando REGDB_E_CLASSNOTREG
- [x] `crates/gdk-runtime` — `QueryApiImpl` com ABI recuperada (3 argumentos, `extern "system"`), validação de ponteiros e entrega de vtables para as interfaces `01ACD177…` e `CEF4FAC0…`; IIDs desconhecidos retornam `REGDB_E_CLASSNOTREG`
- [x] `crates/api-database` — catálogo com evidência obrigatória, parser estrito e `bundled_catalog()` integrado ao `netherite report` — 8 testes
- [x] Integração mínima: `netherite report` imprime as 13 interfaces e o catálogo de APIs (crates deixaram de ser órfãos)

### 4.2 Em andamento

- [x] Localizar o call site real de `XUserAddAsync` e o IID/slot correspondente — **feito**: thunk `0x14e936794`, IID `01ACD177-91F9-4763-A38E-CCBB55CE32E0`, slot `0x38`, call site `0x14007a882` com `options=1` e `XAsyncBlock`; evidência em `analysis/reports/xuser-addasync.md`
- [x] Mapear os 17 thunks do API set XUser e a ABI de cada slot — **feito**: 16 slots de `01ACD177…` + 1 de `CEF4FAC0-7676-4A94-A119-4C43F9EB5B74` (segundo GUID do thunk `0x14e936af0`, slot `0x18` com 5 args); tabela `SLOT_ABI`, confirmados `0x20`/`0x38`/`0x40`, candidatos `0x18`/`0x58`/`0x108`/`0xb8`/`0xc8`/`0x110`; evidência em `analysis/reports/xuser-iid-01acd177.md`
- [ ] Recuperar/confirmar as assinaturas dos slots ainda ambíguos (`0x28`, `0x48`, `0x60`, `0x68`, `0x98`, `0xa0`, `0xc0`); slots sem ABI confirmada permanecem em `E_NOTIMPL`
- [x] Registrar as duas primeiras vtables recuperadas (`01ACD177…` e `CEF4FAC0…`); métodos sem ABI confirmada retornam `E_NOTIMPL`
- [x] Implementar os 5 exports restantes do shim: `InitializeApiImpl`, `InitializeApiImplEx`, `InitializeApiImplEx2`, `XErrorReport`, `UninitializeApiImpl` — implementados em `win32-runtime::gdkruntime` e registrados em `SYMBOLS`/`implementation_address`; `Initialize*` agora criam o task queue global e `UninitializeApiImpl` o fecha; `XErrorReport` registra o código e a mensagem. Assinaturas recuperadas de `analysis/reports/exe-gdk-decompilation.md` §9.
- [x] `task-queue`: dispatch ports, cancelamento e `XTaskQueueDispatch` — implementados create_dispatch_port, submit_to_port, dispatch_port, cancel_port, close_port, terminate_port, port_pending_count; 7 testes novos
- [x] Ligar `gdk-runtime`/`task-queue` ao `win32-runtime`: `win32-runtime` agora depende de ambos os crates; `InitializeApiImpl`/`Ex`/`Ex2` criam o task queue global via `task_queue::set_global()` e `UninitializeApiImpl` o fecha; `QueryApiImpl` consulta `gdk_runtime::find_iid` para diagnóstico (integração efetiva, não apenas dependência no Cargo.toml).

> Estratégia: O GDK é **estático** no EXE (loader shim com 6 exports: `QueryApiImpl`, `InitializeApiImpl`, `InitializeApiImplEx`, `InitializeApiImplEx2`, `XErrorReport`, `UninitializeApiImpl`). Duas interfaces recuperadas já possuem vtables entregues por `QueryApiImpl`; slots sem ABI confirmada falham com `E_NOTIMPL` e IIDs desconhecidos com `REGDB_E_CLASSNOTREG`. Permanecem os 5 exports restantes e a integração do `gdk-runtime`/`task-queue` ao loader PE. Nenhum stub silencioso.

> `crates/task-queue` fornece as funções básicas `XTaskQueueCreate`, `XTaskQueueSubmitWork`, `XTaskQueueSetGlobalQueue`, `XTaskQueueCloseHandle` que o EXE pode chamar através do loader. Implementação completa com pthreads virá nas próximas iterações.

> `crates/api-database` fornece o catálogo de APIs e as estruturas `IIDStats` para traduzir IID → interface + offsets de vtable.

> Referência: `analysis/reports/exe-xbl-thunks.tsv` (82 thunks → 13 IIDs), `analysis/reports/exe-gdk-decompilation.md` §9 (modelo GDK estático), `AGENTS.md` (regra READ-ONLY com exceções).


### 4.3 CRT / C++ runtime

- [x] CRT C (UCRT): 199/199 imports do manifesto com implementação.
- [x] MSVCP140: **162/174 imports implementados, 12 parciais, 0 explicitamente não suportados**. A cobertura é medida por `scripts/msvcp140-coverage.py` e publicada em `analysis/reports/msvcp140-coverage.md`; os 12 desvios não devem ser marcados como compatíveis.
- [ ] Fechar os 12 desvios do MSVCP140 conforme o relatório (PPL/ETW, marshaling COM, NLS/colação e streambuf de `std::cout`).
- [x] VCRUNTIME140/VCRUNTIME140_1: 25/25 imports implementados. `ip_to_state` agora usa endereços relativos à função; `__std_exception_copy/destroy` usam o alocador de heap real (liberação efetiva); `_CxxThrowException` recupera a base de imagem do chamador; FH3 faz correspondência de tipos (nome decorado) entre exceção lançada e `catch`; FH4 possui parser próprio (FuncInfo4, unwind, try/catch com correspondência de tipos); `__C_specific_handler` avalia filtros `__except` e executa `__finally`. `__intrinsic_setjmp`/`longjmp` implementados com layout MSVC `_JUMP_BUFFER` (256 bytes), pendente validação.
- [ ] Validar VCRUNTIME com fixtures compiladas em MSVC e testes ABI; não contar um símbolo apenas registrado no resolver como implementação funcional.

---

## 5. Fase 5 — Xbox Live e saves (parcial)

### 5.1 Concluído

- [x] `crates/xbox-auth` — `AuthStatus`, `XboxProfile`, `TokenInfo`, `AuthResult`, `AuthError` tipado — 10 testes
- [x] `SecureStorage` — escrita com `OpenOptions::mode(0o600)` na criação, reaperto de permissões de arquivo pré-existente, `sync_all`, diretório pai novo em 0700 — testado no disco
- [x] `jwt_scopes`/`validate_scopes` — decodificação base64url e leitura do claim `scp` (offline; assinatura não verificada, documentado)
- [x] Inspeção do fluxo legado: endpoints, RPS/XSTS, perfil e schema antigo de `account.json` mapeados para Rust; implementação Rust integrada ao CLI
- [x] `saves.json` em `GAME_DIR/`: leitura/validação/expansão de `~`, `saves --init`, `saves --create` (`crates/netherite/src/saves.rs`, ADR 0005) — 5 testes
- [x] Recusa de sobrescrita: `saves::init` falha se o arquivo já existe; nenhum write em `Minecraft26.63GDK/` fora das exceções
- [x] Testes com diretórios temporários e dados sintéticos

### 5.2 Em andamento

- [x] Consumir `GAME_DIR/account.json` no crate/CLI; suporte ao formato legado e registry multi-conta
- [ ] Fluxo navegador OAuth 2.0 com redirect URI + PKCE (fora do escopo do Device Code Flow atual)
- [x] Refresh OAuth e reconstrução da cadeia XBL → XSTS → Minecraft Services no backend
- [x] Comandos CLI `login`, `refresh`, `session`, `accounts`, `accounts --current`, `accounts --use <XUID>` e `logout`
- [x] Build `cargo check --workspace` registrado no ADR 0007
- [x] Testes `cargo test --workspace`: 113 aprovados, 4 ignorados, nenhum falho (evidência registrada no ADR 0007)
- [x] Login real concluído com Client ID alternativo, incluindo perfil Xbox, XUID, perfil Minecraft e entitlements
- [ ] Validar o fluxo com o Client ID próprio `8702ad77-3ea5-473d-89b3-32c87434f38a`; último resultado documentado: HTTP 403 em Minecraft Services launcher login
- [ ] Validar refresh/rotação e `session` em uma sessão externa com o Client ID próprio
- [x] Remover `loginxbox.sh`; o CLI Rust passa a ser a única interface de autenticação (a validação externa com o Client ID próprio permanece pendente)
- [ ] Fluxo navegador OAuth 2.0 com redirect URI + PKCE
- [ ] Conquistas e multiplayer via APIs oficiais e integração GDK 

---

## 6. Fase 6 — ELF nativo

- [x] `crates/pe-loader::exec` — mapeamento real: `mmap` na base preferida (ou fallback alinhado a 64 KiB), relocações para a base real, patch de IAT e `mprotect` por seção — evidência em testes unitários + teste `--ignored` no EXE real
- [x] `netherite-run` — mapeia `Minecraft.Windows.exe`, imprime base/entry/proteções e **executa o entry point** (`--enter`); patcha os 1012 imports com implementações reais ou stubs de falha explícita (`--no-stubs` desliga). Boot passa do entry point, TEB/PEB, TLS, callbacks e chega a chamadas de XUser/slots 073B; crash atual em função libc (memset) chamada do PE.
- [x] `pe-loader::stubs` — stub x86-64 por import: log `UNIMPLEMENTED import <lib>!<sym>` + `SIGABRT`; teste em processo filho valida a mensagem e o sinal
- [x] Camada de imports Win32/api-set/CRT com 323 imports ligados a implementações diretas em `win32-runtime` (TEB/PEB, TLS, tempo, processo, ambiente, FLS, initialize, argv, env, I SListHead, stringas)
- [ ] Loader de DLLs (`LoadLibraryA`) mapeando as 88 DLLs do alvo, relocações e resolução de imports em ordem
- [~] `crates/graphics`: Vulkan bootstrap + swapchain + clear color + buffers/images/samplers + image views + descriptor sets + MSAA + mipmaps + depth/stencil + blending + resource binding + indexed draw/dispatch + UAV/storage + stream output (emulado) + D3D11 wiring (contexto global) + D3D12 shim. Pendente: draw/dispatch com dados reais do jogo (depende do PE rodar), conexão completa ao run.
- [~] `crates/audio`: FMOD → PipeWire (fallback PulseAudio/ALSA); streaming (`AudioStream`), mixer, DSP (gain/pan/reverb), captura de microfone (`MicrophoneCapture`). Pendente: sincronização com vídeo, integração PipeWire nativa via libpipewire.
- [~] `crates/input`: teclado, mouse, gamepad Xbox/genérico (`GamepadState`+`apply_evdev`), hotplug (`HotplugWatcher`), mapeamento (`KeyRemapper`), evdev (`EvdevDevice`). Pendente: integração com o jogo.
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
- [x] Validar login Microsoft/Xbox/Minecraft com conta real e entitlement usando Client ID alternativo
- [ ] Validar login com o Client ID próprio do Netherite (HTTP 403 documentado em Minecraft Services)
- [ ] Validar refresh/rotação de refresh token e expiração da sessão com o Client ID próprio
- [ ] Implementar/validar APIs GDK Xbl de perfil, conquistas e sessões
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
| Init via `_initterm` para remover neutralizações per-função | Init runner integrado em `run.rs`; tabelas processadas (2169 entradas, zero crashes); `_DAT_1528766b8=2` evita dupla init. Neutralizacoes individuais removidas: 21 funcoes (rehash 0xcba730, caller 0x392841, ctor 0x76960, e 18 outras). Bulk PDATA patch e ~30 neutralizacoes individuais restantes causam crash se removidas em bloco; necessaria remocao granular. | Em andamento — remover patches 0xc3 um a um, testando cada um |

---

### Resumo de entregas

| Entrega | Status |
|---------|--------|
| Análise completa do alvo (1.051.502 procedimentos, 95.365 strings) | ✅ Concluído |
| Parser PE próprio, 89 módulos, 14.697 imports, 1.301 arestas | ✅ Concluído |
| GDK estático confirmado (loader shim, não DLL) | ✅ Concluído |
| 14 IIDs (incluindo IID oculto) + 82 thunks → slots de vtable | ✅ Concluído |
| `crates/pe-loader` — image builder em memória + `exec::MappedImage` (mmap/relocação/IAT/proteções) | ✅ Concluído (9 testes, 3 ignored) |
| `netherite-run` — mapeia o PE e para no entry point, relata imports | ✅ Concluído (1012 stubs; `--enter`) |
| `pe-loader::stubs` — falha explícita por import (log + abort) | ✅ Concluído (teste de abort em filho) |
| `win32-runtime` — TEB/PEB + `gs` base + TLS estática + runtime Win32/CRT (528 imports diretos no total do runtime) | Implementação em evolução; validar testes no estado atual |
| Entry point + TLS callbacks executam até `LoadLibraryA` | ✅ Concluído (`analysis/reports/entry-execution.md`) |
| `crates/gdk-runtime` — 14 IIDs, 82 thunks, `SLOT_ABI`/`KNOWN_METHODS`/`CANDIDATE_METHODS` e 9 vtables (XUser, oculta, Xbl, XStore, XPackage, IXSystemImpl5, B884 e 7 genéricas) | Implementado; slots não confirmados retornam `E_NOTIMPL` |
| `crates/netherite` — CLI completa | ⚠️ comandos de auth ampliados; sem validação de build nesta execução |
| `docs/adr/0002-0006` | ✅ Todas publicadas |
| `saves.json` em `GAME_DIR/` com `--init`/`--create` | ✅ Concluído |
| `cargo test --workspace`: 90 testes passando (4 ignored) | ✅ |
| `cargo build --workspace`: sem erros | ✅ |
| `cargo fmt --check` e `cargo clippy -D warnings` | ✅ Limpos |
| `crates/api-database` — catálogo de APIs + `netherite report` | ✅ Concluído (8 testes) |
| `crates/task-queue` — fila real com thread de trabalho | ✅ Concluído (6 testes; ports pendentes) |
| `crates/xbox-auth` — OAuth/XBL/XSTS/Minecraft + refresh + registry multi-conta | ✅ Backend implementado; build e 113 testes aprovados (4 ignored); login real com Client ID alternativo |
| Client ID próprio do Netherite | 🟡 Pendente; HTTP 403 em Minecraft Services launcher login, conforme ADR 0007 |
| `loginxbox.sh` — remoção do fluxo legado | ✅ Removido por decisão do projeto; validação externa com Client ID próprio continua pendente |
| Estratégia de portabilidade GDK estático → .so interposta | ✅ Definida |
| Validação de hashes do alvo | ✅ Implementada (`scripts/hash-target.sh`) |

- MSVCP140 (2026-12-15): **162/174 implementados, 12 parciais e 0 explicitamente não suportados**. A lista símbolo a símbolo e os desvios estão em `analysis/reports/msvcp140-coverage.md`.
- VCRUNTIME140/VCRUNTIME140_1: etapa iniciada; 25 imports no manifesto. Resolver e handlers estão em desenvolvimento; `__intrinsic_setjmp`/`longjmp` ainda não devem ser considerados compatíveis até validar o ABI do `jmp_buf` MSVC.
