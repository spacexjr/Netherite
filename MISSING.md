# MISSING — o que falta para o port nativo

> Lista única e honesta das lacunas do Netherite. Só entra aqui o que **não
> existe** ou está **incompleto**; o que já funciona está em
> [`README.md`](README.md) e [`docs/limitations.md`](docs/limitations.md).
>
> Números medidos em 2026-12-13 contra
> `Minecraft26.63GDK/Minecraft.Windows.exe` (SHA-256 `882890ed…`,
> 12.952 arquivos no alvo, hash em `analysis/hashes/`).
>
> Regra: nenhuma lacuna pode ser fechada com stub silencioso. Enquanto algo
> faltar, a falha deve ser explícita (`ENOSYS`/`E_NOTIMPL`/erro tipado).

Legenda: **BLOQUEIA** = impede o próximo marco · **PENDENTE** = necessário,
mas depois · **RISCO** = precisa de investigação antes de estimar.

---

## 1. Onde o port para hoje

**Funciona de verdade**

- Parse PE do EXE e das 88 DLLs (`pe-analyzer`).
- Layout em memória, relocações, patch de IAT e proteções por seção
  (`pe-loader`), validado no EXE real.
- `netherite-run`: mapeia o alvo em `0x140000000`, entry point
  `0x14eea6340`, 8 seções protegidas.
- **Entry point, TEB/PEB e TLS do PE executam** (opt-in `--enter`): o CRT
  inicializa o security cookie, instala o startup lock, roda `_initterm_e`/
  `_initterm`, configura app type/argv/environment e chega aos callbacks TLS
  (`0x14e94b890`, `0x14e943700`) — ver
  [`analysis/reports/entry-execution.md`](analysis/reports/entry-execution.md).
- **528 imports com implementação direta** (`win32-runtime`), incluindo
  Win32/api-sets, CRT C, heap, sincronização, threads C11, FLS, ambiente,
  loader inicial, COM e Winsock.
- **Os 174 imports do `MSVCP140` têm handler próprio**: 170 implementados e 4
  com desvio documentado; o scaffold genérico foi removido.
- **484 imports de outras DLLs permanecem em stubs de falha explícita**.
- No CRT C (`api-ms-win-crt-*`), **199 de 199 imports** têm implementação;
  `_beginthreadex` implementado. Os 18 imports de `MallocRedirect.dll` também
  têm implementação.
- **TEB/PEB reais** com `gs` base via `arch_prctl`, `StackBase`/`StackLimit`
  do pthread atual e `PEB.ImageBaseAddress`.
- **TLS estática**: bloco de 11.600 bytes copiado da `.tls`, ponteiro em
  `TEB+0x58`, `_tls_index` gravado e os 2 callbacks executados com
  `DLL_PROCESS_ATTACH`.
- **MSVCP140 completo em resolução**: os 174 imports têm handler. 162 são
  implementações (C11 threads, `_Locimp`/`classic`/`ctype<char>`, `locale::id`,
  `exception_ptr`, `_Syserror_map`/`_Winerror_map`, spin lock do `shared_ptr`,
  `_Lockit` por categoria, PPL com pool real/trace, `basic_streambuf<char>`,
  `ios_base`/`basic_ios`, `basic_ostream`/`basic_istream` completos com
  locale/grouping/arredondamento, `_Yarn`, locale/facets reais incluindo
  `codecvt` UTF-8/CP1252 e `time_get`/`time_put` com nomes e semanas, e
  `std::cout` via `stdout` C). Os outros 12 têm desvios documentados
  (1 de unwind/exceção C++ remanescente — `__ExceptionPtrCopyException`; 6 de log PPL sem ETW, `_CallInContext` (marshaling COM capturado; MTA direto implementado),
  `_Getcoll` e `cout` como streambuf reconstruído).
  Status por símbolo em `analysis/reports/msvcp140-coverage.md`.
