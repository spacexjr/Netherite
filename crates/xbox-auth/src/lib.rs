//! Official Microsoft OAuth → Xbox Live → XSTS → Minecraft Services integration.
//! Tokens are stored only in GAME_DIR/account.json using atomic writes and
//! restrictive Unix permissions. No credentials are logged or synthesized.

use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fmt,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const DEFAULT_CLIENT_ID: &str = "8702ad77-3ea5-473d-89b3-32c87434f38a";
const DEFAULT_AUTHORITY: &str = "consumers";
/// Directory ID of the registered public client; it is not an OAuth authority.
pub const DEFAULT_DIRECTORY_TENANT_ID: &str = "60a74a78-9e2a-4551-a59f-b1f32f82e98d";
const SCOPES: &str = "xboxlive.signin xboxlive.offline_access";
const XBOX_USER_AUTH: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_AUTH: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MINECRAFT_LOGIN: &str = "https://api.minecraftservices.com/launcher/login";
const MINECRAFT_ENTITLEMENTS: &str = "https://api.minecraftservices.com/entitlements/mcstore";
const MINECRAFT_PROFILE: &str = "https://api.minecraftservices.com/minecraft/profile";
/// Identify Netherite explicitly on Minecraft Services requests.
const MINECRAFT_SERVICES_USER_AGENT: &str = "Netherite/0.1 (Minecraft Services)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthStatus {
    NaoAutenticado,
    DeviceCodeEnviado,
    Autenticando,
    Sucesso,
    Falha,
    TokenExpirado,
    Logout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct XboxProfile {
    pub xuid: String,
    pub gamertag: Option<String>,
    pub modern_gamertag: Option<String>,
    pub picture_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub token_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthResult {
    pub status: AuthStatus,
    pub profile: Option<XboxProfile>,
    pub token: Option<TokenInfo>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCodeChallenge {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Debug)]
pub enum AuthError {
    Io(std::io::Error),
    Http(String),
    InvalidResponse(&'static str),
    InvalidToken(&'static str),
    MissingScope(String),
    MissingField(&'static str),
    NoMinecraftEntitlement,
    AccountNotFound,
    NoActiveAccount,
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O: {e}"),
            Self::Http(e) => write!(f, "falha HTTP/autenticação: {e}"),
            Self::InvalidResponse(s) => write!(f, "resposta inválida: {s}"),
            Self::InvalidToken(s) => write!(f, "token inválido: {s}"),
            Self::MissingScope(s) => write!(f, "escopo ausente: {s}"),
            Self::MissingField(s) => write!(f, "campo ausente: {s}"),
            Self::NoMinecraftEntitlement => write!(f, "a conta Xbox autenticou, mas não possui entitlement de Minecraft retornado por Minecraft Services"),
            Self::AccountNotFound => write!(f, "conta não encontrada"),
            Self::NoActiveAccount => write!(f, "não há conta ativa"),
        }
    }
}
impl std::error::Error for AuthError {}
impl From<std::io::Error> for AuthError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// The legacy fields stay at the JSON root. New fields are optional/defaulted
/// so existing account.json files remain readable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub status: String,
    pub xuid: String,
    pub gamertag: Option<String>,
    pub modern_gamertag: Option<String>,
    pub picture_url: Option<String>,
    pub xbl_user_hash: String,
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub authenticated_at: String,
    #[serde(default)]
    pub authority: String,
    #[serde(default)]
    pub access_token_expires_at: u64,
    #[serde(default)]
    pub xbox_expires_at: u64,
    #[serde(default)]
    pub minecraft_access_token: Option<String>,
    #[serde(default)]
    pub minecraft_expires_in: Option<u64>,
    #[serde(default)]
    pub minecraft_expires_at: Option<u64>,
    #[serde(default)]
    pub entitlements: Option<Vec<String>>,
    #[serde(default)]
    pub minecraft_profile_id: Option<String>,
    #[serde(default)]
    pub minecraft_profile_name: Option<String>,
}

impl Account {
    pub fn profile(&self) -> XboxProfile {
        XboxProfile {
            xuid: self.xuid.clone(),
            gamertag: self.gamertag.clone(),
            modern_gamertag: self.modern_gamertag.clone(),
            picture_url: self.picture_url.clone(),
        }
    }
    pub fn minecraft_owned(&self) -> bool {
        self.entitlements.as_ref().is_some_and(|v| !v.is_empty())
    }
    pub fn xbox_session_valid(&self) -> bool {
        self.xbox_expires_at > unix_now().saturating_add(60)
    }
    pub fn minecraft_session_valid(&self) -> bool {
        self.minecraft_access_token
            .as_ref()
            .is_some_and(|t| !t.is_empty())
            && self
                .minecraft_expires_at
                .is_some_and(|expiry| expiry > unix_now().saturating_add(60))
            && self.xbox_session_valid()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountRegistry {
    #[serde(default)]
    pub active_xuid: Option<String>,
    #[serde(default)]
    pub accounts: Vec<Account>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountSummary {
    pub xuid: String,
    pub gamertag: Option<String>,
    pub minecraft_profile_name: Option<String>,
    pub minecraft_owned: bool,
    pub active: bool,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn client() -> Result<Client, AuthError> {
    Client::builder()
        .user_agent("Netherite/0.1 (Microsoft Xbox authentication)")
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| AuthError::Http(e.to_string()))
}
fn endpoint_error(v: &Value) -> String {
    v.get("error_description")
        .or_else(|| v.get("Message"))
        .or_else(|| v.get("message"))
        .or_else(|| v.get("error"))
        .and_then(Value::as_str)
        .unwrap_or("provedor recusou a solicitação")
        .to_owned()
}

fn response_json(r: reqwest::blocking::Response, label: &'static str) -> Result<Value, AuthError> {
    let status = r.status();

    let body: Value = r.json().map_err(|_| AuthError::InvalidResponse(label))?;

    if !status.is_success() {
        let xerr = body.get("XErr").and_then(Value::as_u64).unwrap_or(0);
        let detail = match xerr {
            2148916233 => "conta sem perfil Xbox",
            2148916235 => "Xbox Live indisponível na região",
            2148916236 | 2148916237 => "verificação/restrição de idade",
            2148916238 => "conta infantil sem adulto na família",
            _ => "provedor recusou a autenticação",
        };

        // Include only the provider's error response, never request headers
        // or credentials. This is essential for diagnosing Minecraft 401/403.
        let provider_detail = [
            "errorMessage",
            "error",
            "message",
            "Message",
            "path",
            "reason",
        ]
        .iter()
        .filter_map(|key| {
            body.get(*key)
                .and_then(Value::as_str)
                .map(|v| format!("{key}={v}"))
        })
        .collect::<Vec<_>>()
        .join("; ");
        let xerr_detail = if xerr != 0 {
            format!("; XErr={xerr}")
        } else {
            String::new()
        };
        let provider_detail = if provider_detail.is_empty() {
            String::new()
        } else {
            format!("; resposta: {provider_detail}")
        };

        return Err(AuthError::Http(format!(
            "etapa: {label}; {detail}; HTTP {}{xerr_detail}{provider_detail}",
            status.as_u16()
        )));
    }

    Ok(body)
}

fn post_form(
    c: &Client,
    url: &str,
    form: &[(&str, &str)],
    label: &'static str,
) -> Result<Value, AuthError> {
    let r = c
        .post(url)
        .form(form)
        .send()
        .map_err(|e| AuthError::Http(e.to_string()))?;
    response_json(r, label)
}
/// Xbox REST authentication endpoints require an explicit contract version.
fn post_xbox_json(
    c: &Client,
    url: &str,
    body: Value,
    label: &'static str,
) -> Result<Value, AuthError> {
    let r = c
        .post(url)
        .header("Accept", "application/json")
        .header("x-xbl-contract-version", "1")
        .json(&body)
        .send()
        .map_err(|e| AuthError::Http(e.to_string()))?;
    response_json(r, label)
}
fn str_field<'a>(v: &'a Value, key: &'static str) -> Result<&'a str, AuthError> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or(AuthError::MissingField(key))
}

pub fn begin_device_code(
    client_id: &str,
    authority: &str,
    scopes: &[&str],
) -> Result<DeviceCodeChallenge, AuthError> {
    let c = client()?;
    let scope = if scopes.is_empty() {
        SCOPES.to_owned()
    } else {
        scopes.join(" ")
    };
    let url = format!("https://login.microsoftonline.com/{authority}/oauth2/v2.0/devicecode");
    let v = post_form(
        &c,
        &url,
        &[("client_id", client_id), ("scope", &scope)],
        "Microsoft device-code response",
    )?;
    Ok(DeviceCodeChallenge {
        device_code: str_field(&v, "device_code")?.into(),
        user_code: str_field(&v, "user_code")?.into(),
        verification_uri: v
            .get("verification_uri")
            .or_else(|| v.get("verification_url"))
            .and_then(Value::as_str)
            .ok_or(AuthError::MissingField("verification_uri"))?
            .into(),
        expires_in: v.get("expires_in").and_then(Value::as_u64).unwrap_or(900),
        interval: v.get("interval").and_then(Value::as_u64).unwrap_or(5),
    })
}

fn poll_device_code(
    ch: &DeviceCodeChallenge,
    client_id: &str,
    authority: &str,
) -> Result<TokenInfo, AuthError> {
    let c = client()?;
    let url = format!("https://login.microsoftonline.com/{authority}/oauth2/v2.0/token");
    let start = Instant::now();
    let mut interval = ch.interval.max(1);
    loop {
        if start.elapsed().as_secs() >= ch.expires_in {
            return Err(AuthError::Http("device code expirou".into()));
        }
        let r = c
            .post(&url)
            .form(&[
                ("client_id", client_id),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", ch.device_code.as_str()),
            ])
            .send()
            .map_err(|e| AuthError::Http(e.to_string()))?;
        let status = r.status();
        let v: Value = r
            .json()
            .map_err(|_| AuthError::InvalidResponse("Microsoft token polling"))?;
        if status.is_success() && v.get("access_token").is_some() {
            return token_info(&v);
        }
        match v.get("error").and_then(Value::as_str).unwrap_or("") {
            "authorization_pending" => {}
            "slow_down" => interval = interval.saturating_add(5),
            "authorization_declined" | "access_denied" => {
                return Err(AuthError::Http("autorização negada pelo usuário".into()))
            }
            "expired_token" => return Err(AuthError::Http("device code expirou".into())),
            _ => return Err(AuthError::Http(endpoint_error(&v))),
        }
        thread::sleep(Duration::from_secs(interval));
    }
}
fn token_info(v: &Value) -> Result<TokenInfo, AuthError> {
    Ok(TokenInfo {
        access_token: str_field(v, "access_token")?.into(),
        // Microsoft may omit a replacement refresh token; callers retain the old one.
        refresh_token: v
            .get("refresh_token")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        expires_in: v.get("expires_in").and_then(Value::as_u64).unwrap_or(3600),
        token_type: v
            .get("token_type")
            .and_then(Value::as_str)
            .unwrap_or("Bearer")
            .into(),
    })
}

pub fn refresh_token(refresh: &str, client_id: &str) -> Result<TokenInfo, AuthError> {
    refresh_token_for_authority(refresh, client_id, &configured_authority())
}
fn refresh_token_for_authority(
    refresh: &str,
    client_id: &str,
    authority: &str,
) -> Result<TokenInfo, AuthError> {
    let c = client()?;
    let url = format!("https://login.microsoftonline.com/{authority}/oauth2/v2.0/token");
    let v = post_form(
        &c,
        &url,
        &[
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh),
            ("scope", SCOPES),
        ],
        "Microsoft refresh-token response",
    )?;
    token_info(&v)
}

struct XboxTokens {
    profile: XboxProfile,
    user_hash: String,
    minecraft_user_hash: String,
    minecraft_xsts_token: String,
    expires_at: u64,
}
fn xsts_expiration(response: &Value) -> Result<u64, AuthError> {
    response
        .get("NotAfter")
        .and_then(Value::as_str)
        .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.timestamp().max(0) as u64)
        .ok_or(AuthError::InvalidResponse("XSTS NotAfter expiration"))
}
fn xbox_chain(ms_token: &str) -> Result<XboxTokens, AuthError> {
    let c = client()?;
    let user = post_xbox_json(
        &c,
        XBOX_USER_AUTH,
        json!({
            "Properties": { "AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={ms_token}") },
            "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT"
        }),
        "Xbox Live user-auth response",
    )?;
    let user_token = str_field(&user, "Token")?.to_owned();
    let xsts = post_xbox_json(
        &c,
        XSTS_AUTH,
        json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [&user_token] },
            "RelyingParty": "http://xboxlive.com", "TokenType": "JWT"
        }),
        "Xbox XSTS response",
    )?;
    let xsts_token = str_field(&xsts, "Token")?.to_owned();
    let expires_at = xsts_expiration(&xsts)?;

    // Minecraft Services requires an XSTS token issued for its own relying party.
    // Keep the xboxlive.com token above for Xbox profile requests.
    let minecraft_xsts = post_xbox_json(
        &c,
        XSTS_AUTH,
        json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [&user_token] },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }),
        "Minecraft XSTS response",
    )?;
    let minecraft_xsts_token = str_field(&minecraft_xsts, "Token")?.to_owned();

    let xui = xsts
        .pointer("/DisplayClaims/xui/0")
        .ok_or(AuthError::InvalidResponse("XSTS DisplayClaims"))?;
    let xuid = str_field(xui, "xid")?.to_owned();
    let user_hash = str_field(xui, "uhs")?.to_owned();

    // The Minecraft-relying-party XSTS must identify the same Xbox user.
    let minecraft_xui = minecraft_xsts
        .pointer("/DisplayClaims/xui/0")
        .ok_or(AuthError::InvalidResponse("Minecraft XSTS DisplayClaims"))?;
    let minecraft_user_hash = str_field(minecraft_xui, "uhs")?.to_owned();
    if minecraft_user_hash != user_hash {
        return Err(AuthError::InvalidResponse(
            "Minecraft XSTS user hash mismatch",
        ));
    }
    let profile_url = format!("https://profile.xboxlive.com/users/xuid({xuid})/profile/settings?settings=Gamertag,ModernGamertag,GameDisplayPicRaw");
    let response = c
        .get(profile_url)
        .header(
            "Authorization",
            format!("XBL3.0 x={user_hash};{xsts_token}"),
        )
        .header("x-xbl-contract-version", "2")
        .send()
        .map_err(|e| AuthError::Http(e.to_string()))?;
    let profile_json = response_json(response, "Xbox profile response")?;
    let settings = profile_json
        .pointer("/profileUsers/0/settings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let setting = |id: &str| {
        settings
            .iter()
            .find(|s| s.get("id").and_then(Value::as_str) == Some(id))
            .and_then(|s| s.get("value"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    Ok(XboxTokens {
        profile: XboxProfile {
            xuid,
            gamertag: setting("Gamertag"),
            modern_gamertag: setting("ModernGamertag"),
            picture_url: setting("GameDisplayPicRaw"),
        },
        user_hash,
        minecraft_user_hash,
        minecraft_xsts_token,
        expires_at,
    })
}

struct MinecraftTokens {
    access_token: String,
    expires_in: u64,
    entitlements: Vec<String>,
    profile_id: String,
    profile_name: String,
}
fn minecraft_identity_token(user_hash: &str, xsts_token: &str) -> String {
    format!("XBL3.0 x={user_hash};{xsts_token}")
}

fn minecraft_chain(user_hash: &str, xsts_token: &str) -> Result<MinecraftTokens, AuthError> {
    let c = client()?;
    // Important: Minecraft Services expects the XSTS token, not the XBL user token.
    let identity_token = minecraft_identity_token(user_hash, xsts_token);
    // Match Prism Launcher: /launcher/login uses xtoken + PC_LAUNCHER,
    // not /authentication/login_with_xbox with identityToken.
    let login_response = c
        .post(MINECRAFT_LOGIN)
        .header("Accept", "application/json")
        .header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
        .json(&json!({
            "xtoken": identity_token,
            "platform": "PC_LAUNCHER"
        }))
        .send()
        .map_err(|e| AuthError::Http(e.to_string()))?;
    let login = response_json(login_response, "Minecraft Launcher login response")?;
    let access_token = str_field(&login, "access_token")?.to_owned();
    let expires_in = login
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(3600);

    let ent_response = c
        .get(MINECRAFT_ENTITLEMENTS)
        .header("Accept", "application/json")
        .header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
        .bearer_auth(&access_token)
        .send()
        .map_err(|e| AuthError::Http(e.to_string()))?;
    let ent = response_json(ent_response, "Minecraft entitlements response")?;
    let items = ent
        .get("items")
        .and_then(Value::as_array)
        .ok_or(AuthError::InvalidResponse("Minecraft entitlements.items"))?;
    let entitlements = items
        .iter()
        .filter_map(|i| i.get("name").and_then(Value::as_str).map(str::to_owned))
        .collect::<Vec<_>>();
    if entitlements.is_empty() {
        return Err(AuthError::NoMinecraftEntitlement);
    }

    let profile_response = c
        .get(MINECRAFT_PROFILE)
        .header("Accept", "application/json")
        .header("User-Agent", MINECRAFT_SERVICES_USER_AGENT)
        .bearer_auth(&access_token)
        .send()
        .map_err(|e| AuthError::Http(e.to_string()))?;
    let profile = response_json(profile_response, "Minecraft profile response")?;
    let profile_id = str_field(&profile, "id")?.to_owned();
    let profile_name = str_field(&profile, "name")?.to_owned();
    Ok(MinecraftTokens {
        access_token,
        expires_in,
        entitlements,
        profile_id,
        profile_name,
    })
}

fn account_from_tokens(ms: TokenInfo, authority: &str) -> Result<Account, AuthError> {
    let xbox = xbox_chain(&ms.access_token)?;
    let minecraft = minecraft_chain(&xbox.minecraft_user_hash, &xbox.minecraft_xsts_token)?;
    let now = unix_now();
    Ok(Account {
        status: "authenticated".into(),
        xuid: xbox.profile.xuid,
        gamertag: xbox.profile.gamertag,
        modern_gamertag: xbox.profile.modern_gamertag,
        picture_url: xbox.profile.picture_url,
        xbl_user_hash: xbox.user_hash,
        access_token: ms.access_token,
        refresh_token: ms.refresh_token,
        token_type: ms.token_type,
        expires_in: ms.expires_in,
        authenticated_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        authority: authority.to_owned(),
        access_token_expires_at: now.saturating_add(ms.expires_in),
        xbox_expires_at: xbox.expires_at,
        minecraft_access_token: Some(minecraft.access_token),
        minecraft_expires_in: Some(minecraft.expires_in),
        minecraft_expires_at: Some(now.saturating_add(minecraft.expires_in)),
        entitlements: Some(minecraft.entitlements),
        minecraft_profile_id: Some(minecraft.profile_id),
        minecraft_profile_name: Some(minecraft.profile_name),
    })
}

pub fn authenticate_device_code(
    client_id: &str,
    authority: &str,
    scopes: &[&str],
) -> Result<AuthResult, AuthError> {
    let challenge = begin_device_code(client_id, authority, scopes)?;
    eprintln!(
        "\nAbra {} e informe o código: {}\nAguardando autorização...",
        challenge.verification_uri, challenge.user_code
    );
    let token = poll_device_code(&challenge, client_id, authority)?;
    let account = account_from_tokens(token.clone(), authority)?;
    Ok(AuthResult {
        status: AuthStatus::Sucesso,
        profile: Some(account.profile()),
        token: Some(token),
        error: None,
    })
}

/// Device Code Flow is the supported interactive flow. No browser callback
/// server is shipped yet; this function fails explicitly rather than stubbing.
pub fn authenticate_browser_flow(
    _client_id: &str,
    _redirect_uri: &str,
    _scopes: &[&str],
) -> Result<AuthResult, AuthError> {
    Err(AuthError::Http(
        "fluxo browser/PKCE não implementado; use Device Code Flow".into(),
    ))
}

pub fn login_and_store(
    game_dir: &Path,
    client_id: &str,
    authority: &str,
) -> Result<Account, AuthError> {
    let challenge = begin_device_code(
        client_id,
        authority,
        &["xboxlive.signin", "xboxlive.offline_access"],
    )?;
    println!(
        "\nAbra {} e informe o código: {}\nO código expira em {} segundos.",
        challenge.verification_uri, challenge.user_code, challenge.expires_in
    );
    let ms = poll_device_code(&challenge, client_id, authority)?;
    let account = account_from_tokens(ms, authority)?;
    add_account(game_dir, account.clone())?;
    Ok(account)
}

/// Refreshes the Microsoft token and rebuilds XBL, XSTS and Minecraft tokens.
/// Rotated refresh tokens replace old ones; missing replacements preserve old.
pub fn refresh_active_account(game_dir: &Path, client_id: &str) -> Result<Account, AuthError> {
    let current = active_account(game_dir)?;
    if current.refresh_token.is_empty() {
        return Err(AuthError::InvalidToken(
            "refresh token ausente; faça login novamente",
        ));
    }
    let authority = if current.authority.is_empty() {
        configured_authority()
    } else {
        current.authority.clone()
    };
    let mut ms = refresh_token_for_authority(&current.refresh_token, client_id, &authority)?;
    if ms.refresh_token.is_empty() {
        ms.refresh_token = current.refresh_token;
    }
    let updated = account_from_tokens(ms, &authority)?;
    add_account(game_dir, updated.clone())?;
    Ok(updated)
}

pub fn ensure_minecraft_session(game_dir: &Path, client_id: &str) -> Result<Account, AuthError> {
    let current = active_account(game_dir)?;
    if current.minecraft_session_valid() {
        return Ok(current);
    }
    refresh_active_account(game_dir, client_id)
}

fn jwt_claims(token: &str) -> Result<Value, AuthError> {
    let payload = token
        .split('.')
        .nth(1)
        .ok_or(AuthError::InvalidToken("payload ausente"))?;
    let mut encoded = payload.replace('-', "+").replace('_', "/");
    while encoded.len() % 4 != 0 {
        encoded.push('=');
    }
    let bytes = base64_decode(&encoded)?;
    serde_json::from_slice(&bytes).map_err(|_| AuthError::InvalidToken("JSON JWT"))
}
/// Decodes scopes from a JWT. Do not use this to inspect Microsoft/Xbox
/// access tokens: provider tokens may be opaque or encrypted and are not ours
/// to validate. This helper is only for JWTs whose format we control.
pub fn jwt_scopes(token: &str) -> Result<Vec<String>, AuthError> {
    let value = jwt_claims(token)?;
    Ok(value
        .get("scp")
        .and_then(Value::as_str)
        .unwrap_or("")
        .split_whitespace()
        .map(str::to_owned)
        .collect())
}

fn base64_decode(s: &str) -> Result<Vec<u8>, AuthError> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0u32;

    for byte in s.bytes() {
        if byte == b'=' {
            break;
        }

        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(AuthError::InvalidToken("base64")),
        };

        buffer = (buffer << 6) | u32::from(value);
        bits += 6;

        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1u32 << bits).wrapping_sub(1);
        }
    }

    Ok(out)
}

