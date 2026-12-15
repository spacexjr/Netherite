# Execução do entry point original (Marco A — parcial)

Data: 2026-12-14
Alvo: `Minecraft26.63GDK/Minecraft.Windows.exe`
SHA-256: `882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8`

## Resultado

O entry point **original** `0x14eea6340` executou no processo Linux. A primeira
chamada Win32 (`api-ms-win-core-sysinfo-l1-1-0.dll!GetSystemTimeAsFileTime`)
foi resolvida para um stub de falha explícita, que imprimiu o símbolo e abortou
(`SIGABRT`, exit 134). Nenhuma API devolveu sucesso falso.

Comando:

```bash
./target/debug/netherite-run --game-dir ./Minecraft26.63GDK --enter
```

Saída relevante:

```text
## Entering (experimental)

calling entry point 0x14eea6340; the first unimplemented import will print its symbol and abort
[netherite] UNIMPLEMENTED import api-ms-win-core-sysinfo-l1-1-0.dll!GetSystemTimeAsFileTime (call #1)
[netherite] refusing to return a fabricated success; aborting
exit=134
```

## Por que não foi preciso TEB/PEB ainda

Os primeiros bytes do entry foram extraídos do arquivo
(`file_offset = 0x400 + 0xeea6340 - 0x1000`, `.text`) e desmontados:

```text
14eea6340: 48 83 ec 28        sub    $0x28,%rsp
14eea6344: e8 0b 00 00 00     call   0x14eea6354
14eea6349: 48 83 c4 28        add    $0x28,%rsp
14eea634d: e9 7a fe ff ff     jmp    0x14eea61cc
14eea6354: 48 89 5c 24 18     mov    %rbx,0x18(%rsp)
14eea6359: 55                 push   %rbp
14eea635a: 48 8b ec           mov    %rsp,%rbp
14eea635d: 48 83 ec 30        sub    $0x30,%rsp
14eea6361: 48 8b 05 58 3d 46 03  mov 0x3463d58(%rip),%rax   # cookie global
...
14eea6383: ff 15 c7 0c b0 00  call *0xb00cc7(%rip)        # GetSystemTimeAsFileTime
```

`FUN_14eea6354` é a inicialização do security cookie do CRT e chama imports
imediatamente, antes de qualquer acesso a `gs:[0x30]`/`gs:[0x60]`. Como o IAT
já está patcheado com stubs, a execução chega à primeira chamada e aborta ali.
Por isso o TEB/PEB ainda não foi exercitado — ele passa a ser necessário assim
que essa chamada for implementada.

## Transferência de controle

`MappedImage::call_entry` chama o entry como `unsafe extern "C" fn() -> u64`.
Um `call` normal já entrega o estado que o ABI Windows espera na entrada:
endereço de retorno empilhado e `rsp % 16 == 8`. O entry não recebe argumentos
e aloca o próprio shadow space (`sub rsp, 0x28`), então não há home area do
chamador. O entry sintético `mov eax, 42; ret` valida o caminho em teste
unitário.

## Limites deste resultado

- **Não** é o jogo rodando: só o entry do CRT executou até a primeira
  dependência Windows.
- Callbacks TLS (`0x14e94b890`, `0x14e943700`) **não** rodaram.
- TEB/PEB, exceções e a camada de imports real continuam ausentes.
- O processo termina em `SIGABRT` por desenho (stub explícito), não por
  sucesso.

## Próximo passo

Implementar as primeiras APIs observadas (`GetSystemTimeAsFileTime`,
`GetCurrentThreadId`, `GetCurrentProcessId`, `QueryPerformanceCounter`/
`QueryPerformanceFrequency`) com comportamento real e reexecutar, observando
o próximo símbolo. Quando o caminho exigir `gs`, aí entra o TEB/PEB.

Evidência relacionada: `analysis/reports/exe-startup.c` (call tree do entry),
`analysis/reports/xuser-iid-01acd177.md`, `crates/pe-loader/src/stubs.rs`.

---

# Continuação — TEB/PEB, TLS e 56 imports reais

Data: 2026-12-12
## Progressão observada

Com as 26 funções implementadas, a execução avançou em cadeia. Cada linha abaixo
é o símbolo que o stub reportou na primeira vez que faltou; a função anterior
foi implementada e a execução reexecutada:

