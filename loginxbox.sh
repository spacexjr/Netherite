#!/bin/bash
# loginxbox.sh — Xbox Live authentication via the official Microsoft flow.
#
# Flow (all endpoints are official Microsoft/Xbox public endpoints):
#   1. OAuth 2.0 device code            login.microsoftonline.com
#   2. Xbox Live user token             user.auth.xboxlive.com
#   3. XSTS authorization               xsts.auth.xboxlive.com
#   4. Profile (XUID + gamertags)       profile.xboxlive.com
#
# Writes GAME_DIR/account.json with mode 0600. No identity field is invented:
# the XUID comes from the XSTS display claims and the gamertag from the
# profile endpoint. If the profile call fails the field stays null.
#
# Usage:
#   XBOX_CLIENT_ID=<azure-app-id> ./loginxbox.sh [--game-dir DIR] [--force]
#
# Requires: curl, jq.

set -euo pipefail
umask 077

GAME_DIR=""
FORCE=0
while [ $# -gt 0 ]; do
    case "$1" in
        --game-dir)
            [ $# -ge 2 ] || { echo "erro: --game-dir exige um valor" >&2; exit 2; }
            GAME_DIR="$2"
            shift 2
            ;;
        --force)
            FORCE=1
            shift
            ;;
        -h|--help)
            sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "erro: argumento desconhecido: $1" >&2
            exit 2
            ;;
    esac
done

if [ -z "$GAME_DIR" ]; then
    if [ -n "${NETHERITE_GAME_DIR:-}" ]; then
        GAME_DIR="$NETHERITE_GAME_DIR"
    elif [ -d "Minecraft26.63GDK" ]; then
        GAME_DIR="Minecraft26.63GDK"
    else
        GAME_DIR="."
    fi
fi

for dep in curl jq; do
    command -v "$dep" >/dev/null 2>&1 || {
        echo "erro: $dep não encontrado no PATH" >&2
        exit 1
    }
done

CLIENT_ID="${XBOX_CLIENT_ID:-}"
TENANT_ID="${XBOX_TENANT_ID:-consumers}"
SCOPES="${XBOX_SCOPES:-XboxLive.signin XboxLive.offline_access}"
RPS_USER="http://auth.xboxlive.com"
RPS_XSTS="http://xboxlive.com"
ACCOUNT_FILE="$GAME_DIR/account.json"

log() { printf '%s\n' "$*"; }
die() { printf 'erro: %s\n' "$*" >&2; exit 1; }

if [ -z "$CLIENT_ID" ]; then
    cat >&2 <<'EOF'
erro: XBOX_CLIENT_ID não configurado.

Registre um app público em https://portal.azure.com (Accounts in this
organizational directory / personal Microsoft accounts), adicione a permissão
delegada "Xbox Live" (XboxLive.signin, XboxLive.offline_access), habilite
"Allow public client flows" e execute:

    XBOX_CLIENT_ID=<application-id> ./loginxbox.sh
EOF
    exit 1
fi

if [ -f "$ACCOUNT_FILE" ] && [ "$FORCE" -ne 1 ]; then
    die "$ACCOUNT_FILE já existe; use --force para reautenticar (backup será feito)"
fi

json_post() {
    local url="$1" body="$2"
    curl --fail-with-body --silent --show-error \
        -H 'Content-Type: application/json' \
        -H 'Accept: application/json' \
        -X POST "$url" -d "$body"
}

log "========================================="
log "  Xbox Live — autenticação oficial"
log "========================================="
log ""
log "  game dir : $GAME_DIR"
log "  scopes   : $SCOPES"
log ""

# ---------------------------------------------------------------- device code
log "Solicitando device code..."
DEVICE_JSON=$(curl --fail-with-body --silent --show-error \
    -X POST "https://login.microsoftonline.com/${TENANT_ID}/oauth2/v2.0/device_code" \
    -d "client_id=${CLIENT_ID}" \
    -d "scope=${SCOPES}" \
    -d "grant_type=urn:ietf:params:oauth:grant-type:device_code") \
    || die "falha ao solicitar device code"

