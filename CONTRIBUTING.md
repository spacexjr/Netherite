# Contributing to Netherite

[Português (Brasil)](#contribuindo-com-o-netherite)

Thank you for your interest in Netherite! Contributions of all sizes are welcome: reverse engineering, systems programming, documentation, testing, tooling, research, and carefully scoped AI-assisted work.

Netherite aims to run the **original Minecraft Bedrock 26.63 GDK natively on Linux as an ELF64 executable**, without Wine or Proton in the final runtime. This is not a Minecraft clone or a rewrite of the game engine.

> **The project is under active development.** A successful build does not mean a feature works in-game. Always describe what you actually verified and what remains unknown.

## Before you start

Please read:

1. [README.md](README.md) — project overview and architecture.
2. [AGENTS.md](AGENTS.md) — mandatory engineering and repository rules.
3. [MISSING.md](MISSING.md) and [docs/limitations.md](docs/limitations.md) — known gaps and blockers.
4. Relevant architecture decisions in [docs/adr/](docs/adr/).

If this guide conflicts with AGENTS.md, **AGENTS.md takes precedence**. Ask if a requirement is unclear.

## Ways to contribute

You do not need to be an expert in every area. Choose work that matches your skills.

| Area | Useful skills | Examples |
|---|---|---|
| Reverse engineering | Ghidra, assembly, PE/COFF, C/C++ | Analyze functions, imports, exports, RTTI, structures, calling conventions. |
| Windows compatibility | Win32, NT internals, CRT, ABI, FFI | Implement and test APIs used by the target. |
| GDK / Xbox runtime | COM, vtables, HRESULT, async APIs | Research interfaces and implement behavior backed by evidence. |
| Linux systems | Linux internals, ELF, dynamic loading | Improve native loading and OS integration. |
| Graphics | Vulkan, D3D11/D3D12, DXGI, shaders | Research the graphics compatibility layer. |
| Audio and input | PipeWire, ALSA, gamepads, evdev | Help with native audio and input backends. |
| Rust / C / C++ | Systems programming, testing, FFI | Improve crates, safety, performance, and tests. |
| Tooling and CI | Cargo, GitHub Actions, Python, shell | Improve automation, diagnostics, and reproducible builds. |
| Documentation | Technical writing, diagrams, translation | Explain architecture and improve onboarding. |

### Beginners and vibe coders are welcome

You are welcome if you are learning, use AI coding assistants, or do not yet know the project's internals.

A good contribution is not measured by how much code was generated. It must be understandable, reviewable, tested, and technically correct.

- Start with documentation, reproducible bug reports, small tests, or clearly scoped issues.
- If you use AI, review every change. You are responsible for understanding and testing submitted code.
- Do not submit large, unverified code dumps or claim something works without evidence.
- Disclose substantial AI assistance in the pull request description.
- Ask questions when stuck. Clarifying is better than guessing.

You can contribute without writing code: reproduce bugs, inspect binaries, improve documentation, review pull requests, or help other contributors.

## Finding a task

- Check [open issues](https://github.com/spacexjr/Netherite/issues).
- Review [MISSING.md](MISSING.md) for known technical gaps.
- Look for labels such as good first issue or help wanted, when available.
- For a new idea or a large implementation, open an issue first and agree on the scope with the maintainers.

Do not assume that every roadmap item is ready to implement. Discuss the approach first to avoid duplicated or incompatible work.

## Development setup

Netherite is a Rust workspace with native components. You will generally need:

- Linux x86_64.
- Rust toolchain and Cargo.
- A C/C++ toolchain and CMake for native components.
- Git.
- Additional tools required by your task (for example, Ghidra for reverse engineering).

Run the project diagnostic:

~~~bash
cargo run -p netherite -- doctor
~~~

Build and test:

~~~bash
cargo check --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
~~~

Some tests may require the original game files or a specific environment. Clearly state which tests you could not run. Do not silently skip or misrepresent them.

Keep generated files, temporary data, and analysis artifacts in the locations defined by AGENTS.md, such as build/, dist/, tmp/, and analysis/.

## Non-negotiable engineering rules

Every contribution must respect the project contract:

1. **Port, do not rewrite.** Preserve the original game's code, algorithms, signatures, layouts, and behavior. Do not create a replacement engine or Minecraft-like game.
2. **Original game files are immutable.** Never modify, replace, rename, or delete original files in Minecraft26.63GDK/. Netherite may add and manage only files explicitly identified as its own, following the additive installation contract.
3. **No Wine or Proton in the final runtime.** They may be used only as auxiliary diagnostic or comparison tools.
4. **No fake success.** Never add stubs that return success, fabricated values, or pretend functionality exists. Missing behavior must fail explicitly and be documented.
5. **Evidence before implementation.** Do not invent API signatures, exports, structures, offsets, or calling conventions. Record evidence and its source.
6. **Respect ABI boundaries.** Validate calling conventions, structure sizes, field offsets, ownership, and lifetimes. Pay special attention to Windows x64 versus System V AMD64.
7. **No DRM, anti-cheat, or licensing circumvention.** Authentication must use official Microsoft/Xbox flows. Never forge tokens or capture credentials from other processes.
8. **Do not overstate completion.** Distinguish analyzed, documented, implemented, tested, and compatible. Compilation alone does not prove runtime behavior.
9. **Document discoveries.** Update relevant documentation and analysis reports in the same change when findings or implementation decisions change.
10. **Keep secrets out of Git.** Never commit tokens, passwords, private keys, personal account data, or real account.json files.

Follow the hashing and integrity procedures in AGENTS.md when working with the game directory. Never run destructive cleanup commands against it.

## Code expectations

### Rust

- Format with rustfmt.
- Prefer typed errors and explicit error handling.
- Avoid unwrap() and expect() in production paths.
- Keep unsafe blocks small and explain invariants with a // SAFETY: comment.
- Add tests for behavior, edge cases, and ABI-sensitive layouts.
- Prefer existing project patterns and dependencies.

### C and C++

- Follow the existing CMake and native-code structure.
- Keep ABI boundaries explicit.
- Validate structure layouts and calling conventions.
- Address compiler warnings where practical.

### Reverse engineering and research

- Record the binary, version, hash, address, symbol, or interface being analyzed when relevant.
- Separate measured facts from hypotheses.
- Include reproducible steps, relevant excerpts, and tool versions.
- Never present inferred names or signatures as confirmed facts.

## Branches and commits

Use one focused branch per contribution. Suggested names:

- feat/short-description
- fix/short-description
- docs/short-description
- research/short-description
- test/short-description

Keep commits focused and messages clear. Conventional Commit prefixes are encouraged:

- feat: new functionality
- fix: bug fix
- docs: documentation
- test: tests
- refactor: restructuring without intended behavior changes
- research: reverse-engineering findings
- build: build system or tooling

Example: **fix(win32): correct file handle inheritance**

## Pull requests

Before opening a pull request:

- [ ] The change has a clear purpose and limited scope.
- [ ] Relevant tests pass, or unrun tests are explained.
- [ ] Formatting and lint checks have been run where applicable.
- [ ] No original Minecraft files were changed.
- [ ] No secrets, tokens, or personal account data are included.
- [ ] Evidence and limitations are documented.
- [ ] Related documentation and reports are updated.

Describe in the pull request:

1. What changed and why?
2. How was it implemented?
3. How was it tested? Include commands and relevant output.
4. What is not implemented or still uncertain?
5. Was AI assistance used? If so, briefly describe how and what you personally reviewed.

Keep pull requests focused. Large changes should be split into smaller, reviewable parts where possible. Maintainers may request changes, tests, or a narrower scope before merging.

## Reporting bugs

Include:

- A clear title.
- Linux distribution, architecture, and relevant toolchain versions.
- Exact commands or steps to reproduce.
- Expected and actual behavior.
- Relevant logs and a minimal reproduction, if possible.
- Whether the issue is reproducible and whether original game files are affected.

Remove personal information, tokens, and sensitive paths from logs. Never upload proprietary game binaries or copyrighted game assets to an issue.

## Communication

- **GitHub:** [spacexjr/Netherite](https://github.com/spacexjr/Netherite)
- **Discord:** [Join the Netherite community](https://discord.gg/jvMcEehyE)

You can communicate in **English or Brazilian Portuguese (PT-BR)**. Perfect English is not required. Be respectful, patient, and constructive. Technical disagreement is welcome; harassment is not.

---

# Contribuindo com o Netherite

Obrigado pelo interesse no Netherite! Contribuições de todos os tamanhos são bem-vindas: engenharia reversa, programação de sistemas, documentação, testes, ferramentas, pesquisa e trabalho com assistência de IA bem delimitado.

O Netherite busca executar o **Minecraft Bedrock 26.63 GDK original nativamente no Linux como um executável ELF64**, sem Wine ou Proton no runtime final. O objetivo não é criar um clone nem reescrever a engine do jogo.

> **O projeto está em desenvolvimento ativo.** Compilar não significa que uma funcionalidade funciona dentro do jogo. Descreva sempre o que foi realmente verificado e o que ainda é desconhecido.

## Antes de começar

Leia:

1. [README.md](README.md) — visão geral e arquitetura.
2. [AGENTS.md](AGENTS.md) — regras obrigatórias de engenharia e do repositório.
3. [MISSING.md](MISSING.md) e [docs/limitations.md](docs/limitations.md) — lacunas e bloqueios conhecidos.
4. As decisões de arquitetura relevantes em [docs/adr/](docs/adr/).

Se este guia entrar em conflito com AGENTS.md, **AGENTS.md prevalece**. Pergunte se algo não estiver claro.

## Como contribuir

Você não precisa ser especialista em todas as áreas. Escolha uma tarefa compatível com suas habilidades.

| Área | Conhecimentos úteis | Exemplos |
|---|---|---|
| Engenharia reversa | Ghidra, assembly, PE/COFF, C/C++ | Analisar funções, imports, exports, RTTI, estruturas e calling conventions. |
| Compatibilidade Windows | Win32, internals do NT, CRT, ABI, FFI | Implementar e testar APIs usadas pelo alvo. |
| Runtime GDK / Xbox | COM, vtables, HRESULT, APIs assíncronas | Pesquisar interfaces e implementar comportamentos comprovados. |
| Sistemas Linux | Internals do Linux, ELF, carregamento dinâmico | Melhorar o carregamento nativo e a integração com o sistema. |
| Gráficos | Vulkan, D3D11/D3D12, DXGI, shaders | Pesquisar a camada de compatibilidade gráfica. |
| Áudio e entrada | PipeWire, ALSA, controles, evdev | Ajudar nos backends nativos de áudio e entrada. |
| Rust / C / C++ | Programação de sistemas, testes, FFI | Melhorar crates, segurança, desempenho e testes. |
| Ferramentas e CI | Cargo, GitHub Actions, Python, shell | Melhorar automação, diagnósticos e builds reproduzíveis. |
| Documentação | Escrita técnica, diagramas, tradução | Explicar a arquitetura e melhorar o onboarding. |

### Iniciantes e vibe coders são bem-vindos

Você também é bem-vindo se está aprendendo, utiliza assistentes de programação com IA ou ainda não conhece os detalhes internos do projeto.

Uma boa contribuição não é medida pela quantidade de código gerado. Ela precisa ser compreensível, revisável, testada e tecnicamente correta.

- Comece por documentação, relatos reproduzíveis de bugs, testes pequenos ou issues com escopo bem definido.
- Se usar IA, revise todas as alterações. Você é responsável por entender e testar o código enviado.
- Não envie grandes blocos de código não verificados nem afirme que algo funciona sem evidências.
- Informe o uso significativo de IA na descrição do pull request.
- Se ficar travado, pergunte. É melhor esclarecer do que adivinhar.

Também é possível contribuir sem escrever código: reproduzir bugs, analisar binários, melhorar a documentação, revisar pull requests ou ajudar outros colaboradores.

## Encontrando uma tarefa

- Confira as [issues abertas](https://github.com/spacexjr/Netherite/issues).
- Consulte o [MISSING.md](MISSING.md) para conhecer as lacunas técnicas.
- Procure rótulos como good first issue ou help wanted, quando disponíveis.
- Para uma ideia nova ou uma implementação grande, abra uma issue primeiro e alinhe o escopo com os mantenedores.

Não presuma que todo item do roadmap está pronto para implementação. Discuta a abordagem primeiro para evitar trabalho duplicado ou incompatível.

## Ambiente de desenvolvimento

O Netherite é um workspace Rust com componentes nativos. Em geral, você precisará de:

- Linux x86_64.
- Toolchain Rust e Cargo.
- Compilador C/C++ e CMake para componentes nativos.
- Git.
- Ferramentas adicionais conforme a tarefa (por exemplo, Ghidra para engenharia reversa).

Execute o diagnóstico:

~~~bash
cargo run -p netherite -- doctor
~~~

Compile e teste:

~~~bash
cargo check --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
~~~

Alguns testes podem depender dos arquivos originais do jogo ou de um ambiente específico. Informe claramente os testes que não conseguiu executar.

Mantenha arquivos gerados, temporários e artefatos de análise nos locais definidos pelo AGENTS.md, como build/, dist/, tmp/ e analysis/.

## Regras obrigatórias de engenharia

1. **Portar, não reescrever.** Preserve código, algoritmos, assinaturas, layouts e comportamento do jogo original. Não crie uma engine substituta ou um Minecraft-like.
2. **Preservar os arquivos originais.** Nunca modifique, substitua, renomeie ou exclua arquivos originais em Minecraft26.63GDK/. O Netherite pode adicionar e gerenciar somente arquivos identificados explicitamente como seus, seguindo o contrato de instalação aditiva.
3. **Sem Wine ou Proton no runtime final.** Eles podem ser usados somente como ferramentas auxiliares de diagnóstico ou comparação.
4. **Sem sucesso falso.** Nunca adicione stubs que retornem sucesso, valores inventados ou finjam funcionalidades existentes. Comportamentos ausentes devem falhar explicitamente e ser documentados.
5. **Evidência antes da implementação.** Não invente assinaturas de APIs, exports, estruturas, offsets ou calling conventions. Registre as evidências e suas fontes.
6. **Respeitar as fronteiras ABI.** Valide calling conventions, tamanhos de estruturas, offsets, ownership e lifetimes. Atenção especial à diferença entre Windows x64 e System V AMD64.
7. **Sem contornar DRM, anticheat ou licenciamento.** A autenticação deve usar os fluxos oficiais Microsoft/Xbox. Nunca falsifique tokens nem capture credenciais de outros processos.
8. **Não exagerar o estado de conclusão.** Diferencie analisado, documentado, implementado, testado e compatível. Compilar não comprova o comportamento em runtime.
9. **Documentar descobertas.** Atualize a documentação e os relatórios relevantes quando descobertas ou decisões técnicas mudarem.
10. **Não versionar segredos.** Nunca envie tokens, senhas, chaves privadas, dados pessoais de contas ou arquivos reais account.json.

Siga os procedimentos de hash e integridade do AGENTS.md ao trabalhar com o diretório do jogo. Nunca execute comandos destrutivos de limpeza nele.

## Expectativas de código

### Rust

- Formate com rustfmt.
- Prefira erros tipados e tratamento explícito.
- Evite unwrap() e expect() em caminhos de produção.
- Mantenha blocos unsafe pequenos e explique suas invariantes com comentário // SAFETY:.
- Adicione testes para comportamento, casos extremos e layouts sensíveis à ABI.
- Prefira os padrões e dependências já utilizados no projeto.

### C e C++

- Siga a estrutura existente de CMake e código nativo.
- Mantenha explícitas as fronteiras ABI.
- Valide o layout de estruturas e calling conventions.
- Corrija warnings do compilador sempre que possível.

### Engenharia reversa e pesquisa

- Registre o binário, versão, hash, endereço, símbolo ou interface analisada quando relevante.
- Separe fatos medidos de hipóteses.
- Inclua etapas reproduzíveis, trechos relevantes e versões das ferramentas.
- Nunca apresente nomes ou assinaturas inferidos como fatos confirmados.

## Branches e commits

Use uma branch específica para cada contribuição. Sugestões:

- feat/descricao-curta
- fix/descricao-curta
- docs/descricao-curta
- research/descricao-curta
- test/descricao-curta

Mantenha commits focados e mensagens claras. Prefixos do Conventional Commits são recomendados:

- feat: nova funcionalidade
- fix: correção
- docs: documentação
- test: testes
- refactor: reorganização sem mudança intencional de comportamento
- research: descobertas de engenharia reversa
- build: sistema de build ou ferramentas

Exemplo: **fix(win32): correct file handle inheritance**

## Pull requests

Antes de abrir um pull request:

- [ ] A alteração tem objetivo claro e escopo limitado.
- [ ] Os testes relevantes passam ou os testes não executados estão explicados.
- [ ] Formatação e lint foram executados quando aplicáveis.
- [ ] Nenhum arquivo original do Minecraft foi alterado.
- [ ] Nenhum segredo, token ou dado pessoal de conta foi incluído.
- [ ] Evidências e limitações estão documentadas.
- [ ] A documentação e os relatórios relacionados foram atualizados.

Descreva no pull request:

1. O que mudou e por quê?
2. Como foi implementado?
3. Como foi testado? Inclua comandos e resultados relevantes.
4. O que ainda não foi implementado ou permanece incerto?
5. Foi utilizada IA? Se sim, descreva brevemente como e o que você revisou pessoalmente.

Mantenha pull requests focados. Mudanças grandes devem ser divididas em partes menores e revisáveis sempre que possível. Os mantenedores podem solicitar alterações, testes ou redução do escopo antes do merge.

## Relatando bugs

Inclua:

- Título claro.
- Distribuição Linux, arquitetura e versões relevantes das ferramentas.
- Comandos ou etapas exatas para reproduzir.
- Comportamento esperado e observado.
- Logs e uma reprodução mínima, se possível.
- Se o problema é reproduzível e se afeta os arquivos originais do jogo.

Remova informações pessoais, tokens e caminhos sensíveis dos logs. Nunca envie binários proprietários do jogo ou assets protegidos por direitos autorais em issues.

## Comunicação

- **GitHub:** [spacexjr/Netherite](https://github.com/spacexjr/Netherite)
- **Discord:** [Entre na comunidade Netherite](https://discord.gg/jvMcEehyE)

Você pode conversar em **português brasileiro (PT-BR) ou inglês**. Não é necessário ter inglês perfeito. Seja respeitoso, paciente e construtivo. Discordâncias técnicas são bem-vindas; assédio não.

---

Obrigado por ajudar a tornar possível a execução nativa do Minecraft Bedrock no Linux!
