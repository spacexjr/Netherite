# Limitações atuais

Estado real por componente. Cada item diz **o que existe**, **o que não
existe** e **como a ausência falha** (nunca em silêncio). Última revisão:
2026-12-10.

Regra de leitura: `[x]` no `TODO.md` só aparece quando há código + teste/
evidência. "Arquivo criado" não conta como implementação (AGENTS.md §6).

---

## 1. `gdk-runtime`

**Existe**

- 14 interfaces recuperadas (`IID_STATS`, `Guid` com layout Windows), 82
  thunks, slots de vtable e ABI por slot (`SLOT_ABI`) — evidência
  `analysis/reports/exe-xbl-thunks.tsv` e
  `analysis/reports/xuser-iid-01acd177.md`. Uma das interfaces
  (`CEF4FAC0-…`) só aparece no **segundo** GUID do thunk `0x14e936af0`.
- Export `QueryApiImpl` com a assinatura ABI recuperada em
  `analysis/reports/exe-gdk-decompilation.md` §9.3:
  `HRESULT QueryApiImpl(const GUID*, const GUID*, void**)`.
- Testes de GUID, tabela, validação de argumentos e caminho de falha.

**Não existe**

- Nenhuma vtable de interface. `QueryApiImpl` retorna
  `REGDB_E_CLASSNOTREG` para toda interface conhecida (e `E_POINTER` para
  argumentos nulos). Pares de GUIDs diferentes (`API set` + `interface`) são
  aceitos, não rejeitados. É a falha que o EXE já trata chamando
  `XErrorReport(0x89240107, ...)`.
- Os outros 5 exports do shim (`InitializeApiImpl`, `InitializeApiImplEx`,
  `InitializeApiImplEx2`, `XErrorReport`, `UninitializeApiImpl`).
- A implementação real de `XUser*` / `XStore*`. As assinaturas inventadas
  anteriores (`XUserGetHandle`, `XStoreInitialize`, ...) foram **removidas**.

**Localizado (evidência, ainda não implementado)**

- `XUserAddAsync`: thunk estático `0x14e936794`, IID
  `01ACD177-91F9-4763-A38E-CCBB55CE32E0`, vtable slot **`0x38`**,
  assinatura `HRESULT(uint32_t options, XAsyncBlock *async)`. Chamado pelo
  jogo em `0x14007a882` com `options = 1`, logo após
  `XGameRuntimeInitialize`. Detalhes e caminho de resultado em
  [`analysis/reports/xuser-addasync.md`](../analysis/reports/xuser-addasync.md).
- Mapa completo dos **17 thunks** do API set XUser (ABI de cada slot, 16 de
  `01ACD177…` + 1 de `CEF4FAC0…`) em
  [`analysis/reports/xuser-iid-01acd177.md`](../analysis/reports/xuser-iid-01acd177.md).
  Fato importante: o thunk `0x14e936af0` passa um **segundo GUID**
  `CEF4FAC0-7676-4A94-A119-4C43F9EB5B74`, que é a interface selecionada (seu
  slot `0x18` tem 5 argumentos, contra 2 do slot `0x18` de `01ACD177…`).
- Confirmados por evidência de call site: `0x20` `XUserCloseHandle`
  (`(ptr)→void`, fechamento em vários caminhos), `0x38` `XUserAddAsync`,
  `0x40` `XUserAddResult` (`XAsyncBlock*` → handle).
- Candidatos (inferidos, **fora** de `KNOWN_METHODS`): `0x18`
  `XUserDuplicateHandle`, `0x58` `XUserGetLocalId`/`XUserGetId`, `0x108`
  `XUserRegisterForChangeEvent`, `0xb8` `XUserGetTokenAndSignatureAsync`,
  `0xc8` `XUserGetTokenAndSignatureResult`, `0x110`
  `XUserUnregisterForChangeEvent`. Ver `CANDIDATE_METHODS`.
- Slots sem nome confiável: `0x28`, `0x48`, `0x60`, `0x68`, `0x98`, `0xa0`,
  `0xc0` (a aridade não distingue as APIs).
- Ainda **não** confirmados: o nome da interface `01ACD177…` ("XUser" é
  inferência a partir das strings/RTTI) e quaisquer tabelas de vtable.

**Próximo passo** depende de evidência: decidir as assinaturas dos slots
ambíguos e só então registrar a vtable (com `E_NOTIMPL` explícito onde a
implementação ainda não existe).

---

## 1.1 `pe-loader` (executor / Fase 6)

**Existe**

