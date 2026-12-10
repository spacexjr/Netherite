# Superfície GDK — evidência manual (Ghidra/REA)

> `analysis/reports/gdk-surface.md` é **gerado** por `netherite analyze --deep`
> e sobrescrito a cada execução. Este arquivo guarda as seções manuais de
> evidência, que não são regeneradas.

## Confirmação por Ghidra — strings definidas e RTTI (2026-12-09)

Fonte: análise completa do EXE (`analysis/reports/exe-overview.json`, Ghidra 12.1.4)
e buscas `rea search --kind strings` (`analysis/reports/exe-strings-*.json`).
Endereços são VA com image base `0x140000000`.

### Strings de runtime

| string | endereço |
|---|---|
| `XGameRuntimeInitialize must be called before making this call.` | `0x14f884bc8` |
| `xgameruntime.dll` | `0x14f890a00` |
| `XGameRuntime is outdated and does not support these initialization options.` | `0x14f898480` |
| `XGameRuntime is missing required dependencies, run GamingRepair.exe to resolve.` | `0x14f899380` |
| `Failed to submit callback to XTaskQueue!` | `0x14f83e784` |

### Nomes MSVC (RTTI/type info) com tipos GDK/Xbox

| símbolo mangled (endereço) | decodificação |
|---|---|
| `0x1523c5680` | `lambda` em `XalApiWrapper@Social::initialize(XalGsdkArgs*, XTaskQueueObject*)` |
| `0x1523c6180` | `lambda` em `XalApiWrapper@Social::userRegisterChangeEventHandler(XTaskQueueObject*, void*, void (*)(XUserLocalId, XUserChangeEvent), XalRegistrationToken*)` |
| `0x1523c7250` | `lambda` em `XblApiWrapper@Social::multiplayerManagerInitialize(char const*, XTaskQueueObject*)` |
| `0x1523c8be0` | `lambda` em `XblApiWrapper@Social::socialManagerAddLocalUser(XUser*, XblSocialManagerExtraDetailLevel, XTaskQueueObject*)` |

### Interpretação

- O EXE **contém código e tipos compilados** do runtime GDK/Xbox
  (`XGameRuntime`, `XTaskQueue`, `XUser`, `XStore`, `XalApiWrapper`, `XblApiWrapper`),
  não apenas strings de mensagem de erro de uma DLL externa.
- Os tipos `XTaskQueueObject`, `XUser`, `XUserLocalId`, `XTaskQueueObject`,
  `XalGsdkArgs`, `XalRegistrationToken`, `XblSocialManagerExtraDetailLevel`
  aparecem em assinaturas C++ mangled dentro do binário — evidência de
  **linkagem estática** (ou de um wrapper próprio compilado junto).
- Presença de string não prova chamada. A resolução de xrefs
  (`analysis/reports/exe-gdk-surface.tsv`, gerada por
  `scripts/ghidra/ExportGdkSurface.java`) é o próximo passo para mapear as
  funções que efetivamente usam esses símbolos.

## Xrefs de código (passada única, 2026-12-09)

Fonte: `scripts/ghidra/ExportGdkSurface.java` (pré-script `DisableAnalyzers.java`),
Ghidra 12.1.4, análise completa em ~17 min (1024 s). Arquivo bruto:
`analysis/reports/exe-gdk-surface.tsv` (374 linhas, 26 refs diretas).

| token | strings definidas | refs de código |
|---|---:|---:|
| `XGameRuntime` | 3 | 0 |
| `XTaskQueue` | 6 | 1 |
| `XUser` | 37 | 3 |
| `XStore` | 8 | 0 |
| `GameInput` | 18 | 5 |
| `Xbl` | 207 | 2 |
| `Xal` | 11 | 0 |
| `PlayFab` | 84 | 15 |

19 funções distintas referenciam strings GDK/Xbox diretamente; as mais
relevantes:

| função (VA) | token | string referenciada |
|---|---|---|
| `0x1454de630` | XTaskQueue | `Failed to submit callback to XTaskQueue!` |
| `0x140079f20` | XUser | string de `XUser` @ `0x14f83e3d1` |
| `0x14007a220` | XUser | string de `XUser` @ `0x14f83ed0a` |
| `0x14007a0a0` | XUser | string de `XUser` |
| `0x1429174d0` | Xbl | string de `Xbl` @ `0x14f592ded` |
| `0x14c019140` | Xbl | string de `Xbl` @ `0x14f5977eb` |
| `0x14007f2c0` | GameInput | 4 strings de `GameInput` |

Leitura:

- A mensagem `Failed to submit callback to XTaskQueue!` **é referenciada por
  código dentro do EXE** (`0x1454de630`) — não é apenas um literal órfão. Isso
  é compatível com uma implementação de `XTaskQueue` linkada estaticamente.
- As 3 mensagens de `XGameRuntime` têm **0 refs diretas**; podem vir de uma
  biblioteca estática sem uso nesse caminho, ou ser acessadas indiretamente.
  Não tratar como prova de chamada.
- `Xbl`/`Xal` são majoritariamente nomes RTTI/type descriptors; referências a
  eles passam por tabelas de dados (vftables/RTTI), não por instrução direta.
  Para mapear uso real é preciso seguir vftables/RTTI ou descompilar as funções
  candidatas.
