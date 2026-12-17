# XUser — nomes recuperados via RTTI (strings do EXE)

Data: 2026-12-17
Alvo: `Minecraft26.63GDK/Minecraft.Windows.exe` (SHA-256 `882890ed…`)

Fonte: strings RTTI `XalApiWrapper::user*` e `XblApiWrapper::*` presentes em
`.rdata` do EXE, extraídas com `strings ... | grep`. Esses nomes são a
superfície real do wrapper que o jogo usa; o slot da vtable é mapeado pela
aridade medida em `analysis/reports/xuser-iid-01acd177.md`.

## Métodos XUser recuperados (XalApiWrapper)

| RTTI name | Aridade (RTTI) | Slot candidato | Confiança |
|---|---|---|---|
| `userCloseHandle` | 1 (void) | 0x20 | confirmado (XUserCloseHandle) |
| `userDuplicateHandle` | 2 (HRESULT) | 0x18 | Média (candidato) |
| `userGetId` | 2 (HRESULT) | 0x58 | Média (ambíguo com GetLocalId/GetAgeGroup) |
| `userGetLocalId` | 2 (HRESULT) | 0x58 | Média (ambíguo) |
| `userGetAgeGroup` | 2 (HRESULT) | 0x58 ou 0x48/0x60/0x68/0x98/0xc0 | Baixa |
| `userGetGamertag` | 5 (HRESULT) | 0xc8 | Baixa (tipos não verificados) |
| `userGetGamertagSize` | 2 (size_t) | nenhum (retorno não HRESULT) | — |
| `userCheckPrivilege` | 4 (HRESULT) | 0x108 ou 0xa0 | Baixa (tipos diferem) |
| `userRegisterChangeEventHandler` | 4 (HRESULT) | 0x108 | Média |
| `userIsGuest` | 1 (bool) | 0x110? (2 args) | não mapeado |
| `userGetTokenAndSignatureSilentlyAsync` | 3 (HRESULT) | nenhum slot com 3 args | não mapeado |
| `addUserWithUiResult` | 2 (HRESULT) | 0x40 (ou 0x38) | Baixa |
| `tryAddDefaultUserSilentlyResult` | 2 (HRESULT) | 0x40 (ou 0x38) | Baixa |
| `signOutUserAsync` | 2 (HRESULT) | 0x48/0x60/0x68/0x98/0xc0 | Baixa |

## Slots sem correspondência RTTI

Os slots de 1 argumento com retorno HRESULT (`0x28`, `0x48`, `0x60`,
`0x68`, `0x98`, `0xc0`) não têm método XUser correspondente nas strings RTTI
recuperadas. Permanecem sem nome. A aridade está medida e verificada, mas o
nome da API não pode ser inventado (AGENTS.md §5/§6).

## Conclusão

A superfície XUser tem 16 slots + 1 slot da interface oculta `CEF4FAC0`.
Apenas 3 estão confirmados (`XUserAddAsync`, `XUserAddResult`,
`XUserCloseHandle`). Os demais são candidatos inferidos, agora com nomes RTTI
para 14 métodos (nem todos mapeáveis a um slot único por aridade).