- `LoadedImage`: layout de headers + seções, relocações `Dir64`/`High*`,
  patch de IAT com lista explícita de não resolvidos, callbacks TLS.
- `exec::MappedImage`: reserva memória com `mmap` (base preferida via
  `MAP_FIXED_NOREPLACE`, fallback realocado e alinhado a 64 KiB), aplica
  relocações para a base real, patcha a IAT e aplica `mprotect` por seção
  (headers `r--`, `.text` `r-x`, `.data` `rw-` etc.).
- `netherite-run`: mapeia `Minecraft.Windows.exe`, imprime base/entry point,
  tabela de proteções e imports agrupados por DLL.
- `netherite-run --enter`: instala um reporter de `SIGSEGV`/`SIGILL`/`SIGBUS`
  (RIP/RSP/fault), instala TEB/PEB e TLS, e chama o entry point; no primeiro
  import sem implementação o stub imprime o símbolo e aborta.
- `stubs`: um stub x86-64 por import não implementado (986), com log
  `UNIMPLEMENTED import <lib>!<sym>` e `SIGABRT` na primeira chamada; nunca
  devolve sucesso falso. Teste de abort em processo filho.
- Testes: imagem sintética (relocação, IAT, proteções, `call_entry`), stubs
  (patch + abort) e, com `--ignored`, o EXE real (1012 imports, base
  `0x140000000`, entry `0x14eea6340`).

**Não existe**

- Import real para a maioria dos 1012 símbolos: 26 têm implementação,
  986 continuam em stub de falha explícita.
- `LoadLibraryA`/`GetProcAddress`/e `FreeLibrary` de DLLs libraryloader:
  - `LoadLibraryA` de `api-ms-win-core-libraryloader-l1-2-1.dll` agora resolvido
  - `GetProcAddress` de `api-ms-win-core-libraryloader-l1-2-0.dll` resolvido
  - `FreeLibrary` de `api-ms-win-core-libraryloader-l1-2-0.dll` resolvido
  - PE agora entra no entry point, TEB/PEB e TLS instalados
  - Aborta em `MallocRedirect.dll!malloc` (próximo bloqueio, não o original)
- `LoadLibraryA`/`GetProcAddress` e o carregamento das 88 DLLs (outros símbolos)
- Semântica correta de delay-load: a flag é registrada no stub, mas o IAT é
  patcheado direto (o thunk de delay-load ainda não existe).

---

## 1.2 `win32-runtime` (camada Win32 real)

**Existe** (26 imports do alvo, com teste)

- **TEB/PEB** (`teb`): `gs` base via `arch_prctl(ARCH_SET_GS)`, `Self`,
  `StackBase`/`StackLimit` do pthread atual, `ClientId`,
  `ThreadLocalStoragePointer`, `PEB.ImageBaseAddress`.
- **TLS estática** (`tls`): copia o template da `.tls` (11.600 bytes neste
  alvo), instala o slot 0 em `TEB+0x58`, grava `_tls_index` e executa os
  callbacks com `DLL_PROCESS_ATTACH`.
- **Tempo/processo**: `GetSystemTimeAsFileTime`, `GetCurrentThreadId`,
  `GetCurrentProcessId`, `QueryPerformanceCounter/Frequency`,
  `GetTickCount(64)`, `Sleep`, `IsDebuggerPresent`,
  `IsProcessorFeaturePresent`.
- **CRT**: `_initterm(_e)`, `_set_app_type`, `_set_fmode`, `__p__commode`,
  `_crt_atexit`, `_configure_wide_argv`, `_configthreadlocale`,
  `_initialize_wide/narrow_environment`.
- **Win32**: `InitializeSListHead`, `GetEnvironmentVariableA/W`,
  `FlsAlloc/Free/GetValue/SetValue`, `GetSystemInfo`/`GetNativeSystemInfo`.
- ABI: todas as funções exportadas usam `extern "win64"`.

**Não existe**

- Heap (`HeapAlloc`, `malloc`), arquivos/stdio, threads, sincronização,
  erros por thread, `LoadLibrary`/`GetProcAddress`.
- Locale real, C++ ABI (`MSVCP140`/`VCRUNTIME140`), SEH/unwind.
- `GetLastError`/`SetLastError` por thread (as funções que falhariam por
  último erro ainda não existem).

---

## 2. `task-queue`

**Existe**

- Fila real: thread de trabalho nomeada, canal de closures `Send`,
  `submit_work` genérico, `close` com join, handle compartilhável, fila global.