- **Winsock por ordinal**: `WS2_32!#8/#9/#14/#15` (`htonl/htons/ntohl/ntohs`).
- Stubs explícitos para os **484 imports não resolvidos**: cada slot imprime
  `UNIMPLEMENTED import <lib>!<sym>` e aborta.
- Catálogo de 14 interfaces / 82 thunks / ABI por slot (`gdk-runtime`).
- `saves.json`, autenticação Microsoft em migração Rust, CLI `netherite` (doctor/analyze/
  report/saves/build/test).
- 203 testes passando em `win32-runtime` (mais os demais crates).

**Não funciona**

- O jogo não roda: o entry, os callbacks TLS e boa parte da inicialização
  estática executam. O boot passa do antigo hang em `cnd_wait`, decodifica
  HSTRING, instala TEB/TLS em threads worker, desbloqueia slots 073B e
  chega a chamadas de XUser. O crash atual é em função libc (`memset`/
  `memcpy`, rip=0x7ff07a37f00c) chamada a partir de código PE em
  0x14f9a43f0 (fault=0x0, ponteiro nulo dentro da libc). A causa é um
  ponteiro inválido passado pelo PE, provavelmente retorno de slot GDK/
  WinRT não implementado.
- `std::cout` existe como objeto real (`basic_ostream` de 0x70 bytes, vbtable
  verificada no executável) e escreve/sincroniza no `FILE*` do `stdout` C,
  mas o streambuf é o reconstruído (não o `filebuf` da Microsoft).
- A formatação/leitura usa o locale do stream (`numpunct`/`grouping` e
  arredondamento half-away-from-zero); `_Strcoll`/`_Strxfrm` usam ICU/CLDR para locales nomeados, com CP1252/UTF-8; isso não é idêntico às regras NLS do Windows e falha explicitamente sem ICU ou locale suportado. Os desvios restantes
  estão listados símbolo a símbolo no relatório (12 parciais).
- Unwind C++ parcial: `_X*`/`_Throw_Cpp_error` agora lançam via dispatcher; FH3 reconstruído executa destructors no unwind pass mas não faz type matching no search pass; o PPL executa chores num pool
  real de threads com trace em ring buffer (sem ETW) e `_CallInContext` executa no MTA, sem marshaling COM capturado.
- Dos 1012 imports: **475 têm implementação direta** (antes do MSVCP140 final
  eram menos; os 174 do MSVCP140 agora contam) e 537 continuam em stub de falha
  explícita.
- `GetProcAddress` ainda devolve `null` para DLLs de app; as 88 DLLs do jogo
  não são carregadas de verdade (só bibliotecas de sistema recebem handle).
- Duas vtables GDK foram registradas para as interfaces XUser recuperadas; os slots sem ABI confirmada retornam `E_NOTIMPL`. As demais interfaces GDK ainda não estão implementadas.
- Não há janela, frame, áudio, entrada, login dentro do jogo nem ELF final.

O caminho crítico atual é: **semântica real das facets/iostream da STL →
loader de DLLs de app (`GetProcAddress`) → inicialização GDK → boot**.

---

## 2. Caminho crítico até o entry point (Marco A)

