# EXE — descompilação das funções candidatas GDK

Data: 2026-12-09
Alvo: `Minecraft26.63GDK/Minecraft.Windows.exe`
SHA-256: `882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8`
Ferramenta: Ghidra 12.1.4 headless (`analyzeHeadless`), heap 8G, 19 analisadores caros desabilitados (`scripts/ghidra/DisableAnalyzers.java`).

Saída bruta: `analysis/reports/exe-gdk-candidates.c` (12.692 linhas, 416 KB).
Seleção das funções: `analysis/reports/exe-gdk-surface.tsv` (xrefs de strings GDK) + entry point + callbacks TLS.
Script: `scripts/ghidra/DecompileAt.java`.

> Pseudocódigo do descompilador é **reconstrução**, não código-fonte original. Nomes `FUN_*`/`DAT_*` são gerados pelo Ghidra; não há PDB.

## 1. Cobertura

22 alvos solicitados; 21 descompilados, 1 não resolvido:

- 19 funções com referência direta a strings GDK/Xbox;
- `tls_callback_0` @ `0x14e94b890` e `tls_callback_1` @ `0x14e943700`;
- entry point `0x140eea6340`: **não** foi resolvido como função (o endereço não está coberto por função definida nessa análise).

## 2. Resultado por função

| função (VA) | token | papel observado |
|---|---|---|
| `0x1454de630` | XTaskQueue | submissão de callback; monta `"Failed to submit callback to XTaskQueue!"` e lança exceção |
| `0x140079f20` | XUser | erro `"Failed to retrieve XUserHandle ..."` |
| `0x14007a0a0` | XUser | erro `"Call for XUserAddAsync either must ..."` |
| `0x14007a220` | XUser | erro `"Failed to duplicate XUserHandle ..."` |
| `0x1429174d0` | Xbl | UI/lógica de jogo com chaves `thirdPartyConsole_notsignedin_*`, `networkWorld_no_xbl_label` |
| `0x14c019140` | Xbl | UI/lógica de jogo (`isPrimaryUserReady_*`, `vanilla_menus_preStartFlow_*`) |
| `0x14007f2c0` | GameInput | 4 strings de `GameInput` |
| demais 12 | PlayFab/GameInput | formatação/comparação de strings inline (`MOVUPS` de literais de 16 bytes) |

## 3. Evidência-chave: `0x1454de630`

Trecho reconstruído (resumido, sem alterar semântica):

```c
iVar3 = FUN_14e9360c8(*plVar16, 0, puVar5, FUN_145500330);
if (iVar3 < 0) {
  pcVar9 = (*PTR__guard_dispatch_icall)(PTR_DAT_15233e1a8, 0x30);   /* aloca 0x30 */
  if (pcVar9 == 0) FUN_1409bc760(0x30);
  /* copia "Failed to submit callback to XTaskQueue!" para o buffer */
  ...
}
```

- Chama um helper interno (`FUN_14e9360c8`) com um callback (`FUN_145500330`) e trata falha.
- Em caso de erro, **constrói e lança** a mensagem `Failed to submit callback to XTaskQueue!`.
- Esse é o padrão de uma implementação de submit de `XTaskQueue` embutida no executável, não de um import de DLL.

Mensagens de `XUser` (`Failed to retrieve XUserHandle`, `Call for XUserAddAsync either must`, `Failed to duplicate XUserHandle`) seguem o mesmo padrão: validação + exceção dentro do binário.

## 4. Callbacks TLS

- `tls_callback_0` (`0x14e94b890`): no evento `param_2 == 2` (thread detach), percorre a tabela `0x14f9a4358..0x14f9a43c8` chamando ponteiros não nulos. É limpeza por thread, não inicialização GDK.
- `tls_callback_1` (`0x14e943700`): eventos 0/3, manipula estado TLS por índice.
- Nenhum dos dois chama `XGameRuntimeInitialize` diretamente. A inicialização do GDK, se estática, deve ocorrer no entry point ou em função de bootstrap ainda não resolvida (`0x140eea6340`).

## 5. Conclusões

1. **Confirmado:** o EXE contém implementação (não apenas mensagens) de partes do runtime GDK — `XTaskQueue` (submit + erro) e `XUser` (handles + erros) — compiladas estaticamente.
2. **Confirmado:** jogo e GDK estão no mesmo binário; não existe DLL separada para `XTaskQueue`/`XUser`.
3. **Não confirmado:** caminho de inicialização (`XGameRuntimeInitialize`). As 3 strings de `XGameRuntime` têm 0 refs diretas; precisam de análise do entry point.
4. Consequência para o port: substituir DLL não resolve. A estratégia precisa interceptar/substituir **símbolos internos** (por endereço/assinatura) ou redirecionar chamadas no binário recompilado.

## 6. Limitações

- Sem PDB: assinaturas e tipos são inferidos; nomes `FUN_*` permanecem.
- Entry point não resolvido nesta passada.
- As 207 strings `Xbl` / 11 `Xal` são majoritariamente RTTI/type descriptors; o uso real passa por vftables e não foi seguido nesta etapa.