- Falha explícita: submissão após `close` retorna `TaskQueueStatus::Falha`;
  impossibilidade de criar a thread também retorna `Falha`.
- Testes comportamentais: a closure roda na thread `xtaskqueue-*`, ordem
  preservada, `close` aguarda o trabalho pendente.

**Não existe**

- `XTaskQueueDispatch` / dispatch ports / `XTaskQueueSubmitCallback` com
  portas de conclusão.
- Semântica de cancelamento e `XTaskQueueTerminate` com drenagem parcial.
- Tradução para handles opacos do GDK (o handle é um `Arc` Rust, não um
  ponteiro COM).

---

## 3. `api-database`

**Existe**

- `ApiStatus` (taxonomia do AGENTS §6), `DllClass` A–F, `ApiEntry` com
  evidência obrigatória, `ApiDatabase` com busca por nome/status/classe.
- `from_text` estrito: status/classe desconhecidos são **erro**, não default.
- `bundled_catalog()` com 7 entradas reais, ligado a `netherite report`.
- 8 testes.

**Não existe**

- Persistência em arquivo (`analysis/api-database.json` ainda não existe).
- Carga automática a partir dos relatórios de análise (o catálogo é embutido).

---

## 4. `xbox-auth`

**Existe**

- Estruturas `AuthStatus`, `XboxProfile`, `TokenInfo`, `AuthResult`.
- `AuthError` tipado (`NotImplemented`, `Io`, `InvalidToken`, `MissingScope`,
  `MissingField`).
- `SecureStorage`: grava com `OpenOptions::mode(0o600)` **na criação**,
  re-aperta permissões de arquivo pré-existente, `sync_all`, diretório pai novo
  em 0700.
- `jwt_scopes` / `validate_scopes`: decodifica base64url e lê o claim `scp`
  offline (assinatura **não** é verificada — documentado).
- 10 testes, incluindo permissões reais no disco e tokens malformados.

**Não existe**

- Qualquer requisição HTTP/TLS. O workspace não depende de cliente HTTP, então
  `begin_device_code`, `authenticate_device_code`, `authenticate_browser_flow`
  e `refresh_token` retornam `AuthError::NotImplemented` com a razão explícita.
- Verificação de assinatura JWT, refresh automático, conquistas, multiplayer.

**Fluxo funcional hoje:** `./loginxbox.sh` (device code → XBL → XSTS →
`profile.xboxlive.com`), que grava `GAME_DIR/account.json` com XUID e gamertag
reais. O crate ainda não consome esse arquivo.

---

## 5. `loginxbox.sh`

**Existe**

- Fluxo 100% oficial: `login.microsoftonline.com` (device code) →
  `user.auth.xboxlive.com` → `xsts.auth.xboxlive.com` → `profile.xboxlive.com`.
- XUID vem de `DisplayClaims.xui[0].xid`; gamertag/modern gamertag/picture do
  endpoint de perfil. Se o perfil falhar, `gamertag` fica `null` — nunca é
  inventada.
- `jq -n` para montar o JSON (sem injeção por interpolação de shell),
  `umask 077`, arquivo temporário + `mv`, `chmod 600`, backup do
  `account.json` anterior.
- Mensagens para erros XSTS conhecidos (conta sem perfil Xbox, região, conta
  infantil).

**Não existe**

- Nenhum consumidor de `account.json` (o binário `netherite` e o crate
  `xbox-auth` ainda não leem o arquivo).
- Refresh token automático no script (é feito no crate, quando implementado).
- Navegador com redirect/PKCE (só device code).

**Pré-requisito:** `XBOX_CLIENT_ID` de um app público no Azure com permissão
delegada `XboxLive.signin`/`XboxLive.offline_access` e "public client flows"
habilitado.

---

## 6. `saves` (Fase 5.1)

Implementado e testado: parser JSON próprio, `~` expandido, caminhos relativos
ancorados no diretório do config, `init` recusa sobrescrever, `.`/`..`
normalizados sem tocar no disco. Sem limitações conhecidas para o escopo atual;
migração de formato ainda não existe (só `version: 1`).

---

## 7. Cobertura de testes

- `cargo test --workspace`: **63 passing**, 4 ignored. Os ignored exigem o alvo
  read-only (323 MB) ou são o filho de abort dos stubs.
- `cargo clippy --workspace --all-targets -- -D warnings`: limpo.
- `cargo fmt --check`: limpo.
- `cargo test -p pe-analyzer -- --ignored`: valida IAT/relocações no EXE real
  (não roda no CI por custo).
