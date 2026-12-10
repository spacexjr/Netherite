# ADR 0005 — `saves.json` na pasta do jogo

- Status: aceito
- Data: 2026-12-10
- Relacionado: ADR 0004 (layout de instalação)

## Contexto

O jogador precisa escolher onde ficam mundos, packs, config, screenshots e
logs. No Windows isso vem do pacote (`%LOCALAPPDATA%\Packages\...`). No port,
essa configuração deve viajar junto da instalação e ser editável sem tocar em
nenhum arquivo do jogo.

## Decisão

1. O arquivo de configuração é **`GAME_DIR/saves.json`**, ao lado de
   `Minecraft.Windows.exe` e do binário `netherite`.
2. `$NETHERITE_SAVES_CONFIG` pode apontar para outro caminho (testes,
   instalações atípicas). Precedência: env → `GAME_DIR/saves.json`.
3. O arquivo é **opcional**: se não existir, nada é criado. `netherite saves
   --init` grava o documento padrão e **falha se já existir** (nunca
   sobrescreve).
4. Nenhum diretório é criado sem autorização explícita: `--create` só age se
   `options.create_missing_directories` for `true`.
5. Caminhos relativos são resolvidos **contra o diretório do `saves.json`**
   (a pasta do jogo). `~` expande para `$HOME`. Caminhos absolutos passam
   intactos. `.`/`..` são normalizados lexicalmente, sem tocar no disco.
6. Chaves desconhecidas em `paths` são **erro**, não ignoradas: evita
   configuração digitada errada passar em silêncio.
7. O padrão aponta para `~/.local/share/netherite/*` — dados graváveis fora
   da pasta do jogo. `preserve_original` e `backup_before_migration` vêm
   ligados.

## Esquema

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

- `version`: inteiro ≥ 1 (versão do esquema).
- `paths`: subconjunto das 6 chaves acima; cada valor é string não vazia.
- `options`: booleanos; a ausência do objeto usa os padrões acima.

## Comandos

```bash
netherite saves              # mostra o config resolvido e o estado de cada diretório
netherite saves --init       # cria GAME_DIR/saves.json (recusa sobrescrever)
netherite saves --create     # cria os diretórios, se a opção permitir
```

`netherite doctor` mostra o caminho do config e se está ausente, presente ou
inválido.

## Consequências

- O `saves.json` da raiz do repositório é o **template canônico** do documento
  (mesmo conteúdo que `--init` escreve).
- `crates/save-manager` (ainda não criado) herda este esquema; a validação
  atual mora em `crates/netherite/src/saves.rs`.
- Migração/backup de mundos continua exigindo `backup_before_migration` e
  nunca sobrescreve um mundo existente.