| # | Símbolo | Implementação |
|---:|---|---|
| 1 | `api-ms-win-core-sysinfo!GetSystemTimeAsFileTime` | FILETIME desde 1601 |
| 2 | `GetCurrentThreadId` | `SYS_gettid` |
| 3 | `GetCurrentProcessId` | `std::process::id` |
| 4 | `QueryPerformanceCounter` | `Instant` monotônico, 1 GHz |
| 5 | `GetTickCount`/`GetTickCount64`/`Sleep` | relógio + `thread::sleep` |
| 6 | `_initterm_e` / `_initterm` | percorre a tabela e chama os inicializadores |
| 7 | `_set_app_type` / `_set_fmode` / `__p__commode` | estado real do CRT |
| 8 | `_crt_atexit` | registro LIFO de handlers |
| 9 | `_configure_wide_argv` | parsing Win32 + `__argc`/`__wargv` |
| 10 | `InitializeSListHead` | header de 16 bytes zerado |
| 11 | `_configthreadlocale` | modo por thread |
| 12 | `_initialize_wide_environment` | bloco UTF-16 do ambiente real |
| 13 | `GetEnvironmentVariableA/W` | `std::env` |
| 14 | `FlsAlloc`/`FlsFree`/`FlsGetValue`/`FlsSetValue` | 128 slots + callbacks |

Entre 13 e 14 apareceu o primeiro `SIGSEGV` em `gs:[0x30]`
(`__scrt_acquire_startup_lock`, `0x14e935ce4`): o TEB não existia.
Entre 14 e 15 apareceu `gs:[0x58]` (ThreadLocalStoragePointer): a TLS do PE
não estava instalada. Ambos foram corrigidos:

- `win32-runtime::teb` — TEB/PEB de verdade; `gs` base via
  `arch_prctl(ARCH_SET_GS)`; `StackBase`/`StackLimit` vêm de
  `pthread_getattr_np`; `PEB.ImageBaseAddress = base`.
- `win32-runtime::tls` — bloco de 11.600 bytes copiado da `.tls`, slot 0 em
  `TEB+0x58`, `_tls_index` em `0x1528767c8` e os 2 callbacks executados com
  `DLL_PROCESS_ATTACH`.

## Estado atual

```
TEB installed at 0x...
TLS installed: 11600 template bytes, 0 zero-fill, 2 callback(s)
implemented: 56
```

O entry point **original** `0x14eea6340` executou no processo Linux. O
`LoadLibraryA` de `api-ms-win-core-libraryloader-l1-2-1.dll` é resolvido e os
18 imports de `MallocRedirect.dll` (alocador C + `_strdup`/`_dupenv_s`) também,
via `heap`/`crt_string`. TEB/PEB e TLS estão instalados.

Os callbacks TLS (`0x14e94b890`, `0x14e943700`) foram executados com
`DLL_PROCESS_ATTACH`. O PE agora chama o entry point e passa do `malloc`; a
próxima fronteira é `MSVCP140.dll!_Mtx_init_in_situ` (ABI C++ / `MSVCP140`).

## Próximo passo real

`MallocRedirect.dll` está resolvido (18 imports de heap/CRT string). A próxima
fronteira é `MSVCP140.dll!_Mtx_init_in_situ`: a ABI C++ do runtime MSVC
(`MSVCP140`/`VCRUNTIME140`), com mutexes, `std::` containers e exceções. Isso
exige mapear cada símbolo importado para uma implementação compatível, não um
stub.
| 4 | `QueryPerformanceCounter` | `Instant` monotônico, 1 GHz |
| 5 | `GetTickCount`/`GetTickCount64`/`Sleep` | relógio + `thread::sleep` |
| 6 | `_initterm_e` / `_initterm` | percorre a tabela e chama os inicializadores |
| 7 | `_set_app_type` / `_set_fmode` / `__p__commode` | estado real do CRT |
| 8 | `_crt_atexit` | registro LIFO de handlers |
| 9 | `_configure_wide_argv` | parsing Win32 + `__argc`/`__wargv` |
| 10 | `InitializeSListHead` | header de 16 bytes zerado |
| 11 | `_configthreadlocale` | modo por thread |
| 12 | `_initialize_wide_environment` | bloco UTF-16 do ambiente real |
| 13 | `GetEnvironmentVariableA/W` | `std::env` |
| 14 | `FlsAlloc`/`FlsFree`/`FlsGetValue`/`FlsSetValue` | 128 slots + callbacks |
| 14.5 | `GetSystemInfo` | `/proc`/`available_parallelism` + CPUID |

Entre 4 e 5 apareceu o primeiro `SIGSEGV` em `gs:[0x30]`
(`__scrt_acquire_startup_lock`, `0x14e935ce4`): o TEB não existia.
Entre 14 e 15 apareceu `gs:[0x58]` (ThreadLocalStoragePointer): a TLS do PE
não estava instalada. Ambos foram corrigidos:

