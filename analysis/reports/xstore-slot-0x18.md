# XStore slot ABIs — análise Ghidra

## Alvo

- Interface: XStore (API-set IID `0DD112AC-7C24-448C-B92B-3960FB5BD30C`, seletor `B09D803C-…`).
- Total de thunks para esta interface: 28 (ver `analysis/reports/exe-xbl-thunks.tsv`).
- 15 thunks descompilados via Ghidra (2026-12-23); ABIs confirmadas abaixo.

## Padrão observado

Cada thunk em `0x14e937c40`… é um **dispatch shim** do GDK estático:

1. `QueryApiImpl(iid, iid, &iface)` (call a `0x14e9365ac`) para obter a interface.
2. Chamada ao slot correspondente da vtable retornada (`mov rax,[rcx]; call [rax+slot]`).
3. Tratamento de HRESULT (js se negativo).
4. Release (slot 0x10).

O slot real executado é o que o Netherite implementa em `gdkruntime.rs`.

## ABIs recuperadas (Ghidra, 2026-12-23)

| Thunk RVA | Slot | Assinatura recuperada | Retorno | Args (incl. this) |
|---|---|---|---|---|
| 0x14e937c40 | 0x18 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e937cc4 | 0x20 | `void(this, a)` | void | 2 |
| 0x14e937d24 | 0x28 | `HRESULT(this, a, b:u32, c:u32, d)` | int (HRESULT) | 5 |
| 0x14e937dc4 | 0x30 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e937e40 | 0x40 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e937ebc | 0x48 | `HRESULT(this, a, b:u32, c:u32, d)` | int (HRESULT) | 5 |
| 0x14e937f5c | 0x78 | `HRESULT(this, a, b, c)` | int (HRESULT) | 4 |
| 0x14e937fe8 | 0x80 | `bool(this, a)` | bool (u8) | 2 |
| 0x14e938058 | 0x88 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e9380d8 | 0x90 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e938158 | 0x98 | `void(this, a)` | void | 2 |
| 0x14e9381bc | 0xe0 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e93823c | 0xe8 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |
| 0x14e9382bc | 0x128 | `HRESULT(this, a, b, c, d)` | int (HRESULT) | 5 |
| 0x14e938360 | 0x130 | `HRESULT(this, a, b)` | int (HRESULT) | 3 |

Todas as ABIs recuperadas batem com as implementações existentes em `gdkruntime.rs`.

## Descompilação do slot 0x130 (Ghidra, 2026-12-23)

```c
int FUN_14e938360(undefined8 param_1, undefined8 param_2,
                   undefined8 param_3, undefined8 param_4)
{
  int iVar1;
  longlong *aplStackX_18[2];

  aplStackX_18[0] = (longlong *)0x0;
  iVar1 = FUN_14e9365ac(&UNK_14eec81d0, &UNK_14eec81e0,
                        aplStackX_18, param_4, 0xfffffffffffffffe);
  if (-1 < iVar1) {
    iVar1 = (**(code **)(*aplStackX_18[0] + 0x130))
            (aplStackX_18[0], param_1, param_2);  // slot 0x130 (3 args)
    (**(code **)(*aplStackX_18[0] + 0x10))();     // release (slot 0x10)
  }
  return iVar1;
}
```

ABI do slot 0x130 confirmada: `HRESULT slot(this, a, b)` — 3 argumentos
(`this` em rcx, `a` em rdx, `b` em r8), retorno `int` (HRESULT) em eax.

## Descompilação do slot 0x128 (Ghidra, 2026-12-23)

```c
int FUN_14e9382bc(undefined8 param_1, undefined8 param_2,
                   undefined8 param_3, undefined8 param_4)
{
  int iVar1;
  longlong *plStack_18;
  undefined8 uStack_10;

  uStack_10 = 0xfffffffffffffffe;
  plStack_18 = (longlong *)0x0;
  iVar1 = FUN_14e9365ac(&UNK_14eec81d0, &UNK_14eec81e0, &plStack_18);
  if (-1 < iVar1) {
    iVar1 = (**(code **)(*plStack_18 + 0x128))
            (plStack_18, param_1, param_2, param_3, param_4);  // slot 0x128 (5 args)
    (**(code **)(*plStack_18 + 0x10))();                       // release
  }
  return iVar1;
}
```

ABI do slot 0x128 confirmada: `HRESULT slot(this, a, b, c, d)` — 5 argumentos,
retorno `int` (HRESULT) em eax.

## Estado no Netherite

Todos os 15 slots acima já implementavam a ABI correta em `gdkruntime.rs`
antes desta rodada. A descompilação confirmou que as assinaturas estão corretas.
Nenhuma mudança de código foi necessária para os ABIs — apenas documentação.

Os slots continuam retornando `E_NOTIMPL` (honesto) até que a semântica real
seja implementada. Para implementar semântica real, é necessário:
- Encontrar os callers de cada thunk (xrefs) no EXE.
- Descompilar cada caller para recuperar tipos e comportamento.
- Cruzar com o header oficial do GDK.

## Próximo passo

- Descompilar os 13 thunks restantes (slots 0x38, 0x50, 0x58, 0x60, 0x98→já feito, 0xb0, 0xb8, 0xc0, 0xc8, 0xd0, 0x108, 0x110, 0x138, 0x140, 0x148, 0x150, 0x158, 0x160, 0x168, 0x188, 0x190, 0x198, 0x1a0, 0x210, 0x218).
- Buscar xrefs para cada thunk para listar callers e recuperar semântica.
- Implementar slots reais conforme callers forem descompilados.

## Bloqueio

- Semântica real dos slots exige descompilação de callers (Ghidra, ~3 min/função).
- Header oficial do GDK não disponível no repo; tipos inferidos de Ghidra.
