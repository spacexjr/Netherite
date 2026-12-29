<!-- Header -->
<div align="center">

  <img src="assets/netherite.png" alt="Netherite" width="144">

  # Netherite

  [Português (Brasil)](README.md) · [English](README.en.md)

  **Minecraft Bedrock nativo no Linux.**

  Portabilidade do **Minecraft 26.63 GDK** (Windows PE32+) para **ELF64 Linux**,
  preservando o jogo original — sem Wine ou Proton na execução final.

  <p>
    <img src="https://img.shields.io/badge/language-Rust-orange?logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/platform-Linux-5577aa?logo=linux&logoColor=white" alt="Linux">
    <img src="https://img.shields.io/badge/target-x86__64-777777" alt="x86-64">
    <img src="https://img.shields.io/badge/status-in%20development-yellow" alt="Em desenvolvimento">
  </p>

  [Visão geral](#-visão-geral) ·
  [Arquitetura](#-como-funciona) ·
  [Progresso](#-progresso) ·
  [Uso](#-uso) ·
  [Contribuir](#-contribuindo)

</div>

---

> [!IMPORTANT]
> **O projeto está em desenvolvimento.** O carregador mapeia o executável PE, executa o entry point e passa do antigo hang em `cnd_wait`. O spin loop em `FUN_14009b320` (RVA `0x9b320`) foi neutralizado (2026-12-23); o crash atual é em `0x1400a0c83` (`FUN_1400a0c60`, `*param_1 = *param_2` com `param_1` nulo). A camada gráfica, o runtime GDK e diversas APIs continuam em implementação.

## Visão geral

Netherite busca executar o **Minecraft Bedrock original** no Linux. A proposta não é recriar a engine, traduzir o jogo ou depender de uma camada de compatibilidade: é carregar o executável Windows original e fornecer implementações Linux para as APIs de que ele precisa.

**Princípios do projeto**
- **Fidelidade:** preservar código, algoritmos e comportamento do jogo original.
- **Execução nativa:** gerar um executável ELF64 para Linux, sem Wine/Proton na execução final.
- **Transparência:** toda API deve ter implementação comprovada ou falhar explicitamente — nunca retornar sucesso falso.
- **Instalação aditiva:** arquivos originais do Minecraft permanecem intocados; o Netherite adiciona e gerencia somente os próprios arquivos.

O contrato operacional está em [`AGENTS.md`](AGENTS.md). Leia-o antes de contribuir.

## Como funciona

O Netherite combina um carregador PE próprio com bibliotecas nativas que substituem, progressivamente, as APIs esperadas pelo jogo.

| Camada | Responsabilidade |
|---|---|
| **PE loader** | Mapear o executável, aplicar relocations, resolver imports e preparar TLS. |
| **Runtime GDK** | Expor interfaces e métodos Xbox/GDK por IID e vtable. |
| **APIs de compatibilidade** | Implementar as chamadas Win32, Xbox e demais dependências necessárias. |
| **Backend Linux** | Integrar gráficos, áudio, entrada e sistema de janelas. |

O objetivo final inclui Vulkan, PipeWire/PulseAudio/ALSA, evdev/gamepad e Wayland/X11. Esses subsistemas ainda não estão completos.

## Progresso

### Análise do alvo

<div align="center">

| Métrica | Resultado |
|:--|--:|
| Módulos analisados | **89** |
| Falhas de parsing | **0** |
| Funções importadas | **14.697** |
| Arestas de dependência | **1.301** |
| Imports não resolvidos | **180** |
| Procedimentos identificados no EXE | **1.051.502** |
| Strings identificadas no EXE | **95.365** |

</div>

- Alvo: 1 executável e 88 DLLs.
- Parser PE/COFF próprio: headers, seções, imports clássicos e delay-load, exports, TLS, `.pdata` e relocations.
- Ghidra 12.1.4 utilizado na engenharia reversa.
- Relatórios por binário, grafo de dependências, classificação A–F e hashes em [`analysis/`](analysis/).

### Crates do workspace

| Crate | Função |
|---|---|
| `pe-analyzer` | Parsing e análise de executáveis PE/COFF. |
| `pe-loader` | Image builder e preparação do PE em memória. |
| `dependency-analyzer` | Grafo e análise de dependências. |
| `api-database` | Catálogo de APIs com evidências. |
| `gdk-runtime` | Catálogo de IIDs e entrada `QueryApiImpl`. |
| `task-queue` | Fila de tarefas com worker thread. |
| `xbox-auth` | Autenticação Microsoft/Xbox e gerenciamento de contas. |
| `netherite` | CLI e integração do projeto. |

### Descoberta importante: a fronteira do GDK

O executável não implementa diretamente as APIs Xbox. Ele incorpora estaticamente o *loader shim* do GDK e carrega `xgameruntime.dll` em runtime, resolvendo seis símbolos:

| Símbolo | Papel |
|---|---|
| `QueryApiImpl` | Entrega interfaces por IID. |
| `InitializeApiImpl`, `Ex`, `Ex2` | Inicialização do runtime. |
| `XErrorReport` | Relatório oficial de erro. |
| `UninitializeApiImpl` | Finalização. |

A análise identificou 82 chamadas ao dispatcher dos thunks `Xbl*`. Isso indica que a unidade central da implementação é **IID + método de vtable**, e não simplesmente cada função encontrada no binário.

Evidências e detalhes: [relatório de decompilação GDK](analysis/reports/exe-gdk-decompilation.md).

## Instalação aditiva

O layout previsto coloca o ELF `netherite` e as bibliotecas do projeto dentro da pasta do jogo. **Nenhum arquivo original é substituído, editado ou removido.**

```text
<game folder>/
├── Minecraft.Windows.exe   # original — intocado
├── *.dll                   # originais — intocadas
├── netherite               # ELF64 do Netherite
├── libnetherite_*.so       # bibliotecas adicionadas pelo projeto
├── saves.json              # configuração opcional
├── account.json            # contas e credenciais, quando autenticado
└── ...
```

- O diretório do jogo é resolvido nesta ordem: `--game-dir` → `$NETHERITE_GAME_DIR` → diretório do executável → CWD → `./Minecraft26.63GDK`.
- Bibliotecas próprias são resolvidas via `$ORIGIN`.
- Atualizações e desinstalações devem alterar somente arquivos identificados como pertencentes ao Netherite.
- Arquivos desconhecidos e arquivos originais do Minecraft devem ser preservados.

Veja [ADR 0004 — Install layout](docs/adr/0004-install-layout.md).

## Uso

Os comandos abaixo executam as ferramentas disponíveis no workspace. O comando de lançamento ainda não inicia o jogo completamente.

```bash
# Diagnóstico e análise
cargo run -p netherite -- doctor
cargo run -p netherite -- analyze ./Minecraft26.63GDK
cargo run -p netherite -- analyze --deep ./Minecraft26.63GDK
cargo run -p netherite -- report

# Saves
cargo run -p netherite -- saves
cargo run -p netherite -- saves --init
cargo run -p netherite -- saves --create

# Autenticação
cargo run -p netherite -- login
cargo run -p netherite -- accounts
cargo run -p netherite -- accounts --current
cargo run -p netherite -- accounts --use <XUID>
cargo run -p netherite -- refresh
cargo run -p netherite -- session
cargo run -p netherite -- logout

# Configuração e versão
cargo run -p netherite -- config
cargo run -p netherite -- config validate
cargo run -p netherite -- version
cargo run -p netherite -- version set 1.0.0 --sync
cargo run -p netherite -- release

# Build e testes
cargo run -p netherite -- build
cargo run -p netherite -- test
```

Todos os comandos aceitam `--game-dir DIR`.

### Execução experimental do loader

```bash
cargo run -p netherite --bin netherite-run -- --game-dir ./Minecraft26.63GDK
cargo run -p netherite --bin netherite-run -- --game-dir ./Minecraft26.63GDK --enter
```

O `netherite-run` mapeia o PE, aplica relocations, prepara a IAT e as proteções por seção. Com `--enter`, prepara TEB/PEB, base de `gs`, TLS e callbacks TLS antes de chamar o entry point. Todos os 1.012 imports possuem handler (implementação real ou stub de falha explícita). O boot executa o entry point, passa do antigo hang em cnd_wait e chega a chamadas de XUser/slots 073B; o crash atual é em função libc (memset) chamada do PE.

## Saves

A configuração opcional fica em `GAME_DIR/saves.json`. Nada é criado sem solicitação explícita.

```bash
netherite saves
netherite saves --init
netherite saves --create
```

Os caminhos relativos são ancorados na pasta do arquivo de configuração; `~` expande para `$HOME`. Consulte [ADR 0005 — Saves config](docs/adr/0005-saves-config.md).

## Configuração do projeto

A configuração centralizada fica em `Netherite.toml` (raiz do repositório). Consulte [docs/configuration.md](docs/configuration.md) para todos os campos, overrides por ambiente (`NETHERITE_VER`, `CLIENT_ID`, `TENANT_ID`, `BUILD_PROFILE`, `GDK_DIR`, etc.) e comandos de versão/release.

## Autenticação Microsoft / Xbox

A autenticação é integrada ao CLI Rust. O fluxo implementado é:

```text
Microsoft Device Code
        ↓
   Xbox Live token
        ↓
       XSTS
        ↓
   Xbox profile
        ↓
 Minecraft Services
        ↓
  Entitlements + perfil
```

```bash
netherite login
netherite accounts
netherite accounts --current
netherite accounts --use <XUID>
netherite refresh
netherite session
netherite logout
```

- Contas e tokens ficam em `GAME_DIR/account.json`.
- O registro suporta múltiplas contas e seleção por XUID.
- A escrita é atômica; em Unix, diretório e arquivo de credenciais usam permissões restritivas.
- `logout` remove a conta ativa localmente; não revoga tokens remotamente.
- O script legado `loginxbox.sh` foi removido. O CLI Rust é a interface de autenticação.

**Limitações:** browser/PKCE não está implementado. A integração das APIs XUser/Xbl com o jogo, conquistas, multiplayer e sessões ainda depende do runtime GDK. O login real foi validado com Client ID próprio do Netherite (perfil Xbox, XUID, perfil Minecraft e entitlements obtidos); a integração com as APIs XUser/Xbl do jogo continua como validação separada.

Detalhes: [validação da autenticação](docs/auth-validation.md) · [ADR 0007 — Microsoft auth em Rust](docs/adr/0007-microsoft-auth-rust.md).

## Roadmap

| Marco | Objetivo | Situação |
|---|---|---|
| **A** | Loader PE, entry point, TEB/PEB, TLS e tracer de imports. | Em andamento — 26 imports reais; bloqueio atual em `LoadLibraryA`. |
| **B** | Runtime GDK, ABI e vtables por IID; integração da task queue. | Pendente. |
| **C** | Primeiro frame: janela e renderização D3D11/12 → Vulkan. | Pendente. |
| **D** | Catálogo de APIs e análise de dependências com evidências. | Ferramental disponível; evolução contínua. |

A lista completa e priorizada está em [`MISSING.md`](MISSING.md). Veja também [ADR 0003 — Port strategy](docs/adr/0003-port-strategy.md).

## Limitações conhecidas

- O boot completo do jogo ainda não foi alcançado.
- A camada gráfica Vulkan tem bootstrap funcional (janela X11/Wayland, swapchain, present, clear color) e mapeamentos D3D->Vulkan, mas shaders/pipelines/memória ainda faltam; áudio tem parser WAV, mixer e saída via PipeWire/PulseAudio/ALSA (play_file/play_pcm) verificada em runtime; entrada e ELF final de distribuição ainda não estão prontos.
- `gdk-runtime` expõe `QueryApiImpl` e entrega vtables para 9 interfaces (XUser, a oculta, Xbl, XStore, XPackage, IXSystemImpl5, B884 e 7 genéricas); slots não implementados retornam `E_NOTIMPL`. IIDs desconhecidos retornam `REGDB_E_CLASSNOTREG`.
- `task-queue` possui fila, worker thread e dispatch ports (`create_dispatch_port`, `submit_to_port`, `dispatch_port`); a integração com XTaskQueueDispatch do jogo segue pendente.
- O PDB de `libHttpClient.GDK` não está disponível, limitando nomes e tipos.
- A versão do jogo deverá ser validada durante o boot; versões desconhecidas devem falhar explicitamente.

Acompanhe [`docs/limitations.md`](docs/limitations.md) para os detalhes técnicos.

## Estrutura do repositório

```text
crates/               workspace Rust
analysis/             relatórios, hashes e evidências
docs/                 arquitetura, ADRs e limitações
scripts/              automação e ferramentas de análise
runtime/              bibliotecas e módulos nativos
native/               componentes C/C++ para ABI, quando necessários
Minecraft26.63GDK/    alvo original — arquivos preservados
```

## Contribuindo

Contribuições são bem-vindas, especialmente em engenharia reversa, ABI, loader PE, runtime GDK e APIs Linux.

1. Leia [`AGENTS.md`](AGENTS.md) antes de alterar o projeto.
2. Consulte [`MISSING.md`](MISSING.md) e [`docs/limitations.md`](docs/limitations.md) para entender o estado real.
3. Inclua evidências e testes para cada implementação.
4. Não introduza stubs que retornem sucesso sem executar a operação correspondente.
5. Preserve os arquivos originais do Minecraft.

Discussões e coordenação: [Discord](https://discord.gg/jvMcEehyE).

## Licença e aspectos legais

Nenhum asset ou binário proprietário do Minecraft é redistribuído. O projeto não busca contornar DRM, anticheat ou mecanismos de licenciamento. A autenticação utiliza os fluxos oficiais Microsoft/Xbox.

---

<div align="center">

  **Netherite** · Engenharia reversa, portabilidade e Linux nativo.

  <sub>Projeto independente e não afiliado à Mojang ou Microsoft.</sub>

</div>