| # | Lacuna | Por que bloqueia | Estado/evidência |
|---|---|---|---|
| 1 | **TEB/PEB e base do `gs`** | O código Windows lê `gs:[0x30]` (TEB) e `gs:[0x60]` (PEB) logo no início; sem isso o primeiro acesso segfaulta. | **Feito**: `win32-runtime::teb` aloca TEB/PEB, preenche `Self`, `StackBase/Limit`, `ClientId`, `PEB.ImageBaseAddress` e instala via `arch_prctl(ARCH_SET_GS)`. |
| 2 | **TLS do PE** | `.tls` tem 2 callbacks (`base+0xe94b890`, `base+0xe943700`) e slots que `FlsAlloc`/`FlsSetValue` usam. | **Feito**: 11.600 bytes de template copiados, `TEB+0x58` aponta para o slot 0, `_tls_index` gravado e os 2 callbacks rodam com `DLL_PROCESS_ATTACH`. |
| 3 | **Camada de imports** | São 1012 símbolos em 88 DLLs. Sem resolução, a primeira chamada indireta cai em endereço inválido. | **Parcial**: 528 imports com implementação direta (os 174 do MSVCP140 entre eles) e 484 em stubs de falha explícita. Resolução por ordinal (Winsock) implementada. |
| 4 | **Win32 núcleo** | Memória, arquivos, threads, sincronização, heaps, erros, bibliotecas e registro são pré-requisito de qualquer boot. | **Iniciado**: tempo, processo/thread, ambiente, FLS, `SYSTEM_INFO`, heap, sincronização, threads C11, `GetStartupInfoW`, `GetModuleFileName*`, `LoadLibraryEx*`/`GetModuleHandle*`. Faltam arquivos, registro e carregamento real de DLLs de app. |
| 5 | **CRT / C++ runtime** | 416 imports: `MSVCP140` (174, C++ ABI), `VCRUNTIME140*` (25), `api-ms-win-crt-*` (199), `MallocRedirect` (18). Não dá para linkar `libstdc++` direto. | **CRT C**: 199/199 imports UCRT implementados, incluindo `_beginthreadex`. `MSVCP140`: 170 implementados, 4 parciais e 0 sem handler. `VCRUNTIME140*`: 25/25 imports implementados (15 em `exception`/`vcruntime` + 10 em `memory`: memchr, memcmp, memcpy, memmove, memset, strchr, strrchr, strstr, wcsrchr, wcsstr). EH (FH3/FH4/SEH), `std::exception`, `type_info`, setjmp/longjmp implementados. Pendentes: validação com fixtures MSVC e conversão de `this` para classes base no `catch`. |
| 6 | **Exceções/unwind** | O alvo usa `.pdata`, `__C_specific_handler`, `__CxxFrameHandler3`/`4` e `RaiseException`; sem unwind, qualquer exceção C++ aborta. | **Execução pronta**: parser valida `.pdata`/`UNWIND_INFO`; `win32-runtime::unwind` registra function tables validadas, mantém `UNWIND_HISTORY_TABLE`, aceita tabelas dinâmicas, executa `RtlVirtualUnwind` transacional (opcodes, epilogues v1/v2, `PUSH_MACHFRAME`, chained), restaura o contexto completo e caminha frames em `RtlUnwindEx` chamando language handlers. Dispatcher SEH/C++ implementado em `win32-runtime::exception` (`RtlDispatchException`-style search pass, `__C_specific_handler`/`__CxxFrameHandler3/4`, cleanup pass via `RtlUnwindEx`); `_CxxThrowException` e os helpers `_X*`/`_Throw_Cpp_error` lançam via dispatcher. Falta `STATUS_LONGJUMP` e type matching de `catch` no FH3. |
| 7 | **Shim GDK** | O jogo depende de interfaces XGame/XUser e de seus contratos COM. | Parcial: `QueryApiImpl` registra 9 vtables (XUser, oculta, Xbl, XStore, XPackage, IXSystemImpl5, B884 e 7 genéricas); os slots não confirmados falham com `E_NOTIMPL`. Exports e interfaces restantes continuam pendentes. |
| 8 | **Loader de DLLs** | `LoadLibraryA/W` e `LoadLibraryExW/A` já respondem, mas carregam só bibliotecas de sistema; as 88 DLLs do jogo precisam ser mapeadas, relocadas e resolvidas em ordem. | **Parcial**: `LoadLibraryExW(xgameruntime.dll)` retorna falha explícita; `GetProcAddress` ainda devolve `null`. Próximo bloqueio após a STL. |

**Critério para fechar o Marco A:** um processo Linux executa
`base+0xeea6340`, os callbacks TLS rodam e as primeiras chamadas Win32
aparecem em log, com falha explícita onde ainda não há implementação.

