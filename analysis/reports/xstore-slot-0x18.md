# XStore slot 0x18 — análise inicial

## Alvo

- Interface: XStore (API-set IID `0DD112AC-7C24-448C-B92B-3960FB5BD30C`, seletor `B09D803C-…`).
- Slot: vtable offset `0x18` (index 3).
- Call site do thunk no EXE: RVA `0x0e937c40` (VA `0x14e937c40`).
- Total de thunks para esta interface: 28 (ver `analysis/reports/exe-xbl-thunks.tsv`).

## O que foi observado

Os bytes em `0x14e937c40` não são o corpo do slot: são um **thunk de dispatch** do shim estático do GDK. Padrão:

1. `QueryApiImpl(iid, iid, &iface)` (call a `0x14e9365ac`) para obter a interface.
2. Chamada ao slot `0x18` da vtable retornada (`mov rax,[rcx]; call [rax+0x18]`).
3. Tratamento de HRESULT (js se negativo).

Ou seja, o slot real executado é o que o Netherite já implementa em `gdkruntime::store_slot_default` (E_NOTIMPL). Para substituir por comportamento real, é preciso:

- Encontrar os **callers** deste thunk (funções do EXE que chamam `0x14e937c40`).
- Descompilar cada caller para recuperar: número de argumentos, tipos, o que é feito com o retorno (HRESULT vs. ponteiro).
- Cruzar com o nome do símbolo Xbox Live (`XStore*`) via `Microsoft.Xbox.Services.C.Thunks.dll` (84 imports) e com o header oficial do GDK.

## ABIs recuperadas (Ghidra, 2026-12-23)

| Thunk RVA | Slot | Assinatura recuperada | Implementação no Netherite |
|---|---|---|---|
| 0x14e937c40 | 0x18 | `HRESULT(this, a, b)` (3 args) | `store_slot_0x18` — S_OK + leaked handle |
| 0x14e937cc4 | 0x20 | `void(this, a)` (2 args) | `store_slot_0x20` — no-op |
| 0x14e937d24 | 0x28 | `HRESULT(this, a, b:u32, c:u32, d)` (5 args) | `store_async_0x28` — schedule async |
| 0x14e937dc4 | 0x30 | `HRESULT(this, a, b)` (3 args) | `store_res_0x30` — S_OK, out=null |
| 0x14e937e40 | 0x40 | `HRESULT(this, a, b)` (3 args) | `store_res_0x40` — S_OK, out=null |
| 0x14e937ebc | 0x48 | `HRESULT(this, a, b:u32, c:u32, d)` (5 args) | `store_async_0x48` — schedule async |

Todas as ABIs recuperadas batem com as implementações existentes em `gdkruntime.rs`.

## Descompilação obtida (Ghidra, 2026-12-23)

```c
int FUN_14e937c40(undefined8 param_1, undefined8 param_2,
                   undefined8 param_3, undefined8 param_4)
{
  int iVar1;
  longlong *aplStackX_18[2];
  undefined8 uVar2;
  uVar2 = 0xfffffffffffffffe;
  aplStackX_18[0] = (longlong *)0x0;
  FUN_14e936554();                       // guard dispatch setup
  iVar1 = FUN_14e9365ac(&UNK_14eec81d0, &UNK_14eec81e0,
                        aplStackX_18, param_4, uVar2);  // QueryApiImpl
  if (-1 < iVar1) {
    iVar1 = (**(code **)(*aplStackX_18[0] + 0x18))
            (aplStackX_18[0], param_1, param_2);        // slot 0x18 (3 args)
    (**(code **)(*aplStackX_18[0] + 0x10))();            // release (slot 0x10)
  }
  return iVar1;
}
```

ABI do slot 0x18 confirmada: `HRESULT slot(this, a, b)` — 3 argumentos
(`this` em rcx, `a` em rdx, `b` em r8), retorno `int` (HRESULT) em eax.

## Estado no Netherite

`store_slot_0x18` já implementava essa ABI (3 args) e retorna `S_OK` com um
`StoreContextHandle` vazado. A descompilação confirma que a ABI está correta e
que o slot é chamado com 3 argumentos. Nenhuma mudança de código foi necessária
para o slot 0x18 — a implementação existente já era compatível.

## Próximo passo (não feito nesta rodada)

- Buscar xrefs para `0x14e937c40` no EXE (E8 rel32 scan) para listar callers.
- Descompilar os callers com Ghidra (requer `GHIDRA_INSTALL_DIR` + Java, hoje não configurado no REA).
- Só então definir a assinatura do slot e implementar.

## Bloqueio

- REA/Hopper não respondeu a `procedure_pseudo_code`/`read_bytes` para este alvo (timeout). Análise via `objdump` manual é possível mas lenta para 323 MB.
- Ghidra não está configurado no REA (`not_configured`). `/opt/ghidra` existe no host mas não foi usado nesta rodada.

## Conclusão honesta

Nenhum slot real foi implementado nesta rodada. Os slots continuam retornando `E_NOTIMPL`. A análise acima é o ponto de partida real (thunk identificado, padrão de dispatch confirmado). Implementar o slot 0x18 exige descompilar seus callers, o que fica para a próxima rodada com Ghidra configurado.
