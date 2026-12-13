# Netherite

<p align="center">
  <img src="assets/netherite.png" alt="Netherite" width="160">
</p>

Portabilidade nativa do **Minecraft 26.63 GDK** (Windows PE32+) para **ELF64 Linux**, sem Wine/Proton — como se o jogo fosse Linux desde o início.

> **Objetivo:** portar o jogo original — preservando código, algoritmos e comportamento — e não reescrevê-lo.

O contrato operacional completo está em [`AGENTS.md`](AGENTS.md). Leia antes de contribuir.

## Como o port funciona

O jogo não é reescrito nem traduzido: o ELF do Netherite carrega o PE original em memória e executa o código x86-64 do jogo nativamente, fornecendo por baixo as APIs que ele espera.

1. **Loader PE** próprio: mapeia `Minecraft.Windows.exe`, aplica relocations, roda callbacks TLS e salta para o código original.
2. **APIs reimplementadas** em `libnetherite_*.so`, com evidência em `analysis/` — ou falha explícita, nunca stub silencioso.
3. **Subsistemas nativos**: Vulkan, PipeWire/PulseAudio/ALSA, evdev/gamepad, Wayland/X11.

Nenhuma biblioteca ou processo do Windows participa da execução. Wine/Proton aparecem apenas como ferramenta externa de comparação durante a análise.

## Estado atual

### Ferramental (Fases 1–3)

- Workspace Rust sem dependências externas: `pe-analyzer`, `dependency-analyzer`, `netherite` (CLI).
- Parser PE/COFF próprio: headers, seções, imports clássicos e delay-load (com **slot IAT** por função), exports, TLS, `.pdata` e **relocations reais** (blocos e entradas).
- Varredura do alvo: **89 módulos** (1 EXE + 88 DLLs), **0 falhas de parse**, **14.697 funções importadas**, **1.301 arestas** de dependência, **180 imports não resolvidos**.
- Relatórios por binário, grafo, classificação A–F e hashes em `analysis/`.
- **Crates adicionais**: `api-database` (catálogo de APIs com evidência), `task-queue` (fila com worker thread), `xbox-auth` (OAuth Microsoft, Xbox Live, XSTS, Minecraft Services, refresh e registry multi-conta), `gdk-runtime` (IIDs + export `QueryApiImpl`), `pe-loader` (image builder).

### Engenharia reversa (Fase 2)

- Ghidra 12.1.4: **1.051.502 procedimentos** e **95.365 strings** no EXE (19 analisadores desabilitados, ~17 min, 8 GB).
- `.pdata`: 991.818 funções no EXE (1.286.793 no total).
- Scripts determinísticos, independentes do Ghidra, para refs e chamadas: `scripts/find-rip-refs.py`, `scripts/find-callers.py`, `scripts/iat-map.py`.

### A descoberta central: a fronteira do GDK

O EXE **não implementa** as APIs Xbox. Ele linka estaticamente o *loader shim* que toda biblioteca GDK embarca e, em runtime, carrega `xgameruntime.dll` resolvendo apenas **6 símbolos**:

| símbolo | papel |
|---|---|
| `QueryApiImpl` | entrega interfaces COM-like por IID |
| `InitializeApiImpl` / `Ex` / `Ex2` | inicialização do runtime |
| `XErrorReport` | relatório de erro oficial |
| `UninitializeApiImpl` | finalização |

Consequências já documentadas:

- `XGameRuntimeInitialize` estático em `0x14e938e54`; loader em `0x14e938dc0`; dispatcher em `0x14e9365ac`.
- **82 chamadas** ao dispatcher (os thunks `Xbl*`); a inicialização do runtime é preguiçosa (1 chamada).
- O mesmo bloco de strings + GUID `073B7DCB-1FCF-4030-94BE-E3C9EB623428` aparece em `Microsoft.Xbox.Services.C.Thunks.dll`, `PlayFabMultiplayerGDK.dll` e `libHttpClient*.dll`.
- `WinMain` = `0x140074fd0` (`CoInitializeEx` + `MddBootstrapInitialize2` 1.8).

A unidade de porta passa a ser **IID + método de vtable**, não "1 milhão de funções". Evidência: [`analysis/reports/exe-gdk-decompilation.md`](analysis/reports/exe-gdk-decompilation.md).

## Instalação (layout final)

O artefato é um ELF chamado `netherite`, colocado **dentro** da pasta do jogo. A instalação é **puramente aditiva**: nada do jogo é modificado.

```text
<game folder>/
├── Minecraft.Windows.exe   # original, intocado
├── netherite               # ELF64 do port
├── saves.json              # configuração de saves (opcional)
├── account.json            # contas e credenciais do Netherite (quando autenticado)
├── *.dll                   # DLLs originais, intocadas
├── libnetherite_*.so       # bibliotecas do port (adicionadas)
└── ...                     # demais arquivos originais, intocados
```

- O binário descobre a pasta do jogo pelo próprio caminho. Precedência: `--game-dir` → `$NETHERITE_GAME_DIR` → diretório do executável → CWD → `./Minecraft26.63GDK` (checkout).
- `libnetherite_*.so` são resolvidas por `$ORIGIN` — sem `patchelf`, sem `LD_LIBRARY_PATH`.
- Atualizar o Minecraft é independente: o pacote é substituído e o `netherite` continua válido.

