# `XUserAddAsync` — call site, IID e vtable slot

Data: 2026-12-10
Alvo: `Minecraft26.63GDK/Minecraft.Windows.exe`
SHA-256: `882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8`

Este é o item que faltava para a Fase 4.2: localizar o `XUserAddAsync` real
**antes** de escrever qualquer assinatura. Tudo abaixo é medido no binário, não
inferido de headers de memória.

## Resultado

| Item | Valor |
|---|---|
| API | `XUserAddAsync` |
| Thunk estático (função no EXE) | `0x14e936794` (0x30 bytes: `0x14e936794..0x14e9367c4`) |
| IID da API set | `01ACD177-91F9-4763-A38E-CCBB55CE32E0` |
| Slot da vtable | `0x38` (byte offset em `obj->vtbl`) |
| Assinatura (Win64) | `HRESULT XUserAddAsync(uint32_t options, XAsyncBlock *async)` |
| Call site | `0x14007a882`, dentro de `FUN_14007a7e0` (`0x14007a7e0..0x14007d04d`) |
| `options` passado pelo jogo | `1` |
| `XAsyncBlock` | `0x1528c1060` (0x38 bytes zerados antes do add) |
| Flag de estado do add | `0x1528c1098` (`0` = nunca, `1` = em andamento, `2` = concluído) |

## 1. O thunk `0x14e936794` é `XUserAddAsync`

Desmontagem (`objdump -d`):

```asm
14e936794: mov    %rsp,%rax
...
14e9367ac: mov    %rdx,%rdi          ; arg2 = async block
14e9367af: mov    %ecx,%esi          ; arg1 = options (32 bits)
...
14e9367ba: lea    0x14eec8130,%rcx   ; IID 01ACD177-91F9-4763-A38E-CCBB55CE32E0
14e9367c1: mov    %rcx,%rdx
14e9367c4: call   0x14e9365ac        ; QueryApiImpl(IID, IID, &obj)
...
14e9367cf: mov    0x50(%rsp),%rcx    ; obj
14e9367d4: mov    (%rcx),%rax        ; obj->vtbl
14e9367d7: mov    %rdi,%r8           ; 3º argumento = async
14e9367da: mov    %esi,%edx          ; 2º argumento = options
14e9367dc: mov    0x38(%rax),%rax    ; vtbl[0x38]
14e9367e0: call   0x14eea64d0
...
14e9367ec: mov    (%rcx),%rax
14e9367ef: mov    0x10(%rax),%rax    ; Release = vtbl[0x10]
14e9367f3: call   0x14eea64d0
14e9367f8: mov    %ebx,%eax          ; retorna HRESULT
```

Ou seja: o thunk recebe `(options, async)`, resolve a API set pelo IID
`01ACD177…`, chama o método no slot **`0x38`** e faz `Release` no slot `0x10`.
O modelo é o mesmo COM-like documentado em
`exe-gdk-decompilation.md` §9.3 para o `QueryApiImpl`.

## 2. O jogo chama `XUserAddAsync` em `0x14007a882`

Trecho de `FUN_14007a7e0`:

```asm
14007a7e0: push %rbp ...                 ; começo da função (10.349 bytes)
14007a81e: movabs $0x424544524f434b21,%rax
14007a828: mov    %rax,0x1528cc480
14007a82f: call   0x14e93662c           ; XGameRuntimeInitialize(0, NULL)
14007a834: test   %eax,%eax
14007a836: js     0x14007c8fa           ; falha de inicialização do runtime
...
14007a83c: cmpb   $0x0,0x1528c1098     ; add já em andamento?
14007a84a: jne    0x14007a88f
14007a84c: xorps  %xmm0,%xmm0
14007a84f: movups %xmm0,0x1528c1080     ; zera o XAsyncBlock (0x1528c1060..0x1528c1098)
14007a856: movups %xmm0,0x1528c1070
14007a85d: movups %xmm0,0x1528c1060
14007a864: movq   $0x0,0x1528c1090
14007a86f: lea    0x1528c1060,%rdx      ; arg2 = &XAsyncBlock
14007a876: movb   $0x1,0x1528c1098      ; estado = "add em andamento"
14007a87d: mov    $0x1,%ecx             ; options = 1
14007a882: call   0x14e936794           ; XUserAddAsync(options, async)
14007a887: test   %eax,%eax
14007a889: js     0x14007b0c1           ; falha do add
```

O `call 0x14e93662c` é um tail-call para `XGameRuntimeInitialize`:

```asm
14e93662c: xor %edx,%edx
14e93662e: xor %ecx,%ecx
14e936630: jmp 0x14e938e54   ; XGameRuntimeInitialize(0, NULL)
```

Isso confirma o padrão do GDK: primeiro `XGameRuntimeInitialize`, depois
`XUserAddAsync`.

