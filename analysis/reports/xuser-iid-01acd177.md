# Interface `01ACD177-…` — mapa dos 17 thunks e ABI por slot

Data: 2026-12-10
Alvo: `Minecraft26.63GDK/Minecraft.Windows.exe`
SHA-256: `882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8`

Complementa [`xuser-addasync.md`](xuser-addasync.md). Aqui estão **todos** os
thunks que a varredura atribuiu ao GUID `01ACD177-91F9-4763-A38E-CCBB55CE32E0`,
a ABI medida de cada slot e o que é fato vs. hipótese.

Nada foi inferido de headers lembrados: a aridade e o tipo de retorno saem do
corpo de cada thunk (registradores/stack encaminhados e uso de `eax`/`al`).

## 1. Correção importante: um thunk não é do `01ACD177`

A varredura agrupa pelo **primeiro** GUID passado a `QueryApiImpl`. Um dos 17
thunks passa um **segundo GUID diferente**:

| thunk | slot | 1º GUID (rcx) | 2º GUID (rdx) | aridade |
|---|---|---|---|---|
| `0x14e936af0` | `0x18` | `01ACD177…` | **`CEF4FAC0-7676-4A94-A119-4C43F9EB5B74`** | 5 |

O `01ACD177` também tem um slot `0x18`, mas com **2** argumentos
(`0x14e936640`). Um mesmo slot de vtable não pode ter duas aridades; logo o
segundo GUID seleciona a interface e `CEF4FAC0` é uma interface separada,
dentro do mesmo API set. Consequência: `01ACD177` tem **16** thunks/slots e
`CEF4FAC0` tem **1**.

## 2. Os 17 thunks

Legenda: `args` = argumentos do usuário (o ponteiro da interface/`this` em
`rcx` não conta). Endereços no formato canônico do EXE (base `0x140000000`).

| slot | thunk | args | retorno | assinatura medida | chamadores (jogo) |
|---|---|---|---|---|---|
| `0x18` | `0x14e936640` | 2 | HRESULT | `(void*, void*)` | `0x140079b0e`, `0x141cfc6a0` |
| `0x20` | `0x14e9366c0` | 1 | **void** | `(void*)` | `0x14007cd0f`, `0x14008f0ba`, `0x14008f19e`, `0x140cf499c`, `0x140d0039e`, `0x1454d3265`, `0x1454e79b9` |
| `0x28` | `0x14e93671c` | 2 | HRESULT | `(void*, void*)` | `0x1400889f7` |
| `0x38` | `0x14e936794` | 2 | HRESULT | `(uint32_t, void*)` | `0x14007a882`, `0x140cdb709`, `0x141cfc6fe`, `0x141cfc901` |
| `0x40` | `0x14e93680c` | 2 | HRESULT | `(void*, void*)` | `0x140079ad4`, `0x14007cce3`, `0x140cf493e`, `0x141cfc750` |
| `0x48` | `0x14e93697c` | 2 | HRESULT | `(void*, void*)` | `0x141cfcb30`, `0x1454d2d59`, `0x1454e74e8` |
| `0x58` | `0x14e936884` | 2 | HRESULT | `(void*, void*)` | `0x14008f0a3`, `0x140cf495a`, `0x141cfcad0` |
| `0x60` | `0x14e9368fc` | 2 | HRESULT | `(void*, void*)` | `0x1454d2d44`, `0x1454e74cf` |
| `0x68` | `0x14e936a78` | 2 | HRESULT | `(void*, void*)` | `0x140cddc7d`, `0x141cfcd15` |
| `0x98` | `0x14e936b9c` | 2 | HRESULT | `(void*, void*)` | `0x141cfc990` |
| `0xa0` | `0x14e936c18` | 5 | HRESULT | `(void*, uint32_t, uint32_t, void*, void*)` | `0x141cfcdaf` |
| `0xb8` | `0x14e936cc4` | 9 | HRESULT | `(void*, uint32_t, void*, void*, void*, void*, void*, void*, void*)` | `0x141cfcbca` |
| `0xc0` | `0x14e936da4` | 2 | HRESULT | `(void*, void*)` | `0x141cfcca0` |
| `0xc8` | `0x14e936e20` | 5 | HRESULT | `(void*, uint64_t, void*, void*, void*)` | `0x141cfcc41` |
| `0x108` | `0x14e936ecc` | 4 | HRESULT | `(void*, void*, void*, void*)` | `0x141cfce18`, `0x1454def2d`, `0x1454dff58` |
| `0x110` | `0x14e936f70` | 2 | **bool** | `(void*, bool)` | `0x145538463`, `0x145538df9` |
| `0x18` (CEF4FAC0) | `0x14e936af0` | 5 | HRESULT | `(void*, uint32_t, void*, void*, void*)` | `0x141cfca70` |

