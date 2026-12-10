# EXE — descompilação das funções candidatas GDK

Data: 2026-12-09
Alvo: `Minecraft26.63GDK/Minecraft.Windows.exe`
SHA-256: `882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8`
Ferramenta: Ghidra 12.1.4 headless (`analyzeHeadless`), heap 8G, 19 analisadores caros desabilitados (`scripts/ghidra/DisableAnalyzers.java`).

Saída bruta: `analysis/reports/exe-gdk-candidates.c` (12.692 linhas, 416 KB).
Seleção das funções: `analysis/reports/exe-gdk-surface.tsv` (xrefs de strings GDK) + entry point + callbacks TLS.
Script: `scripts/ghidra/DecompileAt.java`.

> Pseudocódigo do descompilador é **reconstrução**, não código-fonte original. Nomes `FUN_*`/`DAT_*` são gerados pelo Ghidra; não há PDB.

## 1. Cobertura

22 alvos solicitados; 21 descompilados, 1 não resolvido:

- 19 funções com referência direta a strings GDK/Xbox;
- `tls_callback_0` @ `0x14e94b890` e `tls_callback_1` @ `0x14e943700`;
- entry point `0x140eea6340`: **não** foi resolvido como função (o endereço não está coberto por função definida nessa análise).

## 2. Resultado por função

| função (VA) | token | papel observado |
|---|---|---|
| `0x1454de630` | XTaskQueue | submissão de callback; monta `"Failed to submit callback to XTaskQueue!"` e lança exceção |
| `0x140079f20` | XUser | erro `"Failed to retrieve XUserHandle ..."` |
| `0x14007a0a0` | XUser | erro `"Call for XUserAddAsync either must ..."` |
| `0x14007a220` | XUser | erro `"Failed to duplicate XUserHandle ..."` |
| `0x1429174d0` | Xbl | UI/lógica de jogo com chaves `thirdPartyConsole_notsignedin_*`, `networkWorld_no_xbl_label` |
| `0x14c019140` | Xbl | UI/lógica de jogo (`isPrimaryUserReady_*`, `vanilla_menus_preStartFlow_*`) |
| `0x14007f2c0` | GameInput | 4 strings de `GameInput` |
| demais 12 | PlayFab/GameInput | formatação/comparação de strings inline (`MOVUPS` de literais de 16 bytes) |

## 3. Evidência-chave: `0x1454de630`

Trecho reconstruído (resumido, sem alterar semântica):

```c
iVar3 = FUN_14e9360c8(*plVar16, 0, puVar5, FUN_145500330);
if (iVar3 < 0) {
  pcVar9 = (*PTR__guard_dispatch_icall)(PTR_DAT_15233e1a8, 0x30);   /* aloca 0x30 */
  if (pcVar9 == 0) FUN_1409bc760(0x30);
  /* copia "Failed to submit callback to XTaskQueue!" para o buffer */
  ...
}
```

- Chama um helper interno (`FUN_14e9360c8`) com um callback (`FUN_145500330`) e trata falha.
- Em caso de erro, **constrói e lança** a mensagem `Failed to submit callback to XTaskQueue!`.
- Esse é o padrão de uma implementação de submit de `XTaskQueue` embutida no executável, não de um import de DLL.

Mensagens de `XUser` (`Failed to retrieve XUserHandle`, `Call for XUserAddAsync either must`, `Failed to duplicate XUserHandle`) seguem o mesmo padrão: validação + exceção dentro do binário.

## 4. Callbacks TLS

- `tls_callback_0` (`0x14e94b890`): no evento `param_2 == 2` (thread detach), percorre a tabela `0x14f9a4358..0x14f9a43c8` chamando ponteiros não nulos. É limpeza por thread, não inicialização GDK.
- `tls_callback_1` (`0x14e943700`): eventos 0/3, manipula estado TLS por índice.
- Nenhum dos dois chama `XGameRuntimeInitialize` diretamente. A inicialização do GDK, se estática, deve ocorrer no entry point ou em função de bootstrap ainda não resolvida (`0x140eea6340`).

