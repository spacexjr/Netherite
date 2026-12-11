# ADR 0003 — Estratégia de port: carregar o PE original, implementar as fronteiras

- Status: aceito (implementação iniciada em 2026-12-10)
- Data: 2026-12-10
- Evidência: `analysis/reports/exe-gdk-decompilation.md` §9,
  `analysis/reports/exe-runtime-cluster.c`, ADR 0002

## Contexto

Não há código-fonte. O alvo é um PE32+ de 323.825.664 bytes com 991.818
funções no `.pdata`, e a descoberta da §9 mostra que o GDK que o jogo usa não é
uma DLL separada: é um **loader shim estático** que, em runtime, carrega
`xgameruntime.dll` e resolve 6 símbolos (`QueryApiImpl`, `InitializeApiImpl`,
`InitializeApiImplEx`, `InitializeApiImplEx2`, `XErrorReport`,
`UninitializeApiImpl`). As APIs Xbl são entregues por **interfaces COM-like**
identificadas por IID, com métodos em offsets fixos de vtable.

Isto tem duas consequências:

1. A fronteira de substituição é pequena e enumerável (6 exports + N IIDs),
   não 1 milhão de funções.
2. A lógica do jogo (gameplay, render, áudio) está no PE e não será
   recriada; ela precisa **executar** sobre uma base Linux.

## Decisão proposta

1. **Executar o PE original** dentro de um processo ELF64, via loader próprio
   (`crates/pe-loader`): mapear seções, aplicar relocations, resolver imports
   para uma camada de compatibilidade, rodar inicializadores TLS e transferir
   para o entry point `0x14eea6340`.
2. A camada de compatibilidade é **porta explícita**, não emulação genérica:
   cada import usado é mapeado para um crate/`native` com comportamento real
   ou falha explícita (`ENOSYS` + log), conforme a política de stubs.
3. `xgameruntime.dll` é substituído por um **runtime Linux do Netherite**
   (`crates/gdk-runtime`) que exporta os 6 símbolos e implementa as interfaces
   por IID — a mesma superfície que o jogo procura por nome.
4. `XTaskQueue` (porta, threads, callbacks, cancelamento) é portado como
   implementação própria (`crates/task-queue`), já que o jogo o usa
   internamente.
5. Gráficos, áudio e entrada evoluem por "fazer o jogo subir": só se
   implementa o que o boot chama, com evidência de tráfego real.
6. Sem Wine/Proton no binário final; uso apenas como referência de
   comparação durante o diagnóstico.

## Sem Wine — o jogo roda como se fosse Linux nativo

Requisito explícito do usuário. Na prática o port não pode:

- linkar `libwine`, `ntdll`, `kernel32` do Wine ou qualquer DLL Windows;
- executar `wineserver`, criar prefixo, registry, drive `Z:`;
- depender de tradução binária genérica (QEMU/FEX/Box64) nem de uma VM;
- expor "Windows" para o jogador em qualquer etapa.

O que existe é:

1. **Loader PE próprio** (`crates/pe-loader`): lê `Minecraft.Windows.exe` da
   pasta do jogo, mapeia em memória do processo Linux, aplica relocations e
   transfere para o código original. O x86-64 é o mesmo — não há emulação de
   CPU, é execução nativa do código do jogo.
2. **Camada de APIs própria** (`libnetherite_*.so`): cada import Win32/WinRT/GDK
   usado é implementado para Linux com evidência, ou falha explicitamente.
3. **Subsistemas nativos**: Vulkan (gráficos), PipeWire/PulseAudio/ALSA
   (áudio), evdev/hidraw + gamepad (entrada), Wayland/X11 (janela).

Para o jogador o resultado é um binário Linux normal: `./netherite`. Nenhuma
biblioteca ou processo do Windows participa.

### O que fica descartado

- **Tradução estática do binário inteiro** (PE→ELF de 1,05 M funções):
  frágil, não escala e perde chamadas indiretas/vtables.
- **Reescrever o jogo**: viola o objetivo de portar.

## Marcos

| marco | entrega | critério de pronto |
|---|---|---|
| A | `crates/pe-loader` + tracer de imports | stub `0xeea6340` executa em processo Linux e as primeiras chamadas Win32 aparecem em log |
| B | `gdk-runtime` + `task-queue` | os 6 símbolos do shim existem, IIDs respondem, testes ABI (tamanho/offset/vtable) passam |
| C | primeiro frame | janela e primeiro frame renderizados com D3D11/12→Vulkan apenas no subconjunto chamado no boot |

## Consequências

- O critério de "portado" muda de "função reescrita" para "fronteira
  implementada + comportamento observado", o que é verificável.
- A ADR 0002 permanece válida: não se troca a DLL do jogo; a unidade de porta
  passa a ser IID + método de vtable.
- O trabalho de análise continua obrigatório: cada import/IID implementado
  precisa de evidência em `analysis/`.

## Implementação (2026-12-10)

Opção 1 adotada: o PE é carregado **no mesmo processo** do binário do port,
sem `dlopen` intermediário.

- `crates/pe-loader/src/exec.rs`: `MappedImage::map` reserva memória com
  `mmap` na base preferida (`MAP_FIXED_NOREPLACE`) ou realoca para uma base
  alinhada a 64 KiB, aplica `Dir64`/`High*`, patcha a IAT via resolver e
  aplica `mprotect` por seção. `jump_to_entry` existe mas não é chamado.
- `netherite-run`: mapeia o EXE real, imprime a tabela de proteções e os
  imports não resolvidos, e para no entry point. Nenhum import recebe
  endereço falso.
- O Marco A continua **parcial**: falta TEB/PEB, kernel32/api-sets/CRT e a
  execução dos callbacks TLS antes de saltar para `0x14eea6340`.