- `win32-runtime::teb` — TEB/PEB de verdade; `gs` base via
  `arch_prctl(ARCH_SET_GS)`; `StackBase`/`StackLimit` vêm de
  `pthread_getattr_np`; `PEB.ImageBaseAddress = base`.
- `win32-runtime::tls` — bloco de 11.600 bytes copiado da `.tls`, slot 0 em
  `TEB+0x58`, `_tls_index` em `0x1528767c8` e os 2 callbacks executados com
  `DLL_PROCESS_ATTACH`.

## Estado atual

```
TEB installed at 0x...
TLS installed: 11600 template bytes, 0 zero-fill, 2 callback(s)
implemented: 56
```

O entry point **original** `0x14eea6340` executou no processo Linux. O
`LoadLibraryA` de `api-ms-win-core-libraryloader-l1-2-1.dll` é resolvido e os
18 imports de `MallocRedirect.dll` (alocador C + `_strdup`/`_dupenv_s`) também,
via `heap`/`crt_string`. TEB/PEB e TLS estão instalados.

Os callbacks TLS (`0x14e94b890`, `0x14e943700`) foram executados com
`DLL_PROCESS_ATTACH`. O PE agora chama o entry point e passa do `malloc`; a
próxima fronteira é `MSVCP140.dll!_Mtx_init_in_situ` (ABI C++ / `MSVCP140`).

## Próximo passo real

`MallocRedirect.dll` está resolvido (18 imports de heap/CRT string). A próxima
fronteira é `MSVCP140.dll!_Mtx_init_in_situ`: a ABI C++ do runtime MSVC
(`MSVCP140`/`VCRUNTIME140`), com mutexes, `std::` containers e exceções. Isso
exige mapear cada símbolo importado para uma implementação compatível, não um
stub.
|---:|---|---|
| 1 | `api-ms-win-core-sysinfo!GetSystemTimeAsFileTime` | FILETIME desde 1601 |
| 2 | `GetCurrentThreadId` | `SYS_gettid` |
| 3 | `GetCurrentProcessId` | `std::process::id` |
| 4 | `QueryPerformanceCounter` | `Instant` monotônico, 1 GHz |
| 5 | `k32!GetTickCount`/`GetTickCount64`/`Sleep` | relógio + `thread::sleep` |
| 6 | `_initterm_e` / `_initterm` | percorre a tabela e chama os inicializadores |
| 7 | `_set_app_type` / `_set_fmode` / `__p__commode` | estado real do CRT |
| 8 | `_crt_atexit` | registro LIFO de handlers |
| 9 | `_configure_wide_argv` | parsing Win32 + `__argc`/`__wargv` |
| 10 | `InitializeSListHead` | header de 16 bytes zerado |
| 11 | `_configthreadlocale` | modo por thread |
| 12 | `_initialize_wide_environment` | bloco UTF-16 do ambiente real |
| 13 | `GetEnvironmentVariableA/W` | `std::env` |
| 14 | `FlsAlloc`/`FlsFree`/`FlsGetValue`/`FlsSetValue` | 128 slots + callbacks |
| 15 | `GetSystemInfo` | `/proc`/`available_parallelism` + CPUID |

Entre 4 e 5 apareceu o primeiro `SIGSEGV` em `gs:[0x30]`
(`__scrt_acquire_startup_lock`, `0x14e935ce4`): o TEB não existia.
Entre 14 e 15 apareceu `gs:[0x58]` (ThreadLocalStoragePointer): a TLS do PE
não estava instalada. Ambos foram corrigidos:

- `win32-runtime::teb` — TEB/PEB de verdade; `gs` base via
  `arch_prctl(ARCH_SET_GS)`; `StackBase`/`StackLimit` vêm de
  `pthread_getattr_np`; `PEB.ImageBaseAddress = base`.
- `win32-runtime::tls` — bloco de 11.600 bytes copiado da `.tls`, slot 0 em
  `TEB+0x58`, `_tls_index` em `0x1528767c8` e os 2 callbacks executados com
  `DLL_PROCESS_ATTACH`.

## Estado atual

```
TEB installed at 0x...
TLS installed: 11600 template bytes, 0 zero-fill, 2 callback(s)
implemented: 56
```

O entry point **original** `0x14eea6340` executou no processo Linux. O
`LoadLibraryA` de `api-ms-win-core-libraryloader-l1-2-1.dll` é resolvido e os
18 imports de `MallocRedirect.dll` (alocador C + `_strdup`/`_dupenv_s`) também,
via `heap`/`crt_string`. TEB/PEB e TLS estão instalados.

