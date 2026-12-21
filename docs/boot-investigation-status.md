# Boot investigation status (2026-12-20)

## Current state

Boot is still blocked. The PE maps and imports resolve, but executing the entry
point crashes. We are in a whack-a-mole phase: each patched function reveals
the next crash. The latest crash shows stack corruption (rbp = 0x4445564f4d45),
which means an earlier patch or hook wrote past a buffer.

## Approach taken

- Reverted guard-page allocator to libc malloc (guard pages caused crashes in free).
- Reverted the private instance copy; keep the original global 0x15233e1a8 = 0x15233de18.
- Rejected string-like guard targets (return 0 instead of redirecting to allocator).
- Added ret patches for: std::string realloc, vector realloc, keyboard init, hash-map lookup, and two additional crashing functions.

## Root cause analysis

The crashes are in data-structure operations on uninitialized or corrupted
structures:

1. std::string reallocation (0x14009d6d0) -- source pointer was garbage.
2. std::vector reallocation (0x14042aa80) -- member pointers were garbage.
3. Hash-map lookup (0x140486530) -- hash table pointer was null/uninitialized.
4. Function 0x140491990 -- crashed after hash-map lookup.
5. Function 0x14011a480 -- latest crash before stack corruption.

The common pattern: global data structures (hash tables, vectors, strings) are
not initialized before use. The initialization functions that set them up are
either patched to ret (skipping init) or not called at all.

## Key finding

The private instance replacement (mmap'd copy at a different address) was
likely a root cause of corruption. Code that assumes the instance lives at
0x15233de18 (address comparisons, hash-map keys, cached pointers) broke
when the instance moved. Reverted to original global.

## Next steps

1. Identify which initialization function sets up the hash table at 0x1528d0408.
2. Ensure that function runs (do not patch it to ret).
3. Fix the specific crash in that function instead of skipping it.
4. Consider reverting all function patches and fixing only the first natural crash.

## Evidence

- Crash logs: see terminal output from netherite-run --enter runs.
- Ghidra decompilation: FUN_1404378a0, FUN_14042aa80, FUN_140486530, FUN_140491990, FUN_14011a480.
- Assembly: objdump of 0x14009d6d0..0x14009d7a5 (std::string realloc).
" \
## Atualização 2026-12-21 — WinMain / XGameRuntime

- Watch page (0x152876000) desabilitada: o entry point escreve em 0x1528767c8 a
  cada chamada, causando loop infinito de traps.
- Guard dispatch calls em 0x750eb/0x75184/0x7519e e ret em 0x751b4 restaurados
  (estavam nopped/int3).
- Mecanismo de breakpoint one-shot (BREAK_TARGETS) corrigido para int3 (o kernel
  entrega RIP já após o trap; o handler agora restaura o byte original e
  rebobina RIP para target).
- Baseline confirmado: exit code 64, 0x152876708=0, 0x152876748=heap.
  A função FUN_14007a7e0 (que chama XGameRuntimeInitialize) nunca é chamada
  pelo caminho CRT main (0x140074fd0), por isso 0x152876708 permanece 0.
- XGameRuntimeInitialize (0x14e938e54) não executa; os globals 0x152876720..0x152876758
  estão pré-populados com as implementações Rust (gdk-runtime), mas o modo
  0x152876708 (DAT_152876708) nunca é setado para 1.
- Próximo passo: identificar onde FUN_14007a7e0 deveria ser invocada (chamada
  indireta via ponteiro de função, não E8 direto) e forçar sua execução, ou
  setar DAT_152876708=1 manualmente e observar o próximo bloqueio.