pub fn validate_scopes(token: &str, required: &[&str]) -> Result<(), AuthError> {
    let scopes = jwt_scopes(token)?;
    for required_scope in required {
        if !scopes.iter().any(|scope| scope == required_scope) {
            return Err(AuthError::MissingScope((*required_scope).into()));
        }
    }
    Ok(())
}

pub struct SecureStorage {
    path: PathBuf,
}
impl SecureStorage {
    pub fn new(path: PathBuf) -> Result<Self, AuthError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
            fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
        }
        Ok(Self { path })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn save_token(&self, token: &str) -> Result<(), AuthError> {
        atomic_write(&self.path, token.as_bytes())
    }
    pub fn read_token(&self) -> Result<String, AuthError> {
        let mut file = File::open(&self.path)?;
        let mut value = String::new();
        file.read_to_string(&mut value)?;
        Ok(value)
    }
    pub fn clear_token(&self) -> Result<(), AuthError> {
        remove_if_exists(&self.path)
    }
    pub fn mode(&self) -> Result<u32, AuthError> {
        Ok(fs::metadata(&self.path)?.permissions().mode() & 0o777)
    }
}
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), AuthError> {
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
    let tmp = parent.join(format!(
        ".netherite-{}-{}.tmp",
        std::process::id(),
        unix_now_nanos()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = (|| -> Result<(), AuthError> {
        file.write_all(bytes)?;
        file.sync_all()?;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
        fs::rename(&tmp, path)?;
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
fn unix_now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
fn remove_if_exists(path: &Path) -> Result<(), AuthError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn load_registry(game_dir: &Path) -> Result<AccountRegistry, AuthError> {
    let path = game_dir.join("account.json");
    if !path.exists() {
        return Ok(AccountRegistry::default());
    }
    let value: Value = serde_json::from_slice(&fs::read(&path)?)
        .map_err(|_| AuthError::InvalidResponse("account.json"))?;
    if value.get("accounts").is_some() {
        return serde_json::from_value(value)
            .map_err(|_| AuthError::InvalidResponse("account registry"));
    }
    let legacy: Account = serde_json::from_value(value)
        .map_err(|_| AuthError::InvalidResponse("formato legado account.json"))?;
    Ok(AccountRegistry {
        active_xuid: Some(legacy.xuid.clone()),
        accounts: vec![legacy],
    })
}
pub fn save_registry(game_dir: &Path, registry: &AccountRegistry) -> Result<(), AuthError> {
    let account_path = game_dir.join("account.json");
    if account_path.is_file() {
        let backup_path = game_dir.join(format!("account.json.bak-{}", unix_now_nanos()));
        let previous = fs::read(&account_path)?;
        atomic_write(&backup_path, &previous)?;
    }
    let mut root = if let Some(id) = registry.active_xuid.as_deref() {
        registry
            .accounts
            .iter()
            .find(|account| account.xuid == id)
            .map(serde_json::to_value)
            .transpose()
            .map_err(|_| AuthError::InvalidResponse("serialização da conta"))?
            .unwrap_or_else(|| json!({}))
    } else {
        json!({})
    };
    if !root.is_object() {
        root = json!({});
    }
    let object = root.as_object_mut().expect("object initialized above");
    object.insert(
        "active_xuid".into(),
        serde_json::to_value(&registry.active_xuid).unwrap_or(Value::Null),
    );
    object.insert(
        "accounts".into(),
        serde_json::to_value(&registry.accounts)
            .map_err(|_| AuthError::InvalidResponse("serialização registry"))?,
    );
    let bytes = serde_json::to_vec_pretty(&root)
        .map_err(|_| AuthError::InvalidResponse("serialização registry"))?;
    atomic_write(&account_path, &bytes)
}
pub fn add_account(game_dir: &Path, account: Account) -> Result<(), AuthError> {
    let mut registry = load_registry(game_dir)?;
    registry.accounts.retain(|item| item.xuid != account.xuid);
    registry.active_xuid = Some(account.xuid.clone());
    registry.accounts.push(account);
    save_registry(game_dir, &registry)
}
pub fn logout_active(game_dir: &Path) -> Result<(), AuthError> {
    let mut registry = load_registry(game_dir)?;
    let active = registry
        .active_xuid
        .clone()
        .ok_or(AuthError::NoActiveAccount)?;
    registry.accounts.retain(|account| account.xuid != active);
    registry.active_xuid = registry
        .accounts
        .first()
        .map(|account| account.xuid.clone());
    save_registry(game_dir, &registry)
}
pub fn select_account(game_dir: &Path, xuid: &str) -> Result<Account, AuthError> {
    let mut registry = load_registry(game_dir)?;
    if !registry.accounts.iter().any(|account| account.xuid == xuid) {
        return Err(AuthError::AccountNotFound);
    }
    registry.active_xuid = Some(xuid.to_owned());
    let account = registry
        .accounts
        .iter()
        .find(|account| account.xuid == xuid)
        .cloned()
        .ok_or(AuthError::AccountNotFound)?;
    save_registry(game_dir, &registry)?;
    Ok(account)
}
pub fn active_account(game_dir: &Path) -> Result<Account, AuthError> {
    let registry = load_registry(game_dir)?;
    let active = registry.active_xuid.ok_or(AuthError::NoActiveAccount)?;
    registry
        .accounts
        .into_iter()
        .find(|account| account.xuid == active)
        .ok_or(AuthError::NoActiveAccount)
}

/// Generate an XSTS token for the licensing relying party (http://licensing.xboxlive.com).
/// Returns (user_hash, xsts_token) on success.
pub fn licensing_xsts_token(
    game_dir: &Path,
    client_id: &str,
) -> Result<(String, String), AuthError> {
    let account = active_account(game_dir)?;
    if account.refresh_token.is_empty() {
        return Err(AuthError::InvalidToken("refresh token ausente"));
    }
    let ms = refresh_token(&account.refresh_token, client_id)?;
    let c = client()?;
    let user = post_xbox_json(
        &c,
        XBOX_USER_AUTH,
        json!({
            "Properties": { "AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={}", ms.access_token) },
            "RelyingParty": "http://auth.xboxlive.com", "TokenType": "JWT"
        }),
        "Xbox Live user-auth response",
    )?;
    let user_token = str_field(&user, "Token")?.to_owned();
    let xsts = post_xbox_json(
        &c,
        XSTS_AUTH,
        json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [&user_token] },
            "RelyingParty": "http://licensing.xboxlive.com", "TokenType": "JWT"
        }),
        "Licensing XSTS response",
    )?;
    let xsts_token = str_field(&xsts, "Token")?.to_owned();
    let xui = xsts
        .pointer("/DisplayClaims/xui/0")
        .ok_or(AuthError::InvalidResponse("XSTS DisplayClaims"))?;
    let user_hash = str_field(xui, "uhs")?.to_owned();
    Ok((user_hash, xsts_token))
}
pub fn account_summaries(game_dir: &Path) -> Result<Vec<AccountSummary>, AuthError> {
    let registry = load_registry(game_dir)?;
    Ok(registry
        .accounts
        .iter()
        .map(|account| AccountSummary {
            xuid: account.xuid.clone(),
            gamertag: account.gamertag.clone(),
            minecraft_profile_name: account.minecraft_profile_name.clone(),
            minecraft_owned: account.minecraft_owned(),
            active: registry.active_xuid.as_deref() == Some(account.xuid.as_str()),
        })
        .collect())
}
pub fn profile_from_pairs(pairs: &BTreeMap<String, String>) -> Result<XboxProfile, AuthError> {
    Ok(XboxProfile {
        xuid: pairs
            .get("xuid")
            .filter(|s| !s.is_empty())
            .ok_or(AuthError::MissingField("xuid"))?
            .clone(),
        gamertag: pairs.get("gamertag").cloned(),
        modern_gamertag: pairs.get("modern_gamertag").cloned(),
        picture_url: pairs.get("picture_url").cloned(),
    })
}
pub fn configured_client_id() -> String {
    if let Ok(v) = std::env::var("NETHERITE_XBOX_CLIENT_ID")
        .or_else(|_| std::env::var("XBOX_CLIENT_ID"))
        .or_else(|_| std::env::var("CLIENT_ID"))
    {
        if !v.trim().is_empty() {
            return v;
        }
    }
    let from_cfg = config::load_default()
        .map(|c| c.xbox.client_id)
        .unwrap_or_default();
    if from_cfg.trim().is_empty() {
        DEFAULT_CLIENT_ID.into()
    } else {
        from_cfg
    }
}

pub fn configured_tenant_id() -> String {
    if let Ok(v) = std::env::var("NETHERITE_XBOX_TENANT_ID")
        .or_else(|_| std::env::var("XBOX_TENANT_ID"))
        .or_else(|_| std::env::var("TENANT_ID"))
    {
        if !v.trim().is_empty() {
            return v;
        }
    }
    let from_cfg = config::load_default()
        .map(|c| c.xbox.tenant_id)
        .unwrap_or_default();
    if from_cfg.trim().is_empty() {
        DEFAULT_DIRECTORY_TENANT_ID.into()
    } else {
        from_cfg
    }
}

pub fn configured_authority() -> String {
    std::env::var("NETHERITE_XBOX_AUTHORITY")
        .or_else(|_| std::env::var("XBOX_AUTHORITY"))
        .unwrap_or_else(|_| DEFAULT_AUTHORITY.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temp_dir(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!("netherite-auth-{label}-{}", std::process::id()))
    }
    fn account(id: &str) -> Account {
        Account {
            status: "authenticated".into(),
            xuid: id.into(),
            gamertag: Some(format!("gt-{id}")),
            modern_gamertag: None,
            picture_url: None,
            xbl_user_hash: "uhs".into(),
            access_token: "access-secret".into(),
            refresh_token: "refresh-secret".into(),
            token_type: "Bearer".into(),
            expires_in: 3600,
            authenticated_at: "2026-12-12T00:00:00Z".into(),
            authority: "consumers".into(),
            access_token_expires_at: 0,
            xbox_expires_at: unix_now() + 3600,
            minecraft_access_token: Some("minecraft-secret".into()),
            minecraft_expires_in: Some(3600),
            minecraft_expires_at: Some(unix_now() + 3600),
            entitlements: Some(vec!["game_minecraft".into()]),
            minecraft_profile_id: Some("profile-id".into()),
            minecraft_profile_name: Some("Player".into()),
        }
    }
    #[test]
    fn scope_validation_accepts_required_scope_and_rejects_missing_scope() {
        let token = "e30.eyJzY3AiOiJYYm94TGl2ZS5zaWduaW4ifQ.sig";
        assert!(validate_scopes(token, &["XboxLive.signin"]).is_ok());
        assert!(matches!(
            validate_scopes(token, &["missing"]),
            Err(AuthError::MissingScope(_))
        ));
        assert!(jwt_scopes("not-a-jwt").is_err());
    }
    #[test]
    fn legacy_account_json_is_read_without_losing_legacy_fields() {
        let dir = temp_dir("legacy");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let legacy = json!({"status":"authenticated","xuid":"123","gamertag":"Legacy","modern_gamertag":null,"picture_url":null,"xbl_user_hash":"uhs","access_token":"a","refresh_token":"r","token_type":"Bearer","expires_in":3600,"authenticated_at":"2026-01-01T00:00:00Z"});
        fs::write(
            dir.join("account.json"),
            serde_json::to_vec(&legacy).unwrap(),
        )
        .unwrap();
        let loaded = load_registry(&dir).unwrap();
        assert_eq!(loaded.active_xuid.as_deref(), Some("123"));
        assert_eq!(loaded.accounts[0].gamertag.as_deref(), Some("Legacy"));
        assert_eq!(loaded.accounts[0].refresh_token, "r");
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn registry_preserves_legacy_root_and_multiple_accounts() {
        let dir = temp_dir("registry");
        let _ = fs::remove_dir_all(&dir);
        add_account(&dir, account("one")).unwrap();
        add_account(&dir, account("two")).unwrap();
        let raw: Value =
            serde_json::from_slice(&fs::read(dir.join("account.json")).unwrap()).unwrap();
        assert_eq!(raw.get("xuid").and_then(Value::as_str), Some("two"));
        assert_eq!(
            raw.get("accounts").and_then(Value::as_array).unwrap().len(),
            2
        );
        assert_eq!(active_account(&dir).unwrap().xuid, "two");
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn logout_removes_only_active_account_and_selects_remaining() {
        let dir = temp_dir("logout");
        let _ = fs::remove_dir_all(&dir);
        add_account(&dir, account("one")).unwrap();
        add_account(&dir, account("two")).unwrap();
        logout_active(&dir).unwrap();
        let registry = load_registry(&dir).unwrap();
        assert_eq!(registry.accounts.len(), 1);
        assert_eq!(registry.active_xuid.as_deref(), Some("one"));
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn registry_writes_private_file_and_backup_on_update() {
        let dir = temp_dir("backup");
        let _ = fs::remove_dir_all(&dir);
        add_account(&dir, account("one")).unwrap();
        add_account(&dir, account("two")).unwrap();
        assert_eq!(
            fs::metadata(dir.join("account.json"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        let backups = fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("account.json.bak-")
            })
            .collect::<Vec<_>>();
        assert_eq!(backups.len(), 1);
        assert_eq!(
            backups[0].metadata().unwrap().permissions().mode() & 0o777,
            0o600
        );
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn selecting_account_changes_active_identity() {
        let dir = temp_dir("select");
        let _ = fs::remove_dir_all(&dir);
        add_account(&dir, account("one")).unwrap();
        add_account(&dir, account("two")).unwrap();
        assert_eq!(select_account(&dir, "one").unwrap().xuid, "one");
        assert_eq!(active_account(&dir).unwrap().xuid, "one");
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn secure_storage_uses_private_file_and_directory_modes() {
        let dir = temp_dir("secure");
        let _ = fs::remove_dir_all(&dir);
        let storage = SecureStorage::new(dir.join("token")).unwrap();
        storage.save_token("secret").unwrap();
        assert_eq!(storage.read_token().unwrap(), "secret");
        assert_eq!(storage.mode().unwrap(), 0o600);
        assert_eq!(
            fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let _ = fs::remove_dir_all(dir);
    }
    #[test]
    fn xsts_expiration_uses_provider_not_after_timestamp() {
        let value = json!({"NotAfter":"2027-01-01T00:00:00Z"});
        assert_eq!(xsts_expiration(&value).unwrap(), 1_798_761_600);
        assert!(xsts_expiration(&json!({})).is_err());
    }
    #[test]
    fn minecraft_identity_uses_xsts_token_not_xbox_user_token() {
        assert_eq!(
            minecraft_identity_token("hash", "xsts-jwt"),
            "XBL3.0 x=hash;xsts-jwt"
        );
    }
    #[test]
    fn minecraft_session_expiry_is_checked_with_clock_skew() {
        let mut account = account("one");
        assert!(account.minecraft_session_valid());
        account.minecraft_expires_at = Some(unix_now() + 10);
        assert!(!account.minecraft_session_valid());
        account.minecraft_expires_at = Some(unix_now() + 3600);
        account.xbox_expires_at = unix_now() + 10;
        assert!(!account.minecraft_session_valid());
    }
}
