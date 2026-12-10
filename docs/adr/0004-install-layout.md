# ADR 0004 — Layout de instalação: ELF dentro da pasta do jogo

- Status: aceito
- Data: 2026-12-10
- Decisão do usuário: os arquivos do jogo não são tocados; o Netherite vive
  dentro da pasta do jogo, ao lado do executável original.

## Contexto

O jogo é distribuído como um pacote (Xbox/Windows) com centenas de arquivos e
recebe atualizações. Qualquer estratégia que exija patchear o
`Minecraft.Windows.exe`, mover DLLs ou regravar assets quebra na próxima
atualização e viola o contrato de `Minecraft26.63GDK/` read-only.

O usuário definiu o layout desejado:

```text
<game folder>/
├── Minecraft.Windows.exe     # original, intocado
├── netherite                 # ELF64 do port (este projeto)
├── *.dll, assets, ...        # originais, intocados
```

## Decisão

1. **Um binário ELF chamado `netherite`** é o artefato final. Ele é copiado
   para dentro da pasta do jogo, ao lado de `Minecraft.Windows.exe`.
2. **Nenhum arquivo existente é modificado, renomeado ou removido.** O port
   só lê a pasta do jogo.
3. O binário **descobre a raiz do jogo a partir do próprio caminho**
   (`/proc/self/exe` na prática), sem caminhos absolutos embutidos. Ordem de
   resolução:
   1. `--game-dir DIR`
   2. `$NETHERITE_GAME_DIR`
   3. diretório do próprio executável (contém `Minecraft.Windows.exe`)
   4. diretório de trabalho atual
   5. `./Minecraft26.63GDK` (checkout de desenvolvimento)
4. Dados graváveis (saves, config, logs, cache) ficam **fora** da pasta do
   jogo, conforme `saves.json` e `runtime/config/`.
5. Atualização do jogo é transparente: o pacote é substituído e o `netherite`
   continua válido desde que a versão do jogo seja reconhecida. Versão não
   reconhecida falha de forma explícita (sem stub silencioso).
6. Se o atualizador remover arquivos desconhecidos da pasta, o usuário
   recopia o binário — nada além dele precisa ser instalado.
7. O build de desenvolvimento gera `dist/netherite`; `netherite build` mostra
   o passo de cópia, e `netherite launch` procura primeiro na pasta do jogo e
   depois em `dist/`.

## Consequências

- O artefato deixa de ser `dist/Minecraft` e passa a ser `dist/netherite`.
- `netherite doctor` exibe a pasta do jogo resolvida, o inventário e se o
  binário do port já está instalado.
- O loader não pode depender de caminhos fixos nem de CWD.
- Testes de compatibilidade usam a pasta real do jogo como entrada read-only.
- Nenhum `patchelf`/`rpath` apontando para fora: o binário deve ser
  autocontido (ou trazer seus `.so` ao lado, o que também é permitido pela
  regra "só adiciona arquivos novos").
