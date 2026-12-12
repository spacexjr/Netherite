# ADR 0006 — Runtime Win32 separado do loader

- Status: aceito (implementação iniciada em 2026-12-12)
- Data: 2026-12-12
- Evidência: `analysis/reports/entry-execution.md`,
  `analysis/reports/exe-startup.c` (init do security cookie)

## Contexto

Com os imports patcheados por stubs de falha explícita, o entry point original
executa até `api-ms-win-core-sysinfo-l1-1-0.dll!GetSystemTimeAsFileTime` e
aborta. O `__security_init_cookie` do CRT chama, em sequência:

1. `GetSystemTimeAsFileTime`
2. `GetCurrentThreadId`
3. `GetCurrentProcessId`
4. `QueryPerformanceCounter`

Nenhuma dessas quatro precisa de TEB/PEB, heap ou outro estado do Windows:
todas têm equivalente direto no Linux. Implementá-las permite avançar até a
próxima fronteira (provavelmente `gs`/PEB) sem inventar comportamento.

O `pe-loader` decide *onde* cada slot do IAT aponta (é o loader), mas não deve
conter a semântica das APIs do sistema operacional. Misturar as duas coisas
transformaria o parser/mapeador em um runtime Win32.

## Decisão

1. Novo crate `win32-runtime` com a semântica das APIs Win32 importadas.
2. Cada função exportada usa `extern "win64"`, a calling convention que o
   código PE espera (`rcx, rdx, r8, r9` + shadow space), não SysV.
3. `win32-runtime` expõe `resolve(library, symbol) -> Option<u64>`; devolve
   `None` para tudo que não implementa. Nunca devolve sucesso falso.
4. O `netherite-run` consulta primeiro `win32-runtime` e só então o stub de
   falha explícita. O relatório mostra `implemented` vs `stubs`.
5. Símbolos de api-sets `api-ms-win-core-*` são resolvidos pelo nome do
   símbolo porque o Windows os encaminha para `kernel32`. Bibliotecas fora
   desse conjunto (CRT, GDK, UI) não são aceitas por engano.
6. O crate cresce por necessidade observada: cada API entra com teste e
   evidência, nunca "para compilar".

## Consequências

- A camada de compatibilidade fica testável isoladamente e o loader continua
  responsável apenas por mapear/relocar/proteger/patchear.
- Nomes e assinaturas espelham o original (`GetSystemTimeAsFileTime`, ...),
  preservando rastreabilidade com `api-database`.
- Ainda não há TEB/PEB, heap, handles nem erros por thread; quando o código
  exigir, essas peças entram como módulos próprios deste crate ou do runtime
  de processo.