DEVICE_CODE=$(jq -r '.device_code // empty' <<<"$DEVICE_JSON")
USER_CODE=$(jq -r '.user_code // empty' <<<"$DEVICE_JSON")
VERIFY_URI=$(jq -r '.verification_uri // empty' <<<"$DEVICE_JSON")
EXPIRES_IN=$(jq -r '.expires_in // 900' <<<"$DEVICE_JSON")
INTERVAL=$(jq -r '.interval // 5' <<<"$DEVICE_JSON")

[ -n "$DEVICE_CODE" ] && [ -n "$USER_CODE" ] || die "resposta de device code inválida: $DEVICE_JSON"

log ""
log "  1. Abra:  $VERIFY_URI"
log "  2. Código: $USER_CODE"
log "  3. Autorize (expira em ${EXPIRES_IN}s)"
log ""

# -------------------------------------------------------------------- polling
DEADLINE=$(( $(date +%s) + EXPIRES_IN ))
TOKEN_JSON=""
while [ "$(date +%s)" -lt "$DEADLINE" ]; do
    RESPONSE=$(curl --silent --show-error \
        -X POST "https://login.microsoftonline.com/${TENANT_ID}/oauth2/v2.0/token" \
        -d "client_id=${CLIENT_ID}" \
        -d "grant_type=urn:ietf:params:oauth:grant-type:device_code" \
        -d "device_code=${DEVICE_CODE}") || die "falha de rede no polling"

    ERROR_CODE=$(jq -r '.error // empty' <<<"$RESPONSE")
    case "$ERROR_CODE" in
        "")
            TOKEN_JSON="$RESPONSE"
            break
            ;;
        authorization_pending)
            sleep "$INTERVAL"
            ;;
        slow_down)
            INTERVAL=$((INTERVAL + 5))
            log "  servidor pediu slow_down; intervalo agora ${INTERVAL}s"
            sleep "$INTERVAL"
            ;;
        expired_token)
            die "device code expirou; execute o script novamente"
            ;;
        access_denied)
            die "autorização negada pelo usuário"
            ;;
        *)
            die "erro do provedor: $(jq -r '.error_description // .error' <<<"$RESPONSE")"
            ;;
    esac
done
[ -n "$TOKEN_JSON" ] || die "tempo esgotado aguardando autorização"

ACCESS_TOKEN=$(jq -r '.access_token // empty' <<<"$TOKEN_JSON")
REFRESH_TOKEN=$(jq -r '.refresh_token // empty' <<<"$TOKEN_JSON")
EXPIRES_IN=$(jq -r '.expires_in // 3600' <<<"$TOKEN_JSON")
TOKEN_TYPE=$(jq -r '.token_type // "Bearer"' <<<"$TOKEN_JSON")
[ -n "$ACCESS_TOKEN" ] || die "token de acesso ausente na resposta"

log "✅ Token Microsoft obtido"

# --------------------------------------------------------- Xbox Live user token
log "Trocando token Microsoft por token Xbox Live..."
XBL_BODY=$(jq -n --arg rps "$RPS_USER" --arg ticket "d=${ACCESS_TOKEN}" '{
    Properties: { RpsTicket: $ticket, SiteName: "user.auth.xboxlive.com" },
    RelyingParty: $rps,
    TokenType: "JWT"
}')
XBL_JSON=$(json_post "https://user.auth.xboxlive.com/user/authenticate" "$XBL_BODY") \
    || die "falha na autenticação Xbox Live (user.auth.xboxlive.com)"
XBL_TOKEN=$(jq -r '.Token // empty' <<<"$XBL_JSON")
[ -n "$XBL_TOKEN" ] || die "resposta XBL sem Token: $XBL_JSON"

# ------------------------------------------------------------------------ XSTS
log "Autorizando via XSTS..."
XSTS_BODY=$(jq -n --arg rps "$RPS_XSTS" --arg tok "$XBL_TOKEN" '{
    Properties: { SandboxId: "RETAIL", UserTokens: [$tok] },
    RelyingParty: $rps,
    TokenType: "JWT"
}')
if ! XSTS_JSON=$(json_post "https://xsts.auth.xboxlive.com/xsts/authorize" "$XSTS_BODY"); then
    XERR=$(jq -r '.XErr // empty' <<<"${XSTS_JSON:-{\}}" 2>/dev/null || true)
    case "$XERR" in
        2148916233) die "esta conta Microsoft não possui perfil Xbox (crie um em xbox.com)" ;;
        2148916235) die "Xbox Live não está disponível na região desta conta" ;;
        2148916236|2148916237) die "verificação de adulto necessária (xbox.com)" ;;
        2148916238) die "conta infantil sem adulto na família (xbox.com)" ;;
        *) die "falha no XSTS (XErr=${XERR:-desconhecido})" ;;
    esac