## 5. Conclusões

1. **Confirmado:** o EXE contém implementação (não apenas mensagens) de partes do runtime GDK — `XTaskQueue` (submit + erro) e `XUser` (handles + erros) — compiladas estaticamente.
2. **Confirmado:** jogo e GDK estão no mesmo binário; não existe DLL separada para `XTaskQueue`/`XUser`.
3. **Não confirmado:** caminho de inicialização (`XGameRuntimeInitialize`). As 3 strings de `XGameRuntime` têm 0 refs diretas; precisam de análise do entry point.
4. Consequência para o port: substituir DLL não resolve. A estratégia precisa interceptar/substituir **símbolos internos** (por endereço/assinatura) ou redirecionar chamadas no binário recompilado.

## 6. Limitações

- Sem PDB: assinaturas e tipos são inferidos; nomes `FUN_*` permanecem.
- Entry point não resolvido nesta passada.
- As 207 strings `Xbl` / 11 `Xal` são majoritariamente RTTI/type descriptors; o uso real passa por vftables e não foi seguido nesta etapa.

## 7. Refs determinísticas por RIP-relativo (independente do Ghidra)

O export por xrefs do Ghidra deu **0 refs** para as 3 mensagens de
`XGameRuntime`. A causa foi identificada: as funções que as referenciam não
foram descobertas como funções naquela passada (só são alcançáveis por chamadas
indiretas), então o Ghidra não desmontou esses bytes e não criou referências.

Uma varredura determinística de instruções `REX.W 8B/8D [RIP+disp32]`
(`scripts/find-rip-refs.py`) encontrou os call sites reais:

| instrução (VA) | string alvo | função contenedora (`.pdata`) |
|---|---|---|
| `0x14e93660a` | `XGameRuntime is missing required dependencies…` (`0x14f899380`) | `0x14e9365ac` (126 B) |
| `0x14e939008` | `XGameRuntimeInitialize must be called before making this call.` (`0x14f884bc8`) | `0x14e938e54` (780 B) |
| `0x14e939048` | `XGameRuntime is outdated and does not support these initialization options.` (`0x14f898480`) | `0x14e938e54` |
| `0x14e939116` | idem anterior | `0x14e938e54` |

Leitura:

- `0x14e938e54` valida estado/versão do `XGameRuntime` **dentro do EXE** e
  lança as mensagens de erro oficiais. É código do runtime GDK compilado junto,
  não um import.
- `0x14e9365ac` trata o caso de dependências ausentes (`GamingRepair.exe`).
- Essas funções ficam no mesmo cluster (`0x14e93xxxx`) de
  `FUN_14e9360c8`, chamada pelo submit de `XTaskQueue` (`0x1454de630`).

Conclusão reforçada: `XGameRuntime`, `XTaskQueue` e `XUser` têm implementação
estática no executável. O próximo passo é descompilar `0x14e938e54`,
`0x14e9365ac` e `0x14e9360c8` para documentar assinaturas e estados.

## 8. Inicialização e carregamento de `xgameruntime.dll`

Fonte: `analysis/reports/exe-startup.c`, `analysis/reports/exe-gdk-surface2.tsv`.

### Entry point

O descompilador confirma o stub (18 B) e mostra que a execução segue para o
startup CRT: `__security_init_cookie` (`0xeea6354`), inicialização de CRT,
`_exit` no fim. O wrapper candidato a `main`/`WinMain` recebe
`&IMAGE_DOS_HEADER_140000000` e está em `0x140074fd0` (532 B) — a confirmar.

### `xgameruntime.dll` é carregada por nome

A string `xgameruntime.dll` (VA `0x14f890a00`, definida como ASCII e UTF-16) é
referenciada por **duas funções**, via ponteiro em `0x15230a008`:

| função | instrução | leitura |
|---|---|---|
| `0x14e938cf4` | `MOV R8, [0x15230a008]` | carrega o ponteiro do nome em R8 (3º argumento em Win64) |
| `0x14e938dc0` | `MOV RCX, [0x15230a008]` | carrega o ponteiro do nome em RCX (1º argumento em Win64) |