Os callbacks TLS (`0x14e94b890`, `0x14e943700`) foram executados com
`DLL_PROCESS_ATTACH`. O PE agora chama o entry point e passa do `malloc`; a
próxima fronteira é `MSVCP140.dll!_Mtx_init_in_situ` (ABI C++ / `MSVCP140`).

## Próximo passo real

`MallocRedirect.dll` está resolvido (18 imports de heap/CRT string). A próxima
fronteira é `MSVCP140.dll!_Mtx_init_in_situ`: a ABI C++ do runtime MSVC
(`MSVCP140`/`VCRUNTIME140`), com mutexes, `std::` containers e exceções. Isso
exige mapear cada símbolo importado para uma implementação compatível, não um
stub.

---

## Estado atual (2026-12-13, CRT concluído)

```
TEB installed at 0x...
TLS installed: 11600 template bytes, 0 zero-fill, 2 callback(s)
trap stubs: 719 (implemented: 293)
[netherite] UNIMPLEMENTED import MSVCP140.dll!??0ios_base@std@@IEAA@XZ (call #1)
```

Desde o bloqueio em `_Mtx_init_in_situ` foram implementados, com teste, os
blocos mecânicos do runtime: C11 threads; error-handling/debug; sincronização
(critical sections, SRW, eventos, semáforos, CV, InitOnce); heap Win32;
`api-ms-win-crt-math` completo (+ `_dsign`/`_fdsign`/`_ldsign`); string;
convert/environment; utility/locale (`qsort`, `rand`, `localeconv`); time
(gmtime/localtime/mktime/strftime via libc do host); runtime (errno,
exit/abort, onexit, signal/raise, strerror, terminate); stdio de arquivo sobre
`FILE` da libc; e filesystem (`_wstat64`/`_stat64i32`/`_wchmod`).

Progressão medida: `38 → 56 → 82 → 88 → 91 → 113 → 179 → 188 → 267 → 293`
imports resolvidos de 1012. Restam 719, dos quais ~282 são DLLs empacotadas
(loader), ~173 C++/SEH, ~141 Win32 core/api-sets, ~117 GUI/rede/segurança e 10
de CRT (`__stdio_common_v*printf`/`v*scanf`), agora parcialmente implementadas.

O CRT está essencialmente concluído. O bloqueio de execução agora é a **ABI
C++**: `MSVCP140.dll!??0ios_base@std@@IEAA@XZ` (`std::ios_base` construtor),
seguido dos demais 173 símbolos de iostreams/locale/Concurrency/SEH.

---

## Estado atual (2026-12-13, MSVCP140 + Winsock + loader inicial)

```
trap stubs: 566 (implemented: 446)
[netherite] Windows App Runtime bootstrap is not implemented; continuing ...
[netherite] LoadLibraryExW(xgameruntime.dll): app DLL not loaded yet
[netherite] signal 11: rip=0x14eec5b4b (image+0xeec5b4b) fault=0x1
```

Progressão medida nesta etapa: `293 → 446` imports resolvidos de 1012.

### O que foi destravado (com semântica, não só símbolo)

- **MSVCP140 iostream/locale**: os 165 símbolos-função passaram a resolver via
  `MSVCP140_SCAFFOLD`. Além do scaffold, três correções reais removeram os
  segfaults iniciais:
  - `?_Init@locale` passou a devolver um `_Locimp` válido e **zerado**
    (`msvcpp_locale.rs`), em vez de `1`. O jogo gravava `1` em `locale+8` e
    quebrava em `cmp 0x18(%rax),%r14` (`0x200c35`).
  - `_Locimp` recebe alocação maior que o layout modelado (`0x100` bytes
    zerados) porque o código lê `+0x28` antes das facets existirem; sem isso,
    `strlen` era chamado com ponteiro de heap não inicializado.
  - As fábricas `?_Getcat@…` (`ctype`, `codecvt`, `time_get`, `time_put`)
    publicam uma facet no out-parameter (`rcx`); o stub anterior deixava `null`
    e o chamador desreferenciava `null` (`0x200e15`).
- **Winsock**: imports por ordinal (`WS2_32!#8` = `htonl`) via
  `winsock::ordinal_address`; `#8/#9/#14/#15` (`htonl/htons/ntohl/ntohs`)
  implementados com teste.
- **COM**: `CoInitializeEx` com estado de apartment por thread
  (`S_OK`/`S_FALSE`/`RPC_E_CHANGED_MODE`).