fi
XSTS_TOKEN=$(jq -r '.Token // empty' <<<"$XSTS_JSON")
XUID=$(jq -r '.DisplayClaims.xui[0].xid // empty' <<<"$XSTS_JSON")
UH=$(jq -r '.DisplayClaims.xui[0].uhs // empty' <<<"$XSTS_JSON")
[ -n "$XSTS_TOKEN" ] && [ -n "$XUID" ] || die "resposta XSTS sem Token/XUID: $XSTS_JSON"
log "✅ XSTS ok — XUID $XUID"

# --------------------------------------------------------------------- profile
log "Obtendo perfil (gamertag)..."
GAMERTAG=""
MODERN_GAMERTAG=""
PICTURE_URL=""
if PROFILE_JSON=$(curl --fail-with-body --silent --show-error \
    -H "Authorization: XBL3.0 x=${UH};${XSTS_TOKEN}" \
    -H 'x-xbl-contract-version: 2' \
    -H 'Accept: application/json' \
    "https://profile.xboxlive.com/users/xuid(${XUID})/profile/settings?settings=Gamertag,ModernGamertag,GameDisplayPicRaw" 2>/dev/null); then
    GAMERTAG=$(jq -r '[.profileUsers[0].settings[]? | select(.id=="Gamertag") | .value][0] // empty' <<<"$PROFILE_JSON")
    MODERN_GAMERTAG=$(jq -r '[.profileUsers[0].settings[]? | select(.id=="ModernGamertag") | .value][0] // empty' <<<"$PROFILE_JSON")
    PICTURE_URL=$(jq -r '[.profileUsers[0].settings[]? | select(.id=="GameDisplayPicRaw") | .value][0] // empty' <<<"$PROFILE_JSON")
else
    log "⚠️  perfil indisponível; gamertag ficará null (XUID é real)"
fi

# -------------------------------------------------------------- account.json
mkdir -p "$GAME_DIR"
if [ -f "$ACCOUNT_FILE" ]; then
    BACKUP="${ACCOUNT_FILE}.bak-$(date -u +%Y%m%dT%H%M%SZ)"
    cp -p "$ACCOUNT_FILE" "$BACKUP"
    chmod 600 "$BACKUP"
    log "backup: $BACKUP"
fi

TMP_FILE=$(mktemp "${ACCOUNT_FILE}.XXXXXX")
cleanup() { rm -f "$TMP_FILE"; }
trap cleanup EXIT

jq -n \
    --arg status "authenticated" \
    --arg xuid "$XUID" \
    --arg gamertag "$GAMERTAG" \
    --arg modern "$MODERN_GAMERTAG" \
    --arg picture "$PICTURE_URL" \
    --arg uhs "$UH" \
    --arg access "$ACCESS_TOKEN" \
    --arg refresh "$REFRESH_TOKEN" \
    --arg token_type "$TOKEN_TYPE" \
    --argjson expires_in "$EXPIRES_IN" \
    --arg authenticated_at "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    '{
        status: $status,
        xuid: $xuid,
        gamertag: (if $gamertag == "" then null else $gamertag end),
        modern_gamertag: (if $modern == "" then null else $modern end),
        picture_url: (if $picture == "" then null else $picture end),
        xbl_user_hash: $uhs,
        access_token: $access,
        refresh_token: $refresh,
        token_type: $token_type,
        expires_in: $expires_in,
        authenticated_at: $authenticated_at
    }' > "$TMP_FILE"

chmod 600 "$TMP_FILE"
mv -f "$TMP_FILE" "$ACCOUNT_FILE"
trap - EXIT

log ""
log "========================================="
log "  Autenticado"
log "  XUID     : $XUID"
log "  Gamertag : ${GAMERTAG:-<indisponível>}"
log "  Arquivo  : $ACCOUNT_FILE (0600)"
log "========================================="