> O uso exato (LoadLibrary/GetModuleHandle ou outra API) será confirmado pela
> descompilação dessas duas funções; por ora é indício de resolução por nome.

Ambas estão no mesmo cluster `0x14e938xxx` que valida `XGameRuntimeInitialize`
e versão (`0x14e938e54`). Isso indica que o binário **resolve `xgameruntime.dll`
por nome em runtime** (padrão `LoadLibrary`/`GetModuleHandle`) além de conter
código estático de `XTaskQueue`/`XUser`.

### Consequência para o port

Há dois caminhos a cobrir:

1. **símbolos estáticos** — `XTaskQueue`/`XUser`/checagens de `XGameRuntime`
   dentro do EXE (endereço→assinatura);
2. **carregamento nominal de `xgameruntime.dll`** — deve ser resolvido para o
   runtime Linux do Netherite (ou para uma implementação compatível), nunca
   para o binário Windows.

Funções a descompilar para fechar o mapa: `0x14e938e54`, `0x14e938cf4`,
`0x14e938dc0`, `0x14e9365ac`, `0x14e9360c8`, `0x140074fd0`, `0x14eea61cc`.

## 9. XGameRuntime: loader shim estático + `xgameruntime.dll` em runtime

Fonte: `analysis/reports/exe-runtime-cluster.c` (descompilação) e
`scripts/iat-map.py` (resolução de thunks IAT→import). Endereços de import
conferidos um a um.

### 9.1 `XGameRuntimeInitialize` estático = `0x14e938e54`

Assinatura recuperada (Win64):

```c
HRESULT FUN_14e938e54(uint64_t flags, void *options);
```

Comportamento, na ordem:

1. `AcquireSRWLockExclusive(0x152876700)` — serializa toda a inicialização.
2. Chama `FUN_14e938dc0()` (loader, §9.2) se o módulo ainda não foi carregado.
3. Resolve por `GetProcAddress` exatamente **6** exports de `xgameruntime.dll`:

   | global | export |
   |---|---|
   | `0x152876730` | `QueryApiImpl` |
   | `0x152876738` | `InitializeApiImpl` |
   | `0x152876740` | `InitializeApiImplEx` |
   | `0x152876748` | `InitializeApiImplEx2` |
   | `0x152876750` | `XErrorReport` |
   | `0x152876758` | `UninitializeApiImpl` |

4. Valida o conjunto; se faltar algo retorna `0x89240101`
   (`~0x76dbfeff`).
5. Escolhe o inicializador mais novo disponível e chama com versões fixas:

   | função | argumentos observados |
   |---|---|
   | `InitializeApiImpl` | `(0x6336, 0x2712)` |
   | `InitializeApiImplEx` | `(0x633600002712, 0x65f400001ea9, flags\|2)` |
   | `InitializeApiImplEx2` | `(0x633600002712, 0x65f400001ea9, flags\|2, options)` |

6. Erros oficiais (strings já documentadas na §7) e estado em
   `0x152876708`/`0x152876709`.

Leitura: `flags` bit 0 = "caller exige runtime já inicializado" (usado pelo
dispatcher). O par `(0x6336,0x2712)` / `(0x65f400001ea9)` é a tupla
versão/build esperada do runtime; fica registrada para a implementação Linux.

### 9.2 Loader `0x14e938dc0` — `LoadLibraryExW("xgameruntime.dll")`

```c
HMODULE loader(void) {
    if (module) return module;
    ...
    flags = (local_copy_ok ? 0xa00 /* USER_DIRS|DLL_LOAD_DIR */
                           : 0x800 /* USER_DIRS */);
    module = LoadLibraryExW(L"xgameruntime.dll", 0, flags);
    return module ? S_OK : 0x89240101;
}
```

`FUN_14e938cf4` decide `local_copy_ok`: `GetModuleFileNameW` do processo,
substitui o nome do arquivo por `xgameruntime.dll` (`wcsrchr` + `wcscat_s`) e
testa com `GetFileAttributesW`. Ou seja, o EXE **prefere uma cópia local da
DLL ao lado do executável** e cai para a busca padrão do sistema se não houver.