- **Windows App Runtime**: `MddBootstrapInitialize2`/`MddBootstrapShutdown`
  são placeholders **ruidosos** (logam a ausência do serviço e retornam `S_OK`
  só para revelar o próximo bloqueio). Não é compatibilidade (categoria E).
- **Loader**: `LoadLibraryExW/A`, `GetModuleHandleW/A/ExW`,
  `GetModuleFileNameW/A`. `HMODULE` do módulo principal agora é o **base real**
  do image mapeado (`library::set_main_module`), não uma constante — o jogo
  desreferenciava `0x400000` como cabeçalho PE.

### Novo muro (semântica STL, não import)

O crash em `0xeec5b4b` (`mov (%rax),%rdx; mov (%rdx),%rax`, `fault=0x1`) é uma
fábrica de facet da STL devolvendo um objeto cujo primeiro campo (vtable) não
foi inicializado por um construtor do MSVCP140. Não se resolve com mais
entradas de import: exige reconstruir as vtables e o comportamento de
`ctype`/`collate`/`numpunct` (e possivelmente `codecvt`), além do carregamento
real de DLLs de app (`GetProcAddress` ainda devolve `null`).

### Notas de método

- `address_of!` só existe dentro de `implementation_address`; símbolos vão em
  `SYMBOLS` como string e a resolução no `match` da mesma função.
- Ordinais não têm nome; o `run.rs` agora tenta
  `NativeImports::resolve_ordinal` quando `function.name` é `None`.


---

## Atualização 2026-12-14 — CRT stdio

A implementação de `__stdio_common_*` adicionou nove handlers ao CRT C:
`__stdio_common_vfprintf`, `__stdio_common_vfprintf_s`,
`__stdio_common_vsnprintf_s`, `__stdio_common_vsnwprintf_s`,
`__stdio_common_vsprintf`, `__stdio_common_vsprintf_s`,
`__stdio_common_vsscanf`, `__stdio_common_vswprintf` e
`__stdio_common_vswprintf_s`. O alinhamento dos argumentos variádicos Win64
também foi corrigido; 110 testes do `win32-runtime` passaram na etapa anterior; os novos testes de `_beginthreadex` ainda precisam rodar localmente.

Auditoria estática do manifesto `analysis/imports/Minecraft.Windows.exe.imports.txt`
contra os handlers do `win32-runtime` na branch `win32/crt-implementation`:

| Estado | Imports |
|---|---:|
| Implementação direta | **323** |
| Scaffold genérico de `MSVCP140` (não conta como implementação real) | **141** |
| Stub de falha explícita | **548** |
| **Total** | **1012** |

No subconjunto CRT:
- `api-ms-win-crt-*`: **199/199** imports com handlers, incluindo `_beginthreadex`.
- `MallocRedirect.dll`: **18/18** implementados.
- `MSVCP140.dll`: 24 handlers mínimos, 141 scaffolds e 9 imports sem handler.
- `VCRUNTIME140*.dll`: 9 handlers compartilhados de memória/string e 16 imports
  ainda sem implementação.

Os nove `__stdio_common_*` têm cobertura inicial, não equivalência completa
com a UCRT (locale, todos os especificadores, scansets e casos-limite ainda
precisam de validação). Esta contagem é uma auditoria estática do manifesto e
do resolver, não uma medição de boot; os números históricos acima permanecem
como registros das execuções anteriores.


### `_beginthreadex` (CRT C)

O último import UCRT pendente foi ligado a uma implementação nativa em
`crt_threads.rs`. A criação usa `std::thread::Builder`, instala um TEB próprio
com GS base por thread e compartilha o PEB do processo. O retorno é um handle
interno reconhecido por `WaitForSingleObject`; o thread ID é escrito no
parâmetro de saída quando fornecido. `CREATE_SUSPENDED` é rejeitado
explicitamente até existir suporte a `ResumeThread`. O callback só é chamado
depois da instalação bem-sucedida do TEB.

---

## Atualização 2026-12-14 — núcleo do MSVCP140 (locale/RTTI, exceções, sync)

Rode em `--release` com o alvo real. O número de imports com implementação
direta subiu de **446 para 475** (`trap stubs: 537 (implemented: 475)`), e o
ponto de falha mudou de lugar.

```
trap stubs: 537 (implemented: 475, delay-load: 0)
[netherite] signal 11: rip=0x142424566 (image+0x2424566) rsp=... fault=0x0
```

### O que mudou