## 3. O resultado do add (`FUN_140079a70`)

`FUN_140079a70` (`0x140079a70..0x140079c1f`, 431 bytes) é o **caminho de
conclusão/resultado** do add e é onde vivem as strings de erro. Máquina de
estados sobre `0x1528c1098`:

| estado | caminho | erro se falhar |
|---|---|---|
| `0` | nunca iniciou | `0x140079c20` |
| `1` | add pendente | `0x140079da0` / `0x140079f20` |
| `2` | add concluído | `0x140079f20` |
| outro | inválido | `0x14007a0a0` — *"Call for XUserAddAsync either missed or failed!"* |

Chamadas internas do helper, todas por thunk:

| thunk | IID | slot | leitura |
|---|---|---|---|
| `0x14e9362e0` | `073B7DCB-1FCF-4030-94BE-E3C9EB623428` | `0x18` | `XAsyncGetStatus(async, wait=1)` |
| `0x14e93680c` | `01ACD177-91F9-4763-A38E-CCBB55CE32E0` | `0x40` | extrai o resultado do `XAsyncBlock` |
| `0x14e936640` | `01ACD177-91F9-4763-A38E-CCBB55CE32E0` | `0x18` | obtém/duplica o `XUserHandle` |

Os três builders de erro correspondem às strings já catalogadas:

| endereço | string |
|---|---|
| `0x140079f20` | `Failed to retrieve XUserHandle from the XAsyncBlock!` |
| `0x14007a0a0` | `Call for XUserAddAsync either missed or failed!` |
| `0x14007a220` | `Failed to duplicate XUserHandle!` |

`FUN_140079a70` é chamado por dois pontos do jogo (varredura `E8 rel32`):

- `0x1400801e1`, dentro de `FUN_14007f2c0` (`0x14007f2c0..0x14008128d`);
- `0x14008ef5c`, dentro de `FUN_14008e5b0` (`0x14008e5b0..0x140090021`).

## 4. O que isso prova e o que não prova

Provado:

- `XUserAddAsync` é um thunk estático em `0x14e936794`, com assinatura de
  dois argumentos `(uint32_t options, XAsyncBlock *async)` e retorno `HRESULT`.
- Ele despacha pela API set `01ACD177-91F9-4763-A38E-CCBB55CE32E0`, no slot
  `0x38`.
- O jogo o chama em `0x14007a882` com `options = 1` e um `XAsyncBlock`
  estático em `0x1528c1060`, depois de `XGameRuntimeInitialize`.
- O resultado é consumido por `FUN_140079a70` via `XAsyncGetStatus` e dois
  métodos do mesmo IID (`0x40` e `0x18`).

Não provado (por isso não foi implementado):

- O **nome** da interface `01ACD177…`. Só um método está confirmado
  (`XUserAddAsync`); chamá-la de "XUser" é inferência a partir das strings de
  erro, não um símbolo lido do binário.
- As assinaturas dos slots `0x18` e `0x40` do mesmo IID. `0x18` parece obter o
  handle e `0x40` parece ler o resultado do `XAsyncBlock`, mas os nomes
  `XUserAddResult`/`XUserGetHandle` **não** estão confirmados.
- O conteúdo do `XAsyncBlock` além do tamanho observado (`0x38` bytes).
- A implementação real do add: o corpo de `XUserAddAsync` está no API set que
  vem de `xgameruntime.dll` (ausente), não no EXE. O thunk só faz a ponte.

## 5. Consequência para o port

Já existe evidência suficiente para registrar a vtable do IID `01ACD177…` e
implementar o slot `0x38` como `E_NOTIMPL` explícito (`0x80004001`) — nunca
como sucesso falso. A vtable **não** foi registrada nesta etapa de propósito:
registrar o IID inteiro faria os outros 16 thunks (slots `0x18`, `0x20`,
`0x28`, `0x40`, `0x48`, `0x58`, `0x60`, `0x68`, `0x98`, `0xa0`, `0xb8`,
`0xc0`, `0xc8`, `0x108`, `0x110`) também resolverem, mudando o caminho de
falha do jogo de `REGDB_E_CLASSNOTREG` para `E_NOTIMPL` sem que suas
assinaturas estejam confirmadas. O próximo passo correto é mapear cada um
desses slots a um símbolo antes de registrar o IID.

## 6. Ferramentas usadas

- `scripts/find-callers.py` — varredura determinística de `E8 rel32`
  (independente do Ghidra) para achar chamadores de `FUN_140079a70`.
- `scripts/find-rip-refs.py` — refs RIP-relativas para os globais
  `0x1528c1060` / `0x1528c1098`.
- `objdump -d` para o desmonte; `analysis/functions/Minecraft.Windows.exe.pdata.tsv`
  para delimitar as funções.
- `analysis/reports/exe-xbl-thunks.tsv` — mapa thunk → IID → slot.
