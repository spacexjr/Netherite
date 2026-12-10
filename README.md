# Netherite

Portabilidade nativa do **Minecraft 26.63 GDK** (Windows PE32+) para **ELF64 Linux**, sem Wine/Proton.

> **Objetivo:** portar o jogo original — preservando código, algoritmos e comportamento — e não reescrevê-lo.

O contrato operacional completo está em [`AGENTS.md`](AGENTS.md). Leia antes de contribuir.

## Estado atual (Fase 1 + protótipo da Fase 3)

- Workspace Rust com três crates: `pe-analyzer`, `dependency-analyzer`, `netherite` (CLI).
- Parser PE/COFF próprio, sem dependências externas: headers, seções, imports clássicos e delay-load, exports, TLS, relocations.
- Varredura real do alvo: **89 módulos** (1 EXE + 88 DLLs), **0 falhas de parse**, **14.401 funções importadas**, **1.295 arestas** de dependência.
- Relatórios por binário, grafo de dependências, classificação A–F e hashes em `analysis/`.
- Análise profunda (`--deep`) com contagem de superfície GDK/D3D/Vulkan no EXE.
- Fase 2 iniciada: Ghidra 12.1.4 exportou **12.787 funções** de 5 DLLs GDK/Xbox; fallback determinístico via `.pdata` mapeou **991.818 funções** no EXE. Detalhes e bloqueios em [`docs/phase2-analysis.md`](docs/phase2-analysis.md).

### Achados relevantes

- `Minecraft.Windows.exe`: PE32+ AMD64, 323.825.664 bytes, 8 seções (inclui `.xbld` do empacotamento Xbox), sha256 `882890ed…7175f8`.
- GDK aparentemente **linkado estaticamente** no EXE: tokens `XGameRuntime`, `XTaskQueue`, `XUser` (42×), `XStore`, `GameInput`, `Xbl` (322×), `Xal`, `PlayFab` — mas não aparecem como imports de DLL.
- `XGameSave`, `XGameInvite` e `XNetworking` não foram encontrados como token no EXE (0 ocorrências) — não implementar antes de confirmar uso.
- Dependências gráficas reais entre as DLLs: `d3d11.dll`, `dxgi.dll`, `dcomp.dll`, `d2d1.dll`, `dwrite.dll`.
- Áudio via `fmod.dll`; UI/web via `cohtml*`, `v8`, WinUI.

## Uso

```bash
cargo run -p netherite -- doctor
cargo run -p netherite -- analyze ./Minecraft26.63GDK
cargo run -p netherite -- analyze --deep ./Minecraft26.63GDK
cargo run -p netherite -- report
cargo run -p netherite -- build
cargo run -p netherite -- test
cargo run -p netherite -- launch   # indisponível até a Fase 6
```

## Estrutura

```text
Minecraft26.63GDK/   original — READ ONLY
crates/              workspace Rust
analysis/            relatórios, imports/exports, grafo, hashes
docs/                arquitetura, ADRs, limitações
scripts/             automação (hash do alvo, Ghidra)
runtime/             libs .so, módulos, config (fases seguintes)
native/              C/C++ para ABI (quando inevitável)
dist/netherite       ELF64 final (fase 6)
```

## Análise e hashes

```bash
./scripts/hash-target.sh
```

Os hashes do alvo ficam em `analysis/hashes/`. O diretório `Minecraft26.63GDK/` nunca é modificado.

## Limitações conhecidas

- Ainda não há runtime GDK, autenticação Xbox, camada gráfica/áudio/entrada nem ELF final.
- `analyze --deep` hoje faz contagem de tokens; a descompilação completa via Ghidra/REA é o próximo passo.
- Ferramentas ausentes no ambiente: `radare2`, `rizin`, `patchelf`, `llvm-objdump/readobj`.

## Licença / legal

Nenhum asset ou binário proprietário é redistribuído. Sem contorno de DRM, anticheat ou licenciamento. Autenticação apenas por fluxo oficial Microsoft/Xbox.

## Instalação (layout final)

O artefato final é um único ELF chamado `netherite`, colocado **dentro** da
pasta do jogo, ao lado dos arquivos originais:

```text
<game folder>/
├── Minecraft.Windows.exe   # original, intocado
├── netherite               # ELF64 do port
├── *.dll                   # DLLs originais, intocadas
├── libnetherite_*.so       # bibliotecas do port (adicionadas)
└── ...                     # demais arquivos originais, intocados
```

As bibliotecas do port (`libnetherite_*.so`) ficam no mesmo diretório e são
resolvidas via `$ORIGIN`, sem `patchelf`/`LD_LIBRARY_PATH`. O binário descobre
a pasta do jogo a partir do próprio caminho
(`--game-dir`, `$NETHERITE_GAME_DIR`, diretório do executável, CWD). Nada é
escrito na pasta do jogo além do próprio binário copiado pelo usuário.
Ver `docs/adr/0004-install-layout.md`.