O muro anterior (`image+0xeec5b4b`, `fault=0x1`) era causado por
`?classic@locale@std@@SAAEBV12@XZ` servido pelo scaffold: ele devolvia o inteiro
`1`, o jogo tratava esse valor como `const locale&` e lia `locale::_Ptr` em
`0x1`. `?classic@locale` agora devolve um `std::locale` estático real (8 bytes,
`_Ptr` = `_Locimp` global) em `msvcpp_locale.rs`.

Além disso, nesta etapa:

- **`_Locimp` real por objeto**: vetor de facets de 64 slots zerados
  (`+0x10`), `_Nfacets` (`+0x18`), `_Cat` (`+0x20`), `_Global` (`+0x24`);
  `_Locimp_Addfac` cresce o vetor e preserva as entradas; `_New_Locimp`
  (os dois overloads) e `_Makeloc` criam objetos válidos.
- **`locale::facet` com vtable real**, com a ordem de slots dos headers
  oficiais (`stl/inc/xfacet`): slot 0 `~_Facet_base`, slot 1 `_Incref`,
  slot 2 `_Decref`. A ordem anterior (`_Incref`, `_Decref`, dtor) fazia o jogo
  chamar `_Decref` e receber lixo; `_Decref` agora devolve `this` quando a
  contagem chega a zero, como no MSVC.
- **`ctype<char>` de verdade**: layout `{ vtable, _Myrefs, _Ctypevec }`
  (`_Table` em `+0x18`, `_Delfl` em `+0x20`, `_LocaleName` em `+0x28`), tabela
  clássica de 256 máscaras da UCRT e os 8 virtuais `do_tolower`/`do_toupper`/
  `do_widen`/`do_narrow` (com as variantes de faixa).
- **`locale::id` e `_Id_cnt`**: os 6 `?id@…` e `?_Id_cnt…` são símbolos de
  **dados**; o IAT agora recebe o endereço de objetos graváveis de 8 bytes.
- **`exception_ptr` real** (8 funções) com contagem de referência, mais
  `_Syserror_map`, `_Winerror_map`, `_Lock_shared_ptr_spin_lock`,
  `_Unlock_shared_ptr_spin_lock`, `_Cnd_*_at_thread_exit` e os auxiliares PPL.
- **`_X*`/`?_Throw_Cpp_error`**: reportam a mensagem e chamam `terminate`
  (não existe unwind C++ ainda).

### Novo muro (`image+0x2424566`, `fault=0x0`)

```
1402424551: mov    (%rcx),%rax        ; rax = *X (vtable de X)
1402424554: mov    0x10(%rax),%rax    ; slot 2 de X
1402424558: call   *__guard_dispatch_icall_fptr
1402424561: test   %rax,%rax / je
1402424563: mov    (%rax),%rcx        ; rcx = *resultado
1402424566: mov    (%rcx),%r8         ; SIGSEGV fault=0
1402424569: ...  mov $1,%edx; call slot 0 do resultado
```

O padrão é `delete _Target->_Decref()` (`_Facet_guard`, `_Fac_node`): o
resultado da chamada virtual 2 tem o primeiro campo **nulo** e o jogo chama
`vtable[0](1)` nele. Ou seja, o objeto devolvido é um `std::locale` (ou facet)
cuja `_Ptr`/vtable não foi preenchida por um caminho que ainda não
reconstruímos — não é um import faltando. O próximo passo é identificar esse
objeto com o decompilador (Ghidra, `+0x2424566`), não adicionar mais handlers.

### Contagem por import do `MSVCP140`

Ver `analysis/reports/msvcp140-coverage.md` (gerado por
`scripts/msvcp140-coverage.py`): 51 implementados, 26 parciais, 95 no scaffold
genérico e 2 sem handler (`?cout`, `??_8?$basic_ostream…7B@`).

---

## Atualização 2026-12-14 — `basic_streambuf<char>` (27 imports)

O corpo base do `std::basic_streambuf<char, char_traits<char>>` foi
reconstruído em `msvcpp_streambuf.rs`, com o layout de `stl/inc/streambuf`:

| Offset | Campo |
|---|---|
| `+0x08` | `_Gfirst`, `+0x10` `_Pfirst` |
| `+0x18` | `_IGfirst`, `+0x20` `_IPfirst` |
| `+0x28` | `_Gnext`, `+0x30` `_Pnext` |
| `+0x38` | `_IGnext`, `+0x40` `_IPnext` |
| `+0x48` | `_Gcount`, `+0x4C` `_Pcount` |
| `+0x50` | `_IGcount`, `+0x58` `_IPcount` |
| `+0x60` | `_Plocale` (tamanho total `0x68`) |