> Estado: **Marco A atingido**. Entry, TEB/PEB, TLS e callbacks executam; 475
> imports têm implementação direta. O próximo bloqueio deixou de ser um import
> sem implementação e passou a ser **semântica de objeto C++** (facet da STL
> sem vtable; ver `analysis/reports/entry-execution.md`).

---

## 3. Imports não resolvidos (medido: 1012 em 88 DLLs)

Resumo por categoria (soma exata = 1012):

| Categoria | Bibliotecas | Imports | Observação |
|---|---:|---:|---|
| CRT / C++ | 15 | **416** | Maior bloco; inclui 174 de `MSVCP140` |
| Win32 núcleo | 50 | **183** | 50 bibliotecas `api-ms-win-core-*` + `KERNEL32` |
| UI / render | 10 | **146** | `USER32` 55, `cohtml*` 78, `GDI32`/DWM/SHELL |
| GDK / Xbox / WebView bootstrap | 5 | **141** | `Xbox.Services.C.Thunks` 84, `libHttpClient` 28, PlayFab 26 |
| Rede / segurança | 7 | **64** | `WS2_32` 39, `CRYPT32` 7, cryptoapi 14 |
| Áudio | 1 | **62** | `fmod.dll` (C++ ABI) |

Fatos que mudam a estratégia:

- `KERNEL32.dll` importa **apenas 2** símbolos (`CreateFiber`,
  `ConvertThreadToFiber`). Quase todo o resto vem por **api-sets**
  (`api-ms-win-core-*`). Resolver api-set não é opcional.
- `MSVCP140` + `VCRUNTIME140*` são C++ com name mangling MSVC; a camada
  precisa da ABI, não só de funções C.
- `cohtml.WindowsDesktop`/`cohtml_icuuc` (78) e `fmod` (62) são C++; a UI web
  e o áudio dependem dessa ABI.
- `MallocRedirect` (18) e `WERHandler` (1) são específicos do empacotamento.

