# ADR 0007 — Autenticação Microsoft/Xbox no backend Rust

- Status: Implementado no CLI; script legado removido; validado com Client ID próprio (login + entitlements OK)
- Data: 2026-12-12

## Contexto

O fluxo legado em `loginxbox.sh` usa OAuth 2.0 Device Code (`consumers` por padrão), `user.auth.xboxlive.com`, `xsts.auth.xboxlive.com` e `profile.xboxlive.com`.

O `account.json` legado contém `status`, `xuid`, `gamertag`, `modern_gamertag`, `picture_url`, `xbl_user_hash`, `access_token`, `refresh_token`, `token_type`, `expires_in` e `authenticated_at`.

A migração para Rust busca manter compatibilidade com o armazenamento legado, implementar autenticação Microsoft/Xbox no próprio CLI e preparar a integração futura com as APIs XUser/Xbl exigidas pelo jogo.

## Decisão

A implementação de rede fica em `crates/xbox-auth`; o CLI apenas invoca o crate.

O fluxo implementado é:

Microsoft Device Code → XBL user token → XSTS token → perfil Xbox → Minecraft Services login → entitlements → perfil Minecraft.

O `identityToken` enviado ao Minecraft Services utiliza o token XSTS (`XBL3.0 x=<uhs>;<xsts>`), não o token XBL user.

O Client ID é configurável. O Tenant/Directory ID do aplicativo Netherite é `60a74a78-9e2a-4551-a59f-b1f32f82e98d`. A authority padrão é `consumers`, configurável por `NETHERITE_XBOX_AUTHORITY`, por exemplo `common` ou `organizations`, para cenários compatíveis. O Tenant ID não é tratado como authority. Não há client secret.

`GAME_DIR/account.json` continua sendo o arquivo canônico. Para compatibilidade, os campos da conta ativa permanecem na raiz do objeto. A extensão `accounts` e `active_xuid` habilita múltiplas contas. Uma conta legada sem essas chaves é lida como registro de uma conta e só é convertida na próxima gravação.

A gravação é atômica e aplica permissões 0600 ao arquivo e 0700 ao diretório de credenciais em Unix.

O logout remove apenas a conta ativa do armazenamento local e seleciona outra conta remanescente, se houver.

## Estado da implementação e validação

- O backend `crates/xbox-auth` implementa o fluxo Microsoft/XBL/XSTS/Minecraft Services, refresh, perfil, entitlements e armazenamento multi-conta.
- Os comandos `login`, `refresh`, `session`, `accounts` e `logout` estão ligados ao crate Rust.
- O refresh reconstrói XBL, XSTS e Minecraft Services; o refresh token anterior é preservado quando não há rotação na resposta.
- `accounts --use <XUID>` seleciona uma conta. Listagens não exibem tokens.
- O registro mantém os campos legados na raiz e adiciona dados de expiração, token Minecraft, entitlements e perfil Minecraft.
- O workspace passou por `cargo check --workspace`.
- A suíte `cargo test --workspace` registrou 113 testes aprovados, 4 ignorados e nenhum falho.
- Uma autenticação real foi concluída com um Client ID alternativo, retornando perfil Xbox, XUID, perfil Minecraft e entitlements.
- O Client ID próprio do Netherite (`8702ad77-3ea5-473d-89b3-32c87434f38a`) foi validado com sucesso: login Microsoft/Xbox/Minecraft Services concluído e entitlements (game_minecraft, game_minecraft_bedrock) obtidos.
- `loginxbox.sh` foi removido por decisão do projeto; o CLI Rust é a única interface de autenticação. Essa remoção não altera o estado da validação externa.

A validação com Client ID alternativo comprova que o fluxo de autenticação implementado consegue completar as etapas externas naquele cenário. Ela não comprova que o Client ID próprio esteja autorizado, nem que as APIs GDK do jogo estejam integradas.

## Compatibilidade e segurança

- Tokens XBL/XSTS transitórios não são persistidos como substitutos da sessão de jogo.
- O `account.json` contém credenciais sensíveis e deve permanecer protegido pelas permissões Unix definidas nesta decisão.
- Logs e listagens não devem expor access tokens, refresh tokens ou outros segredos.
- O uso de Client IDs de terceiros não é autorizado por esta decisão. O projeto deve utilizar um aplicativo próprio ou outro Client ID cujo uso tenha sido expressamente autorizado.

## Consequências e pendências

- A autenticação Microsoft/Xbox no backend Rust está implementada e possui testes automatizados.
- A validação externa com Client ID alternativo comprovou o fluxo ponta a ponta nesse cenário; não comprova autorização do Client ID próprio.
- A validação com o Client ID próprio continua bloqueada por HTTP 403 em Minecraft Services launcher login. A implementação Rust está integrada ao CLI e o script legado foi removido, mas a validação externa do aplicativo próprio permanece pendente.
- A aprovação do Client ID próprio depende da análise do aplicativo pela Microsoft.
- Browser/PKCE não faz parte desta entrega.
- Revogação remota de tokens não faz parte desta entrega.
- Conquistas, multiplayer e sessões GDK dependem das interfaces XUser/Xbl no `gdk-runtime`; não são simulados pelo crate de autenticação.
- O GDK exige `XUserGetTokenAndSignatureUtf16Async` para obter token e assinatura adequados às requisições Xbox Services. O token XSTS obtido no login não é substituto genérico dessa API.
- As vtables e os métodos XUser/Xbl ainda precisam de implementação e validação funcional no runtime.

## Referência técnica

- Microsoft Learn — [Xbox services authentication for title services](https://learn.microsoft.com/en-us/xbox/gdk/docs/services/fundamentals/s2s-auth-calls/service-authentication/live-title-service-authentication?view=gdk-2604).
- Evidências e limitações da integração GDK: `analysis/reports/`, `docs/limitations.md` e `TODO.md`.