Implementado: construtor (`_Plocale` + `_Init`), destrutor, `_Lock`/`_Unlock`,
`eback`/`gptr`/`egptr`/`pbase`/`pptr`/`epptr`, `setg`, `setp`, `sbumpc`,
`sgetc`, `snextc`, `sputc`, `xsgetn`, `xsputn`, `uflow`, `underflow`,
`overflow`, `pbackfail`, `showmanyc`, `sync`, `setbuf`, `imbue`, `seekoff` e
`seekpos` (ambos devolvem `pos_type(-1)`; escrevem `FPOS_SIZE` = 16 bytes, o
tamanho de `fpos<mbstate_t>` no ABI x64: 8 de `streamoff` mais 8 de
`mbstate_t`). O construtor não escreve vtable: a
classe derivada do jogo grava a dela.

Medição: `trap stubs: 537 (implemented: 475)` continua igual porque esses 27
símbolos já resolviam pelo scaffold — a mudança é de semântica, não de
contagem de slots. A contagem do scaffold genérico caiu de 95 para 67.

O boot segue parando em `image+0x2424566` (`fault=0x0`), antes de chegar em
qualquer operação de stream. Os testes do módulo cobrem layout/offsets,
`_Init`, as áreas de leitura e escrita, `sbumpc`/`sgetc`/`snextc`/`sputc`,
`xsgetn`/`xsputn` com EOF e buffer cheio, os virtuais base e `seek*`.

---

## Atualização 2026-12-14 — MSVCP140 completo (iostream, cout, locale, PPL)

O scaffold genérico (`MSVCP140_SCAFFOLD`) foi removido. Todo um dos 174
imports de `MSVCP140` tem handler próprio: 121 implementados e 53 com desvio
documentado. Fonte símbolo a símbolo:
`analysis/reports/msvcp140-coverage.md`, gerado por
`scripts/msvcp140-coverage.py` (o script falha se algum import ficar sem
classificação).

### Novidades verificáveis

- **Layout de `basic_ostream` medido no executável**, não suposto:
  `scripts/exe-ostream-refs.py` (parser PE próprio + varredura de `.text`)
  desmonta os usos do IAT e grava `analysis/reports/exe-ostream-refs.txt`.
  Resultado: vbptr em `+0x00`, vfptr em `+0x08`, vbtable `{0, 0x10}` e
  `basic_ios` em `+0x10` (`sizeof == 0x70`); `basic_istream` tem `_Chcount` em
  `+0x10`, `basic_ios` em `+0x18` e `sizeof == 0x78`. Todo acesso a
  `basic_ios` passa pelo vbtable, como o código original em `0x742370`,
  `0x3ff51c`, `0x300600` e `0x73d740`.
- **`basic_ostream`/`basic_istream` reais** (`msvcpp_iostream.rs`):
  construtor/destrutor, `put`, `write`, `flush`, `tellp`, `_Osfx`,
  `operator<<` para `short`, `unsigned short`, `int`, `unsigned`,
  `unsigned long`, `long long`, `unsigned long long`, `bool`, `float`,
  `double`, `basic_streambuf*` e manipulador, `setw`/`setprecision`,
  `_Ipfx`, `operator>>` para `int`/`unsigned`/`float`/`bool`, `read`,
  `readsome`, `seekg` (offset e posição) e `tellg`. As chamadas a
  `overflow`/`underflow`/`xsgetn`/`xsputn`/`seekoff`/`seekpos`/`sync` saem por
  dispatch virtual, para funcionar com streambufs derivados do jogo.
- **`std::cout`**: objeto real de 0x70 bytes com vbtable gravada e
  `basic_ios` inicializado (flags `skipws|dec`, precisão 6), escrevendo no
  descritor 1 por um `basic_streambuf` próprio cuja ordem de slots segue
  `stl/inc/streambuf` (0 dtor, 1 `_Lock`, 2 `_Unlock`, 3 `overflow`, …,
  14 `imbue`). Desvio: não é o `filebuf` da Microsoft, portanto não
  compartilha buffer com o `stdout` C.
- **Locale/tempo** (`msvcpp_locale.rs`, `msvcpp_time.rs`): `_Yarn<char>`,
  `codecvt` (referências e `_Cvtvec`), facets placeholder com vtable de 16
  slots cujos slots não implementados reportam e encerram, `time_get::get` e
  `time_put::put` com diretivas do locale C.
- **PPL** (`msvcpp.rs`): `_Lockit` reentrante de processo,
  `_Schedule_chore` recusa o trabalho com `ERROR_CALL_NOT_IMPLEMENTED`,
  `_Release_chore` é no-op e `_CallInContext` reporta e encerra.
