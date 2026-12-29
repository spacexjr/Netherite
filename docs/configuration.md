# Configuração centralizada — Netherite

`Netherite.toml`, na raiz do repositório, é a fonte canônica de configuração do
projeto. O módulo Rust correspondente é o crate `netherite-config`
(`crates/config`), consumido pelo CLI (`netherite`) e pelo `xbox-auth`.

## Arquivo canônico

```toml
[project]
name = "Netherite"
version = "1.0.0"
codename = "netherite"

[build]
profile = "dev"
target = "x86_64-unknown-linux-gnu"

[xbox]
client_id = "8702ad77-3ea5-473d-89b3-32c87434f38a"
tenant_id  = "60a74a78-9e2a-4551-a59f-b1f32f82e98d"

[paths]
gdk = "Minecraft26.63GDK"
output = "target"
resource_pack = "assets/NetheriteRP"

[assets]
start_screen = "assets/NetheriteRP/ui/start_screen.json"
```

## Campos suportados

### `[project]`

| Campo | Tipo | Padrão | Descrição |
|---|---|---|---|
| `name` | string | `Netherite` | Nome do projeto. |
| `version` | string | `1.0.0` | Versão semântica do projeto. Sincronizada com o Resource Pack. |
| `codename` | string | `netherite` | Codinome da release. |

### `[build]`

| Campo | Tipo | Padrão | Descrição |
|---|---|---|---|
| `profile` | string | `dev` | Perfil de build Cargo (`dev`, `release` ou nome customizado). |
| `target` | string | `x86_64-unknown-linux-gnu` | Triple de destino. |

### `[xbox]`

| Campo | Tipo | Padrão | Descrição |
|---|---|---|---|
| `client_id` | string | Client ID público do Netherite | Client ID do aplicativo registrado no Azure AD / Xbox. Público, não é segredo. |
| `tenant_id` | string | Directory (tenant) ID do aplicativo | Tenant ID do aplicativo. Usado como metadado/configuração; a autoridade OAuth permanece `consumers` (contas pessoais). |

> Nenhum segredo, token de acesso/refresh ou credencial é armazenado em
> `Netherite.toml`. Apenas identificadores públicos de aplicativo.

### `[paths]`

| Campo | Tipo | Padrão | Descrição |
|---|---|---|---|
| `gdk` | string | `Minecraft26.63GDK` | Diretório do jogo (GDK). Respeita o contrato READ ONLY. |
| `output` | string | `target` | Diretório de saída de build. |
| `resource_pack` | string | `assets/NetheriteRP` | Diretório do Resource Pack. |

### `[assets]`

| Campo | Tipo | Padrão | Descrição |
|---|---|---|---|
| `start_screen` | string | `assets/NetheriteRP/ui/start_screen.json` | Arquivo JSON do start screen, onde a versão é sincronizada. |

## Overrides por variável de ambiente

Precedência: **variáveis de ambiente > `Netherite.toml`**. Valores vazios são
ignorados (não sobrescrevem). Configuração inválida falha explicitamente.

| Variável | Campo afetado | Aliases aceitos |
|---|---|---|
| `NETHERITE_VER` / `NETHERITE_VERSION` | `project.version` | — |
| `PROJECT_NAME` | `project.name` | — |
| `CODENAME` | `project.codename` | — |
| `BUILD_PROFILE` | `build.profile` | — |
| `BUILD_TARGET` | `build.target` | — |
| `CLIENT_ID` / `NETHERITE_XBOX_CLIENT_ID` / `XBOX_CLIENT_ID` | `xbox.client_id` | — |
| `TENANT_ID` / `NETHERITE_XBOX_TENANT_ID` / `XBOX_TENANT_ID` | `xbox.tenant_id` | — |
| `GDK_DIR` / `NETHERITE_GAME_DIR` / `NETHERITE_GDK_DIR` | `paths.gdk` | — |
| `NETHERITE_OUTPUT` | `paths.output` | — |
| `NETHERITE_RESOURCE_PACK` | `paths.resource_pack` | — |
| `NETHERITE_START_SCREEN` | `assets.start_screen` | — |

## Comandos do CLI

```bash
# Exibir a configuração resolvida (após overrides)
netherite config

# Validar a configuração
netherite config validate

# Exibir a versão atual
netherite version

# Definir a versão (e sincronizar o Resource Pack)
netherite version set 1.2.0 --sync

# Sincronizar a versão do Resource Pack com Netherite.toml
netherite version sync

# Gerar metadados de release (dist/release.json)
netherite version release
netherite release
netherite release --output path/to/release.json
```

Todos os comandos aceitam `--game-dir DIR` onde aplicável.

## Sincronização de versão

`project.version` é sincronizado com `assets/NetheriteRP/ui/start_screen.json`,
no campo `suffix_text.text` (formato ` with Netherite vX.Y.Z`). A função
`config::sync_resource_pack_version` faz a substituição sem tocar nos demais
conteúdos do JSON. Nenhum arquivo original do Minecraft é modificado.

## Metadados de release

`netherite release` grava `dist/release.json` (ignorado pelo git) com:
nome, versão, codinome, perfil/target de build, identificadores públicos do
aplicativo Xbox, caminhos e o commit git atual (quando disponível).

## Acesso programático

```rust
use netherite_config as config;
let cfg = config::load(std::path::Path::new("."))?;
println!("{}", cfg.project.version);
```

Overrides de ambiente são aplicados automaticamente em `load`. Caminhos relativos
podem ser resolvidos com `config::resolve(root, &cfg.paths.gdk)`.

## Validação

`validate` (chamado por `load`) rejeita campos obrigatórios vazios:
`project.name`, `project.version`, `xbox.client_id`, `xbox.tenant_id`,
`paths.gdk`, `paths.resource_pack`, `paths.output`, `assets.start_screen`.
Arquivos TOML malformados produzem `ConfigError::Parse`.

## Compatibilidade

- Arquivos `Netherite.toml` ausentes resultam em valores padrão (sem erro).
- Novos campos são adicionados com `#[serde(default)]`, mantendo leitura de
  arquivos antigos.
- `xbox-auth` mantém fallback para os valores padrão quando a configuração não
  está disponível, preservando o comportamento anterior.
```