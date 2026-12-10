# ADR 0002 — GDK estático no EXE: substituir símbolo interno, não DLL

- Status: aceito
- Data: 2026-12-09
- Evidência: `analysis/reports/exe-gdk-decompilation.md`, `analysis/reports/exe-gdk-surface.tsv`, `analysis/reports/exe-overview.json`

## Contexto

O EXE de 323 MB não importa `XGameRuntime.dll`, `XTaskQueue`, `XUser` nem
`XStore`, mas contém strings, RTTI e — confirmado por descompilação — código de
implementação dessas APIs (`0x1454de630` monta e lança
`Failed to submit callback to XTaskQueue!`; `0x140079f20`, `0x14007a0a0`,
`0x14007a220` tratam erro de `XUserHandle`).

## Decisão

1. O `gdk-runtime` do Netherite **não** será entregue como substituição de DLL
   para `XGameRuntime`/`XTaskQueue`/`XUser`.
2. A fronteira de compatibilidade é o **símbolo interno** no EXE: cada função
   GDK identificada por endereço (`.pdata` + descompilação) terá uma
   substituição/interceptação explícita, registrada no `api-database`.
3. DLLs que expõem GDK de verdade (`Microsoft.Xbox.Services.C.Thunks.dll`,
   `PlayFabMultiplayerGDK.dll`, `libHttpClient.GDK.dll`) continuam tratadas
   como módulos separados.
4. Descobertas de endereço/assinatura exigem evidência em `analysis/` antes de
   qualquer implementação.

## Emenda (2026-12-10)

A descompilação do cluster `0x14e938e54`/`0x14e9365ac` refinou o ponto 2: o
código GDK estático do EXE é o **loader shim** (6 exports de
`xgameruntime.dll` + interfaces por IID), não a implementação das APIs Xbl.
A unidade de porta passa a ser **IID + método de vtable**; ver
`analysis/reports/exe-gdk-decompilation.md` §9 e a ADR 0003.

## Consequências

- Cada API portada precisa de mapeamento endereço→assinatura, não só nome.
- O entry point (`0x140eea6340`) e o bootstrap GDK precisam ser resolvidos
  antes de `crates/gdk-runtime`.
- Não é possível "trocar a DLL e seguir": o runtime já está no binário.