Ver [`docs/adr/0004-install-layout.md`](docs/adr/0004-install-layout.md).

## Saves

A configuração fica em **`GAME_DIR/saves.json`** (opcional; nada é criado sem pedido). Caminhos relativos são ancorados na pasta do config, `~` expande para `$HOME`, e chaves/tipos inválidos são erro explícito.

```json
{
  "version": 1,
  "paths": {
    "worlds": "~/.local/share/netherite/worlds",
    "behavior_packs": "~/.local/share/netherite/behavior_packs",
    "resource_packs": "~/.local/share/netherite/resource_packs",
    "config": "~/.local/share/netherite/config",
    "screenshots": "~/.local/share/netherite/screenshots",
    "logs": "~/.local/share/netherite/logs"
  },
  "options": {
    "preserve_original": true,
    "create_missing_directories": false,
    "backup_before_migration": true
  }
}
```

```bash
netherite saves              # mostra o config resolvido e o estado de cada diretório
netherite saves --init       # cria GAME_DIR/saves.json (nunca sobrescreve)
netherite saves --create     # cria os diretórios, se a opção permitir
```

Ver [`docs/adr/0005-saves-config.md`](docs/adr/0005-saves-config.md).

## Uso

```bash
cargo run -p netherite -- doctor                 # toolchain + pasta do jogo + saves + libs
cargo run -p netherite -- analyze ./Minecraft26.63GDK
cargo run -p netherite -- analyze --deep ./Minecraft26.63GDK
cargo run -p netherite -- report
cargo run -p netherite -- saves [--init] [--create]
cargo run -p netherite -- login
cargo run -p netherite -- accounts
cargo run -p netherite -- accounts --current
cargo run -p netherite -- logout
cargo run -p netherite -- refresh
cargo run -p netherite -- session
cargo run -p netherite -- accounts --use <XUID>
cargo run -p netherite -- build
cargo run -p netherite -- test
cargo run -p netherite -- launch                 # indisponível até a Fase 6
cargo run -p netherite --bin netherite-run -- --game-dir ./Minecraft26.63GDK
cargo run -p netherite --bin netherite-run -- --game-dir ./Minecraft26.63GDK --enter
```

`netherite-run` mapeia o PE original (relocações, IAT e proteções por seção) e
patcha os 1012 imports: 26 com implementação real e 986 com stubs de falha
explícita. Com `--enter` ele instala TEB/PEB, `gs` base, TLS e os callbacks TLS
e chama o entry point `0x14eea6340`. Nenhum import devolve sucesso falso: o
primeiro símbolo sem implementação (hoje `LoadLibraryA`) imprime
`UNIMPLEMENTED import <lib>!<sym>` e aborta.

Todos os comandos aceitam `--game-dir DIR`.

## Estrutura

```text
Minecraft26.63GDK/   arquivos originais imutáveis; adições controladas do Netherite permitidas
crates/              workspace Rust (pe-analyzer, pe-loader, dependency-analyzer, gdk-runtime,
                     task-queue, api-database, xbox-auth, netherite)
analysis/            relatórios, imports/exports, funções, hashes, evidências
docs/                arquitetura, ADRs, limitações
scripts/             automação (hash do alvo, Ghidra, varreduras determinísticas)
runtime/             libs .so, módulos, config (fases seguintes)
native/              C/C++ para ABI (quando inevitável)
dist/netherite       ELF64 final (fase 6) + dist/libnetherite_*.so
```

## Análise e hashes

```bash
./scripts/hash-target.sh
```

Os hashes do alvo ficam em `analysis/hashes/`. O diretório `Minecraft26.63GDK/` nunca é modificado.

## Marcos

| marco | entrega | critério de pronto |
|---|---|---|
| A | loader PE + tracer de imports | entry point `0x14eea6340`, TEB/PEB e callbacks TLS executam em processo Linux e as primeiras chamadas Win32 aparecem em log — **parcial**: 26 imports reais, próximo bloqueio `LoadLibraryA` |
| B | `gdk-runtime` + `task-queue` | `QueryApiImpl` com ABI recuperada; vtables por IID registradas e testes ABI passam |
| C | primeiro frame | janela + primeiro frame com D3D11/12 → Vulkan no subconjunto chamado no boot |
| D | análise: `api-database`, `dependency-analyzer` | catálogo de APIs com evidência e estados por classe |

Ver [`docs/adr/0003-port-strategy.md`](docs/adr/0003-port-strategy.md).

## Autenticação Microsoft / Xbox

O aplicativo público padrão usa o Client ID `8702ad77-3ea5-473d-89b3-32c87434f38a`, sem client secret. O Directory/Tenant ID do registro é `60a74a78-9e2a-4551-a59f-b1f32f82e98d`; ele não é uma authority. A authority padrão para contas pessoais é `consumers`; para aceitar outros tipos de conta, personalize sem recompilar por `NETHERITE_XBOX_AUTHORITY` (por exemplo `common` ou `organizations`). O Client ID pode ser substituído por `NETHERITE_XBOX_CLIENT_ID` ou `XBOX_CLIENT_ID`. O registro precisa permitir public client flows e a permissão delegada `XboxLive.signin`, `XboxLive.offline_access` e o escopo OAuth `offline_access` para refresh token.