Tabela completa das 88 bibliotecas no [Apêndice A](#apêndice-a--imports-por-dll).

---

## 4. GDK / Xbox Live

**Exports do shim `xgameruntime.dll` que faltam (5 de 6)**

| Export | Assinatura recuperada | Estado |
|---|---|---|
| `InitializeApiImpl` | `(0x6336, 0x2712)` | implementado; cria o task queue global |
| `InitializeApiImplEx` | `(0x633600002712, 0x65f400001ea9, flags\|2)` | implementado; cria o task queue global |
| `InitializeApiImplEx2` | `(…, flags\|2, options)` | implementado; cria o task queue global |
| `XErrorReport` | `(HRESULT, const char*, …)` | implementado; registra código e mensagem |
| `UninitializeApiImpl` | — | implementado; fecha o task queue global |
| `QueryApiImpl` | `(GUID*, GUID*, void**)` | entrega vtables para `01ACD177…` e `CEF4FAC0…`; IIDs desconhecidos retornam `REGDB_E_CLASSNOTREG` |

**Interfaces**

- 14 IIDs, 82 thunks, 17 slots do API set XUser mapeados.
- **9 vtables** entregues: `01ACD177…`, `CEF4FAC0…`, `B09D803C…` (Xbl), `0DD112AC…` (XStore), `AF406016…` (XPackage), `E349BD1A…` (IXSystemImpl5), `B884675D…` e mais **7 interfaces genéricas** (3E241977, 37E56907, 7F0FE8B8, 7D824997, 8CA467F7, 8836FE87, 1B339674) com vtables honestas (E_NOTIMPL). Slots sem ABI confirmada retornam `E_NOTIMPL`; IIDs verdadeiramente desconhecidos retornam `REGDB_E_CLASSNOTREG`.
- API set XUser (`01ACD177…`): 16 slots; só 3 métodos confirmados
  (`XUserAddAsync` `0x38`, `XUserAddResult` `0x40`, `XUserCloseHandle`
  `0x20`), 6 candidatos inferidos e 7 slots sem nome.
- Interface oculta `CEF4FAC0…`: 1 slot medido, sem nome.
- As outras 12 interfaces não têm nem ABI levantada.

**Outros**

- `XTaskQueue`: só existe fila com thread; faltam dispatch ports,
  `XTaskQueueDispatch`, cancelamento e submissão de I/O.
- `XStore`, conquistas, multiplayer (`PlayFab*`), `libHttpClient` e
  `GameInput` não têm implementação.
- Nome oficial da interface `01ACD177…` ainda é inferência ("XUser").

---

## 5. Crates que não existem

| Componente | Estado | Bloqueia |
|---|---|---|
| `graphics` (D3D11/12/DXGI → Vulkan) | não existe | primeiro frame; 146 imports de UI/render incluem GDI/DWM/cohtml |
| `audio` (FMOD → PipeWire/PulseAudio/ALSA) | não existe | som; 62 imports C++ |
| `input` (teclado/mouse/gamepad) | não existe | jogabilidade |
| `elf-builder` (link final, `rpath`, `.so`) | não existe | `dist/netherite` |
| Camada Win32/api-set | **iniciada** em `win32-runtime` (ADR 0006): 528 imports com implementação direta | boot completo |
| `win32-runtime` (TEB/PEB, TLS, Win32 real) | TEB/PEB + TLS + CRT C + heap/sincronização/threads + loader inicial + locale/facets/iostream/PPL reais | arquivos, registro, carregamento real de DLLs de app |

> O ADR 0006 registra `win32-runtime` como dono da camada Win32; o
> `pe-loader` continua só mapeando/relocando/protegendo/patcheando.

---

## 6. Pendências nos crates existentes

### `pe-loader`
- Executar TLS (diretório, slots, callbacks) — hoje só lista os endereços.
- **Stubs de import**: existem (`ImportStubs`, log + abort) e o dispatch para
  implementações reais já liga 528 imports com implementação direta via `win32-runtime`. Ordinais sem
  nome são resolvidos por tabela (`resolve_ordinal`).
- **Carregamento real de DLLs de app**: `LoadLibraryEx*` só devolve handle para
  bibliotecas de sistema; `GetProcAddress` ainda devolve `null`.
- **Delay-load**: `ImportLibrary::delay_load` é lido e o stub registra a flag,
  mas `resolve_imports` ainda patcha o IAT direto. Delay-load exige thunk
  auxiliar, não patch imediato.
- Exceções/unwind (`.pdata`, handlers C/C++).
- Seção `.xbld` (empacotamento Xbox) não tem semântica conhecida.
- `jump_to_entry` sem TEB/PEB/stack Windows.

### `gdk-runtime`
- 5 exports do shim ainda pendentes; 9 vtables registradas (XUser, oculta, Xbl, XStore, XPackage, IXSystemImpl5, B884 e 7 genéricas); slots ambíguos do XUser retornam `E_NOTIMPL`.
- Adicionar/expandir testes ABI das vtables (layout, offsets, aridade e retorno dos slots confirmados).

### `task-queue`
- Dispatch ports, `XTaskQueueDispatch`, cancelamento, terminado de I/O.

### `xbox-auth`
- Nenhum HTTP/TLS: device code, browser flow, refresh retornam
  O transporte OAuth/XBL/XSTS/Minecraft foi adicionado ao crate `xbox-auth`; build e validação real ainda pendentes.
- Sem verificação de assinatura JWT, conquistas ou multiplayer.

### `netherite` (CLI)
- `launch` só procura `dist/netherite`; o ELF não é produzido.
- `build` não gera `libnetherite_*.so` nem instala na pasta do jogo.
- Sem verificação de versão do jogo no boot (VAs/slots dependem de
  `1.26.6301.0`).

### `api-database`
- 9 entradas embutidas, sem persistência (`analysis/api-database.json`) e sem
  carga automática dos relatórios.

### `saves`
- Apenas `version: 1`; migração de formato ainda não existe.

---

## 7. Ferramentas e ambiente

| Item | Situação | Contorno atual |
|---|---|---|
| `radare2` / `rizin` | ausentes | Ghidra, REA, `objdump`, parser próprio |
| `patchelf` | ausente | definir `rpath`/soname no link (quando houver ELF) |
| `llvm-objdump` / `llvm-readobj` | ausentes | `objdump`/`readelf` |
| PDB `libHttpClient.GDK.pdb` | ausente | nomes recuperados; tipos incompletos |
| Ghidra headless | funciona (`/opt/ghidra`) | manter analisadores desabilitados no EXE |
| CI (`.github/workflows`) | não existe | gates rodam só localmente |
| `tests/` de integração | não existe | testes são unitários dentro dos crates |

---

## 8. Testes e validação que faltam

- **Execução real**: o `netherite-run --enter` mapeia e executa o entry point
  com TEB/PEB/TLS reais até o muro atual, mas nenhum teste automatizado cobre
  essa execução (depende do alvo). Os stubs têm teste de abort em processo
  filho.
- **ABI de vtable**: não há teste de tamanho/offset/assinatura das interfaces.
- **Gráficos/áudio/entrada**: nenhum teste (features não existem).
- **Boot**: tela inicial, criação/carregamento de mundo, primeiro frame.
- **Rede/auth**: login dentro do jogo, perfil, multiplayer.
- **Comparação com o original** (comportamento, saves, versão).
- Testes que exigem o alvo estão `#[ignore]` (4 hoje, incluindo o filho de
  abort) e não rodam no CI.

---

## 9. Riscos e desconhecidos

| Risco | Impacto | Ação necessária |
|---|---|---|
| CRT C++ MSVC (416 imports) | Pode inviabilizar bibliotecas C++ (`MSVCP140`, `cohtml`, `fmod`) sem uma ABI compatível | CRT C e núcleo de `locale`/`iostream` reconstruídos; `MSVCP140` com 162/174 implementados e 12 parciais documentados (concentrados em ETW, NLS, COM e `cout`) |
| GDK estático no EXE | Não basta trocar DLL; interfaces são resolvidas por IID | Duas vtables registradas; completar exports restantes, slots e interfaces adicionais (ADR 0002/0003) |
| Exceções C++ | Boot pode abortar na primeira exceção | Unwind + handlers |
| `.xbld` | Sem semântica documentada | Análise da seção/inicialização |
| Delay-load | Patch direto do IAT é incorreto | Implementar thunks de delay-load |
| D3D11/12 → Vulkan | Cobertura de recursos pode ser parcial | Mapear somente o que o boot chama |
| Versão do jogo | VAs, IIDs e slots podem mudar em update | Detectar versão no boot e falhar explicitamente |
| Anti-cheat/DRM | Proibido contornar | Não é lacuna a “resolver”; autenticação só oficial |

---

## 10. Ordem recomendada (com critério de pronto)

1. **Tracer + stubs de import explícitos** — **stubs prontos**
   - Tabela `library!symbol → handler`; não implementado retorna erro e loga.
   - Feito: `ImportStubs` patcha os 1012 slots, loga e aborta; teste em filho.
   - Falta: um handler real por símbolo, guiado pelo primeiro boot.
2. **TEB/PEB + TLS**
   - Pronto quando: callbacks TLS de `0xe94b890`/`0xe943700` executam e o
     entry point é alcançado sem segfault de `gs`.
3. **Win32 mínimo** (memória, threads, sincronização, arquivos, erros,
   library-loader, heaps, registro).
   - **Em andamento**: tempo, processo/thread, ambiente, FLS, `SYSTEM_INFO`,
     heap, sincronização, threads C11, `GetStartupInfoW`, `GetModuleFileName*`,
     `LoadLibraryEx*`/`GetModuleHandle*` e `CoInitializeEx` prontos. Faltam
     arquivos, registro e o carregamento real das DLLs de app.
   - Guiado pelo log do passo 1, não por lista de desejos.
4. **CRT/C++ mínimo** para o subconjunto realmente chamado.
   - **Em andamento**: CRT C majoritariamente pronto; `MSVCP140` com
     mutex/CV/thread e `_Locimp`/`_Getcat` mínimos. Próximo: facets reais
     (`ctype`/`collate`/`numpunct`), formatadores de iostream e type matching de `catch` no FH3.
5. **Shim GDK**: 5 exports + vtable XUser (`0x38`/`0x40`/`0x20` primeiro).
6. **Gráficos/áudio/entrada** somente após saber o que o boot chama.
7. **`elf-builder` + `dist/netherite`** e instalação aditiva (ADR 0004).
8. **Validação** (Fase 7): boot, mundo, frame, áudio, input, login,
   multiplayer, comparação.

---

## 11. O que **não** está faltando (fora de escopo)

- Reescrever o motor ou criar “Minecraft-like”.
- Usar Wine/Proton no binário final (só diagnóstico).
- Contornar DRM, anticheat ou licenciamento.
- Capturar credenciais ou falsificar tokens.
- Modificar `Minecraft26.63GDK/` — o alvo permanece read-only.

---

## Apêndice A — imports por DLL

Medido com:

```bash
cargo run -p netherite --bin netherite-run -- \
  --game-dir ./Minecraft26.63GDK --all-imports
```

Total: **1012** símbolos em **88** bibliotecas.

| DLL | imports |
|---|---:|
| `CRYPT32.dll` | 7 |
| `GDI32.dll` | 4 |
| `IMM32.dll` | 1 |
| `IPHLPAPI.DLL` | 1 |
| `KERNEL32.dll` | 2 |
| `MSVCP140.dll` | 174 |
| `MallocRedirect.dll` | 18 |
| `Microsoft.WindowsAppRuntime.Bootstrap.dll` | 2 |
| `Microsoft.Xbox.Services.C.Thunks.dll` | 84 |
| `OLEAUT32.dll` | 4 |
| `PlayFabMultiplayerGDK.dll` | 26 |
| `SHELL32.dll` | 2 |
| `SHLWAPI.dll` | 1 |
| `USER32.dll` | 55 |
| `VCRUNTIME140.dll` | 24 |
| `VCRUNTIME140_1.dll` | 1 |
| `WERHandler.dll` | 1 |
| `WS2_32.dll` | 39 |
| `WTSAPI32.dll` | 2 |
| `api-ms-win-core-com-l1-1-0.dll` | 7 |
| `api-ms-win-core-console-l1-1-0.dll` | 6 |
| `api-ms-win-core-console-l2-1-0.dll` | 1 |
| `api-ms-win-core-console-l2-2-0.dll` | 1 |
| `api-ms-win-core-console-l3-2-0.dll` | 1 |
| `api-ms-win-core-debug-l1-1-0.dll` | 3 |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | 5 |
| `api-ms-win-core-fibers-l1-1-0.dll` | 3 |
| `api-ms-win-core-fibers-l2-1-0.dll` | 3 |
| `api-ms-win-core-file-l1-1-0.dll` | 21 |
| `api-ms-win-core-file-l1-2-0.dll` | 1 |
| `api-ms-win-core-file-l1-2-2.dll` | 1 |
| `api-ms-win-core-file-l2-1-0.dll` | 2 |
| `api-ms-win-core-handle-l1-1-0.dll` | 1 |
| `api-ms-win-core-heap-l1-1-0.dll` | 4 |
| `api-ms-win-core-heap-l2-1-0.dll` | 3 |
| `api-ms-win-core-heap-obsolete-l1-1-0.dll` | 2 |
| `api-ms-win-core-interlocked-l1-1-0.dll` | 2 |
| `api-ms-win-core-io-l1-1-0.dll` | 1 |
| `api-ms-win-core-kernel32-legacy-l1-1-0.dll` | 2 |
| `api-ms-win-core-kernel32-legacy-l1-1-1.dll` | 1 |
| `api-ms-win-core-kernel32-legacy-l1-1-2.dll` | 1 |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | 9 |
| `api-ms-win-core-libraryloader-l1-2-1.dll` | 2 |
| `api-ms-win-core-localization-l1-2-0.dll` | 4 |
| `api-ms-win-core-memory-l1-1-0.dll` | 6 |
| `api-ms-win-core-processenvironment-l1-1-0.dll` | 6 |
| `api-ms-win-core-processthreads-l1-1-0.dll` | 17 |
| `api-ms-win-core-processthreads-l1-1-1.dll` | 2 |
| `api-ms-win-core-processtopology-obsolete-l1-1-0.dll` | 1 |
| `api-ms-win-core-profile-l1-1-0.dll` | 2 |
| `api-ms-win-core-psapi-l1-1-0.dll` | 1 |
| `api-ms-win-core-registry-l1-1-0.dll` | 7 |
| `api-ms-win-core-registry-l2-1-0.dll` | 1 |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | 3 |
| `api-ms-win-core-string-l1-1-0.dll` | 2 |
| `api-ms-win-core-synch-ansi-l1-1-0.dll` | 2 |
| `api-ms-win-core-synch-l1-1-0.dll` | 16 |
| `api-ms-win-core-synch-l1-2-0.dll` | 5 |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | 8 |
| `api-ms-win-core-sysinfo-l1-2-0.dll` | 2 |
| `api-ms-win-core-threadpool-l1-2-0.dll` | 1 |
| `api-ms-win-core-timezone-l1-1-0.dll` | 2 |
| `api-ms-win-core-winrt-error-l1-1-0.dll` | 1 |
| `api-ms-win-core-winrt-error-l1-1-1.dll` | 1 |
| `api-ms-win-core-winrt-l1-1-0.dll` | 1 |
| `api-ms-win-core-wow64-l1-1-1.dll` | 1 |
| `api-ms-win-crt-convert-l1-1-0.dll` | 12 |
| `api-ms-win-crt-environment-l1-1-0.dll` | 2 |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | 3 |
| `api-ms-win-crt-heap-l1-1-0.dll` | 1 |
| `api-ms-win-crt-locale-l1-1-0.dll` | 2 |
| `api-ms-win-crt-math-l1-1-0.dll` | 69 |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 30 |
| `api-ms-win-crt-stdio-l1-1-0.dll` | 34 |
| `api-ms-win-crt-string-l1-1-0.dll` | 31 |
| `api-ms-win-crt-time-l1-1-0.dll` | 12 |
| `api-ms-win-crt-utility-l1-1-0.dll` | 3 |
| `api-ms-win-ntuser-sysparams-l1-1-0.dll` | 3 |
| `api-ms-win-security-base-l1-1-0.dll` | 1 |
| `api-ms-win-security-cryptoapi-l1-1-0.dll` | 14 |
| `api-ms-win-security-lsalookup-ansi-l2-1-0.dll` | 1 |
| `api-ms-win-shcore-obsolete-l1-1-0.dll` | 1 |
| `bcrypt.dll` | 1 |
| `cohtml.WindowsDesktop.dll` | 59 |
| `cohtml_icuuc.dll` | 19 |
| `dwmapi.dll` | 1 |
| `fmod.dll` | 62 |
| `libHttpClient.dll` | 28 |

## Apêndice B — como regenerar

```bash
# lacunas de import (contagem por DLL)
cargo run -p netherite --bin netherite-run -- \
  --game-dir ./Minecraft26.63GDK --all-imports

# interfaces, métodos confirmados e candidatos
cargo run -p netherite --bin netherite -- report

# estado dos testes
cargo test --workspace

# integridade do alvo read-only
./scripts/hash-target.sh
```

Referências: [`TODO.md`](TODO.md), [`docs/limitations.md`](docs/limitations.md),
[`docs/adr/0003-port-strategy.md`](docs/adr/0003-port-strategy.md),
[`analysis/reports/xuser-iid-01acd177.md`](analysis/reports/xuser-iid-01acd177.md).