- **`fpos<mbstate_t>`**: `FPOS_SIZE` passou de 20 para 16 bytes
  (`streamoff` + `mbstate_t`), usado por `seekoff`/`seekpos`/`tellg`/`seekg`.

### Execução real do alvo (debug, `--enter`)

```
trap stubs: 535 (implemented: 477, delay-load: 0)
TEB installed at 0x564be32da400 (gs base)
TLS installed: 11600 template bytes, 0 zero-fill, 2 callback(s)
[netherite] GetProcAddress(..., VirtualAlloc2FromApp): not implemented for app DLLs
[netherite] Windows App Runtime bootstrap is not implemented; continuing so the next blocker is observable
[netherite] LoadLibraryExW(xgameruntime.dll): app DLL not loaded yet
[netherite] signal 11: rip=0x55ec60df913b (image+0x55eb20df913b) rsp=... fault=0x0
```

Os 477 imports implementados incluem os 174 do `MSVCP140`. O ponto de falha
mudou: o `SIGSEGV` agora acontece com `rip` **fora** da imagem mapeada
(`rip - base` estoura), ou seja em código do próprio runner ou de uma
biblioteca do processo, não em `image+0x2424566` como na etapa anterior. Ainda
não foi decompilado: o relatório registra o fato medido, não uma causa. O jogo
não chega a abrir janela.

## Estado atual (2026-12-15, MSVCP140: 154 implementados / 20 parciais)

- `MSVCP140`: `scripts/msvcp140-coverage.py` reporta **174 imports: 154
  Implemented, 20 Partial, 0 Explicitly unsupported**. Os 20 parciais são 11
  helpers de exceção/unwind (`_X*`, `_Throw_Cpp_error`, `__ExceptionPtr*`), 6
  logs PPL sem provedor ETW (substituídos por ring buffer de trace), `_Getcoll`
  (collation ainda byte a byte), `_CallInContext` e `std::cout` (streambuf
  reconstruído, agora escrevendo/sincronizando no `stdout` C).
- Implementado neste ciclo: `_Lockit` por categoria; locale/facets reais
  (`numpunct`, `collate`, `codecvt` UTF-8/CP1252, `time_get`, `time_put`) com
  dados C/en/de/fr/es/pt, `_Getcvt`/`_Getcoll` preenchidos, `_Getcat`/`_Makeloc`
  criando todas as facets por categoria, `_Decref` e destrutores liberando
  facets; `time_get`/`time_put` com nomes do locale, prefixos, números de semana
  e diretivas compostas; `operator<<`/`operator>>` com grouping, ponto decimal,
  nomes de bool do locale, arredondamento half-away-from-zero e `ERANGE`;
  `std::cout` via `fwrite`/`fflush` no `stdout` C e flush no exit; PPL com pool
  real de threads, `_Schedule_chore`/`_Release_chore`, `_ReportUnobservedException`
  encerrando o processo e trace em ring buffer; `_ContextCallback` no modelo
  MTA de ponteiro único.
- Evidência de desmontagem usada para `_Threadpool_chore`: alocação de 0x28
  bytes, worker em `+0x08` chamado com o ponteiro do chore em RCX, callback
  interno em `+0x18` e contexto em `+0x20`; `_ContextCallback` em `+0x10`;
  `_CallInContext` em `0x1455067dc` (call sites `0x1455065de`/`0x1455062d0`).
- Testes: `cargo test -p win32-runtime --lib` com **203 testes passando**
  (inclui locale/facets, codecvt, time, iostream, locks, PPL pool/trace e
  término de exceção não observada em processo filho).
- Correção de ABI descoberta no boot: `FACET_VTBL` estava com os campos na
  ordem `{incref, decref, destroy}` em vez de `{destroy, incref, decref}`. O
  chamador em `0x142424563` usa `vtable[2]` (`_Decref`), recebia o retorno de
  `destroy` e dereferenciava lixo. Corrigida a ordem; o `SIGSEGV` em
  `image+0x2424563` (`fault=0xf`) desapareceu.
- Execução real (`cargo run -p netherite --bin netherite-run -- --game-dir
  ./Minecraft26.63GDK --enter`, log em `tmp/run-enter.log`): após
  `LoadLibraryExW(xgameruntime.dll): app DLL not loaded yet` o processo
  terminou com **status 0**, sem `SIGSEGV`/`UNIMPLEMENTED` e sem linha de
  sinal. Não houve janela nem boot gráfico; o fato medido é que o entry point
  retornou (ou chamou `exit`) em vez de cair no endereço anterior.
