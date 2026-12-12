# Validação da autenticação Microsoft / Xbox / Minecraft

Este documento separa testes locais determinísticos de validação com os serviços externos. Nenhum teste local substitui um login real.

## Pré-requisitos

- Rust/Cargo compatíveis com `rust-version = 1.75` ou superior.
- Conectividade HTTPS com Microsoft, Xbox Live e Minecraft Services.
- App registration público configurado para permitir public client flows e as permissões delegadas `XboxLive.signin` e `XboxLive.offline_access`; o pedido OAuth também inclui `offline_access` para solicitar refresh token.
- O fluxo Device Code deve seguir o protocolo Microsoft: polling no mesmo tenant/authority, respeitando `interval`, `authorization_pending`, `slow_down` e expiração.
- Conta Microsoft com perfil Xbox e entitlement de Minecraft para PC/Bedrock.
- Não configurar client secret; o cliente é público.

## Build e testes locais

```bash
cargo check -p xbox-auth
cargo test -p xbox-auth
cargo fmt --check
cargo clippy -p xbox-auth --all-targets -- -D warnings
cargo test --workspace
```

O `Cargo.lock` deve ser atualizado pelo Cargo no primeiro `cargo check`; não editar manualmente o lockfile para inventar versões transitivas.

## Teste externo manual

Use uma pasta de jogo ou diretório temporário controlado:

```bash
export NETHERITE_GAME_DIR="$PWD/tmp/auth-game-dir"
export NETHERITE_XBOX_AUTHORITY=consumers
cargo run -p netherite -- login
cargo run -p netherite -- accounts --current
cargo run -p netherite -- session
cargo run -p netherite -- refresh
cargo run -p netherite -- logout
```

Confirme que:

1. Device Code é exibido e a autorização ocorre no domínio Microsoft indicado pelo endpoint.
2. O login falha explicitamente se XBL/XSTS/Minecraft Services recusarem a conta.
3. Uma resposta de entitlements vazia não é apresentada como licença válida.
4. O perfil Minecraft contém ID e nome retornados pelo serviço.
5. `refresh` reconstrói XBL, XSTS e Minecraft Services e persiste a rotação do refresh token quando fornecida.
6. `session` renova tokens quando a expiração Minecraft ou XSTS está a menos de 60 segundos.
7. `accounts` não imprime access tokens, refresh tokens, XBL tokens ou XSTS tokens.
8. `logout` remove a conta ativa localmente, preserva as demais e não declara revogação remota.

## Verificação de permissões e migração

```bash
stat -c '%a %n' "$NETHERITE_GAME_DIR"/account.json
find "$NETHERITE_GAME_DIR" -maxdepth 1 -name 'account.json.bak-*' -exec stat -c '%a %n' {} \;
```

O esperado em Unix é diretório 0700 e arquivo/backup 0600. Teste também a leitura de um `account.json` legado antes de permitir que uma gravação o migre para o registry multi-conta.

## Integração GDK ainda pendente

A autenticação Microsoft/Xbox/Minecraft não implementa automaticamente as APIs Xbox Services chamadas pelo executável. O runtime deve recuperar e implementar as assinaturas/ABI reais de XUser/Xbl. Para chamadas de serviço do título, o GDK documenta `XUserGetTokenAndSignatureUtf16Async` como caminho para obter token XSTS válido e assinatura antes de cada requisição; não reutilize o XSTS temporário do fluxo de login como substituto genérico. Conquistas, multiplayer, sessões e chamadas Xbl só podem ser marcados como concluídos após testes de ABI e integração com o título.

## Estado registrado nesta branch

O ADR 0007 registra `cargo check --workspace`, 113 testes aprovados, 4 ignorados e um login real completo com Client ID alternativo. O Client ID próprio do Netherite recebeu HTTP 403 na etapa Minecraft Services launcher login. Portanto, o backend e a integração CLI estão implementados, mas a validação externa com o aplicativo próprio continua pendente. Não confundir o sucesso com Client ID alternativo com autorização do Client ID do projeto.

## Critério de conclusão e remoção do legado

Não remover `loginxbox.sh` nem marcar a migração como totalmente validada até que build e testes locais estejam verdes, o login externo funcione com o Client ID próprio e entitlement real, refresh/rotação e `session` tenham sido verificados, o formato legado tenha sido migrado sem perda e as permissões estejam comprovadas. Após esses critérios e confirmação de paridade funcional, remover o script e todas as referências restantes a ele. A compatibilidade com APIs XUser/Xbl do jogo é uma validação separada.

## Referências de protocolo

- Microsoft Learn, [OAuth 2.0 device authorization grant](https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-device-code): endpoints `/devicecode` e `/token`, polling e refresh tokens.
- Microsoft Learn, [Xbox services authentication for title services](https://learn.microsoft.com/en-us/xbox/gdk/docs/services/fundamentals/s2s-auth-calls/service-authentication/live-title-service-authentication?view=gdk-2604): `XUserGetTokenAndSignatureUtf16Async` e assinatura de requisições de serviços do título.
- Minecraft Services `login_with_xbox` usa `identityToken` no formato `XBL3.0 x=<uhs>;<XSTS token>`; ver [Mojang API reference community documentation](https://minecraft.wiki/w/Mojang_API).