Os 14 thunks chamados a partir de `0x141cfc690..0x141cfce29` são invocadores
minúsculos (33–93 bytes) de adaptadores `std::function` gerados a partir das
lambdas `XalApiWrapper` (ver §4). Os demais chamadores são o fluxo de sign-in
do jogo.

## 3. Métodos confirmados

Confirmação = o call site mostra a semântica e a aridade casa com a assinatura
pública conhecida.

| slot | API | Evidência |
|---|---|---|
| `0x20` | `XUserCloseHandle` | Único slot `(ptr)→void`. Chamado sempre que um handle está prestes a ser descartado: `0x140cf499c` fecha o handle recém-obtido por `0x40`; `0x140d0039e` fecha `[obj+0x90]` e zera o campo num destrutor; `0x1454d3265`/`0x1454e79b9` fazem o mesmo em limpeza de fluxo. |
| `0x38` | `XUserAddAsync` | `HRESULT(uint32_t options, XAsyncBlock*)`, call site `0x14007a882` com `options=1`; ver `xuser-addasync.md`. |
| `0x40` | `XUserAddResult` | Em `0x140cf4920`: `rcx = [r8]` (o `XAsyncBlock*`) e `rdx = &handle`; o slot preenche o handle, que depois é fechado por `0x20`. É o par resultado de `0x38`. |
| `0x58` | `XUserGetLocalId` / `XUserGetId` | Mesmo `0x140cf4920`: após `0x40`, chama `0x58(handle, &id)` e copia 8 bytes para o resultado; o handle novo é guardado em `[obj+0x90]`. A distinção entre os dois getters de 8 bytes não está provada. |

`0x58` fica como candidato no código (não em `KNOWN_METHODS`) por causa da
ambiguidade `XUserGetLocalId` × `XUserGetId`.

## 4. Candidatos (inferidos, **não** implementados)

A lista de métodos do wrapper vem dos nomes RTTI `XalApiWrapper::*` presentes no
EXE (`.?AV<lambda_N>@?0??<metodo>@XalApiWrapper@Social@@…`). O nome do método do
wrapper **não** é o nome da API, mas a assinatura mangled casa com a aridade
medida.

| slot | candidato | confiança | por quê |
|---|---|---|---|
| `0x18` | `XUserDuplicateHandle` | média | `HRESULT(handle, XUserHandle*)`, usado no caminho de resultado do add; a string `Failed to duplicate XUserHandle!` vive nesse fluxo. |
| `0x108` | `XUserRegisterForChangeEvent` | média | 4 ponteiros `(queue, context, callback, token*)`, igual a `XalApiWrapper::userRegisterChangeEventHandler`. |
| `0xb8` | `XUserGetTokenAndSignatureAsync` | média | 9 args `(user, u32, method, url, u32, headers, u32, body, async)`, exatamente a assinatura documentada. |
| `0xc8` | `XUserGetTokenAndSignatureResult` | média | 5 args `(async, size_t, buffer, data**, used*)`, casa exatamente. |
| `0x110` | `XUserUnregisterForChangeEvent` | média | `(token, wait)` chamado como `dl=1` em destrutores (`0x145538463`, `0x145538df9`); armazena o token em `[obj+0x70]`/`[obj+0x350]`. |

Slots **sem** candidato confiável (2 args `HRESULT`, mas a assinatura não
distingue `GetAgeGroup`/`GetId`/`DuplicateHandle`/`signOut...`):
`0x28`, `0x48`, `0x60`, `0x68`, `0x98`, `0xc0`; e `0xa0`
`(ptr,u32,u32,ptr,ptr)` cuja terceira posição é 32-bit (não bate com o
`size_t` de `XUserGetGamertag`). Esses **não** receberam nome.

## 5. Por que não registrar a vtable ainda

Registrar o IID inteiro faria os 16 slots resolverem e mudaria o caminho de
falha do jogo de `REGDB_E_CLASSNOTREG` para as respostas dos nossos stubs. Antes
disso é preciso decidir a semântica de cada slot; para `0x20`/`0x38`/`0x40` já
há evidência, mas os demais ainda não. O código registra a ABI medida
(`SLOT_ABI`) e mantém `IMPLEMENTED_VTABLES` vazio de propósito.

## 6. Ferramentas

- `objdump -d` sobre as faixas dos thunks (`exe-xbl-thunks.tsv`).
- `scripts/find-callers.py` (varredura `E8 rel32`) para os chamadores.
- `analysis/functions/Minecraft.Windows.exe.pdata.tsv` para delimitar funções.
- `strings`/RTTI para os nomes `XalApiWrapper` (lambdas `37..65`).