```bash
netherite login
netherite accounts
netherite accounts --current
netherite accounts --use <XUID>
netherite refresh
netherite session
netherite logout
```

As contas e tokens permanecem em `GAME_DIR/account.json`. O formato mantém os campos legados da conta ativa na raiz e acrescenta `accounts` e `active_xuid` para múltiplas contas. Além dos campos legados, o registro guarda autoridade OAuth, expiração Unix, expiração XSTS, token Minecraft, expiração Minecraft, entitlements e perfil Minecraft. A escrita é atômica (`fsync` + rename); em Unix, o diretório que contém as credenciais é restringido a 0700 e o arquivo a 0600.

`login` executa Microsoft Device Code → Xbox Live user token → XSTS → perfil Xbox → Minecraft Services → entitlements → perfil Minecraft. A autenticação Minecraft usa o **token XSTS** no `identityToken`; o token Xbox user não é intercambiável com ele. Uma resposta de entitlements vazia é tratada como ausência de licença, e a conta não é registrada como sessão Minecraft válida.

`refresh` renova o token Microsoft (mantendo o refresh token anterior se o servidor não devolver rotação) e reconstrói toda a cadeia Xbox/XSTS/Minecraft. `session` valida a expiração local com margem de 60 segundos e renova quando necessário. `accounts --use <XUID>` troca a conta ativa; `accounts` e `accounts --current` mostram apenas metadados, nunca tokens. `logout` remove a conta ativa do arquivo local e preserva as demais; não revoga tokens remotamente. Cada atualização de `account.json` cria backup `account.json.bak-*` com permissão 0600.

**Limites explícitos:** o fluxo browser/PKCE não está implementado. Os tokens XBL/XSTS transitórios não são persistidos. Para chamadas Xbox Services do jogo, o GDK exige `XUserGetTokenAndSignatureUtf16Async` por requisição, que obtém token válido e assinatura; não se deve reutilizar o XSTS de login como token genérico nem ignorar a assinatura. As interfaces XUser/Xbl, conquistas, multiplayer e sessões ainda dependem da implementação e validação no `gdk-runtime`; a autenticação do CLI não equivale à integração dessas APIs com o jogo.

**Estado da migração:** o fluxo está integrado ao CLI em Rust. A branch registra `cargo check --workspace`, 113 testes aprovados e 4 ignorados, além de um login real concluído com Client ID alternativo. O Client ID próprio do Netherite recebeu HTTP 403 na etapa Minecraft Services launcher login; a validação com o aplicativo próprio continua pendente. Por decisão do projeto, o script legado `loginxbox.sh` foi removido e o CLI Rust é agora a única interface de autenticação. A remoção do script não significa que o bloqueio HTTP 403 foi resolvido. Consulte [`docs/auth-validation.md`](docs/auth-validation.md) e [ADR 0007](docs/adr/0007-microsoft-auth-rust.md).

## Limitações conhecidas

- Lista completa e priorizada do que falta: [`MISSING.md`](MISSING.md).
- Ainda não há loader executável rodando o boot completo, camada gráfica Vulkan, áudio PipeWire/ALSA, entrada evdev nem ELF final nativo. O `netherite-run` já mapeia o PE, executa entry/TLS e chega a `LoadLibraryA`.
- PDB de `libHttpClient.GDK` ausente: nomes/tipos incompletos.
- Ferramentas ausentes no ambiente: `radare2`, `rizin`, `patchelf`, `llvm-objdump/readobj`.
- Versão do jogo será validada no boot; versão desconhecida falha explicitamente.
- Autenticação: backend Rust e comandos CLI implementados (`login`, `refresh`, `session`, `accounts [--current|--use XUID]`, `logout`). Há evidência de build/testes e login real com Client ID alternativo; validação com o Client ID próprio continua bloqueada por HTTP 403 em Minecraft Services. O script legado foi removido; o CLI Rust é a única interface.
- `gdk-runtime` expõe apenas `QueryApiImpl`; nenhuma vtable de interface está implementada, então toda consulta retorna `REGDB_E_CLASSNOTREG`. O API set XUser já está mapeado: 17 thunks, ABI de cada slot, `XUserAddAsync` (slot `0x38`) e `XUserAddResult`/`XUserCloseHandle` confirmados — ver [`analysis/reports/xuser-iid-01acd177.md`](analysis/reports/xuser-iid-01acd177.md).
- `task-queue` implementa fila com thread de trabalho, mas não os dispatch ports nem `XTaskQueueDispatch`.
- Detalhes por item em [`docs/limitations.md`](docs/limitations.md).

## Licença / legal

Nenhum asset ou binário proprietário é redistribuído. Sem contorno de DRM, anticheat ou licenciamento. Autenticação apenas por fluxo oficial Microsoft/Xbox.