### 9.3 Dispatcher `0x14e9365ac` — `QueryApiImpl` com lazy init

```c
HRESULT FUN_14e9365ac(GUID *iid, GUID *iid2, void **out) {
    if (!runtime_initialized) {
        HRESULT hr = XGameRuntimeInitialize(1);
        if (FAILED(hr)) return hr;
    }
    hr = QueryApiImpl(iid, iid2, out);
    if (hr == 0x80040154 /* REGDB_E_CLASSNOTREG */) {
        XErrorReport(0x89240107, "XGameRuntime is missing required dependencies, ...");
        return 0x89240107;
    }
    return hr;
}
```

`FUN_14e9360c8` mostra o padrão de uso: `QueryApiImpl(&IID, &IID, &iface)`,
chama `iface->vtbl[0x90/8]` com 4 argumentos e depois `vtbl[0x10/8]`
(`Release`). **É o mesmo modelo COM-like do GDK** (vtable por interface).

IID observado na chamada de `FUN_14e9360c8`:
`073B7DCB-1FCF-4030-94BE-E3C9EB623428` (`.rdata` VA `0x14eec80d0`).

### 9.4 Isto é o conteúdo de `Microsoft.Xbox.Services.C.Thunks.dll`

O mesmo bloco de strings (`QueryApiImpl`, `InitializeApiImpl`,
`InitializeApiImplEx`, `InitializeApiImplEx2`, `XErrorReport`,
`UninitializeApiImpl`, as 3 mensagens de `XGameRuntime`) aparece em
`Microsoft.Xbox.Services.C.Thunks.dll` (offset `0x166e70`) — e o mesmo GUID
`073B7DCB-…` está nessa DLL em `0x167050`. Também aparecem em
`PlayFabMultiplayerGDK.dll`, `libHttpClient.GDK.dll`, `libHttpClient.dll`.

Conclusão: o EXE **linka estaticamente o "loader shim" do GDK** que cada
biblioteca cliente GDK embarca. Ele não implementa as APIs Xbl: ele as
encaminha para `xgameruntime.dll` via `QueryApiImpl`.

### 9.5 Número de chamadas (varredura determinística `E8 rel32`)

`scripts/find-callers.py`:

- `0x14e9365ac` (dispatcher): **82 chamadas diretas**, quase todas no cluster
  `0x14e935xxx–0x14e938xxx` (os thunks `Xbl*`).
- `0x14e938e54` (`XGameRuntimeInitialize`): **1 chamada**, de dentro do próprio
  dispatcher (`0x14e9365d2`). O jogo nunca inicializa o runtime diretamente:
  a inicialização é preguiçosa, na primeira chamada Xbl.

### 9.6 Consequência para o port (corrige a ADR 0002)

A fronteira real não é "1.051.502 funções do EXE". É:

1. um **loader shim** com 6 símbolos exportados (`QueryApiImpl`,
   `InitializeApiImpl`, `InitializeApiImplEx`, `InitializeApiImplEx2`,
   `XErrorReport`, `UninitializeApiImpl`), carregado de `xgameruntime.dll`;
2. **interfaces COM-like** entregues por `QueryApiImpl`, identificadas por IID,
   com métodos em offsets de vtable fixos;
3. ~82 thunks `Xbl*` já presentes no EXE, que só empacotam argumentos.

Portanto o `crates/gdk-runtime` deve implementar **`xgameruntime` do lado
Linux** (os 6 exports + as interfaces), e não substituir 1M de funções. A ADR
0002 continua válida no ponto "não trocar a DLL do jogo", mas a unidade de
porta passa a ser **IID + método de vtable**, não endereço de função isolado.

Próximo passo registrado: exportar a tabela `thunk → IID → slot de vtable`
(`scripts/ghidra/ExportXblThunks.java` → `analysis/reports/exe-xbl-thunks.tsv`).
