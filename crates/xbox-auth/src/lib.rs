//! Xbox Live authentication portal.
//!
//! Scope of this crate today:
//!
//! * typed authentication results (`AuthStatus`, `XboxProfile`, `TokenInfo`);
//! * a secure on-disk token store (`SecureStorage`, mode 0600);
//! * offline JWT scope inspection (`validate_scopes`);
//! * explicit [`AuthError::NotImplemented`] for the network flows, which need
//!   an HTTP/TLS client that the workspace does not depend on yet.
//!
//! The device-code flow itself is performed today by the official
//! `loginxbox.sh` bridge (Microsoft + Xbox Live + XSTS + profile endpoints).
//! These functions must never pretend to have authenticated: they fail with a
//! typed error instead.
//!
//! provenance: reimplemented — evidence: `AGENTS.md` §10 (official Microsoft
//! flow only), `docs/adr/0003-port-strategy.md`

use std::collections::BTreeMap;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// Authentication state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthStatus {
    /// No account is configured.
    NaoAutenticado,
    /// A device code was issued and is waiting for user approval.
    DeviceCodeEnviado,
    /// The token exchange is in progress.
    Autenticando,
    /// A valid account is available.
    Sucesso,
    /// The flow failed; see the error.
    Falha,
    /// The stored token expired and must be refreshed.
    TokenExpirado,
    /// The account was removed.
    Logout,
}

/// Xbox profile data returned by the official profile endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XboxProfile {
    /// Xbox User ID (XUID) as reported by XSTS.
    pub xuid: String,
    /// Gamertag from `profile.xboxlive.com` (may be absent in some regions).
    pub gamertag: Option<String>,
    /// Modern gamertag, when available.
    pub modern_gamertag: Option<String>,
    /// Profile picture URL.
    pub picture_url: Option<String>,
}

/// OAuth token set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenInfo {
    /// Access token (JWT for Microsoft identity tokens).
    pub access_token: String,
    /// Refresh token; long-lived.
    pub refresh_token: String,
    /// Lifetime in seconds, relative to issuance.
    pub expires_in: u64,
    /// Token type, normally `Bearer`.
    pub token_type: String,
}

/// Outcome of an authentication attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthResult {
    /// Resulting state.
    pub status: AuthStatus,
    /// Profile, when authenticated.
    pub profile: Option<XboxProfile>,
    /// Tokens, when authenticated.
    pub token: Option<TokenInfo>,
    /// Human-readable failure reason.
    pub error: Option<String>,
}

impl AuthResult {
    /// Failed attempt with an explicit reason.
    pub fn failure(status: AuthStatus, reason: impl Into<String>) -> Self {
        Self {
            status,
            profile: None,
            token: None,
            error: Some(reason.into()),
        }
    }
}

/// Typed authentication/storage errors.
#[derive(Debug)]
pub enum AuthError {
    /// The operation needs a transport that is not part of this crate yet.
    NotImplemented(&'static str),
    /// Filesystem failure.
    Io(std::io::Error),
    /// A token is malformed.
    InvalidToken(&'static str),
    /// A required OAuth scope is missing from the token.
    MissingScope(String),
    /// A required field is absent.
    MissingField(&'static str),
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotImplemented(what) => write!(
                f,
                "{what}: rede/TLS não fazem parte deste crate; use o fluxo oficial \
                 em loginxbox.sh (Microsoft + XBL + XSTS)"
            ),
            Self::Io(e) => write!(f, "erro de I/O: {e}"),
            Self::InvalidToken(why) => write!(f, "token inválido: {why}"),
            Self::MissingScope(scope) => write!(f, "escopo obrigatório ausente: {scope}"),
            Self::MissingField(field) => write!(f, "campo obrigatório ausente: {field}"),
        }
    }
}

impl std::error::Error for AuthError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for AuthError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Device-code challenge that must be shown to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCodeChallenge {
    /// Opaque device code used for polling.
    pub device_code: String,
    /// Short code the user types at `verification_uri`.
    pub user_code: String,
    /// URL to open.
    pub verification_uri: String,
    /// Lifetime in seconds.
    pub expires_in: u64,
    /// Minimum polling interval in seconds.
    pub interval: u64,
}

/// Requests a device code from Microsoft identity platform.
///
/// Not implemented: requires HTTPS. See the crate docs and `loginxbox.sh`.
pub fn begin_device_code(
    _client_id: &str,
    _tenant_id: &str,
    _scopes: &[&str],
) -> Result<DeviceCodeChallenge, AuthError> {
    Err(AuthError::NotImplemented(
        "begin_device_code (POST /oauth2/v2.0/device_code)",
    ))
}

/// Completes the device-code flow and returns the account.
pub fn authenticate_device_code(
    _client_id: &str,
    _tenant_id: &str,
    _scopes: &[&str],
) -> Result<AuthResult, AuthError> {
    Err(AuthError::NotImplemented(
        "authenticate_device_code (device-code polling)",
    ))
}

/// OAuth 2.0 authorization-code flow with a browser redirect.
pub fn authenticate_browser_flow(
    _client_id: &str,
    _redirect_uri: &str,
    _scopes: &[&str],
) -> Result<AuthResult, AuthError> {
    Err(AuthError::NotImplemented(
        "authenticate_browser_flow (authorization-code + PKCE)",
    ))
}

/// Exchanges a refresh token for a new access token.
pub fn refresh_token(_refresh_token: &str, _client_id: &str) -> Result<TokenInfo, AuthError> {
    Err(AuthError::NotImplemented(
        "refresh_token (POST /oauth2/v2.0/token)",
    ))
}

/// Removes the stored account file.
///
/// Missing file counts as success (already logged out). Any other I/O error is
/// returned instead of being swallowed.
pub fn logout(token_path: &Path) -> Result<AuthStatus, AuthError> {
    match std::fs::remove_file(token_path) {
        Ok(()) => Ok(AuthStatus::Logout),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(AuthStatus::Logout),
        Err(e) => Err(AuthError::Io(e)),
    }
}

/// Decodes base64url without padding.
fn base64url_decode(input: &str) -> Result<Vec<u8>, AuthError> {
    fn value(byte: u8) -> Option<u8> {
        Some(match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        })
    }

    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buffer: u32 = 0;
    let mut bits = 0u32;
    for byte in input.bytes() {
        let v = value(byte).ok_or(AuthError::InvalidToken("base64url"))?;
        buffer = (buffer << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    // A single leftover sextet means length ≡ 1 (mod 4), which base64 forbids.
    if bits >= 6 {
        return Err(AuthError::InvalidToken("base64url length"));
    }
    Ok(out)
}

/// Scopes present in a JWT's `scp` claim (space-separated).
///
/// This is offline inspection only: the signature is **not** verified here.
/// Treat the result as a hint, not as proof of authenticity.
pub fn jwt_scopes(token: &str) -> Result<Vec<String>, AuthError> {
    let mut parts = token.split('.');
    let _header = parts
        .next()
        .ok_or(AuthError::InvalidToken("missing header"))?;
    let payload = parts
        .next()
        .ok_or(AuthError::InvalidToken("missing payload"))?;
    let payload_bytes = base64url_decode(payload)?;
    let payload = std::str::from_utf8(&payload_bytes)
        .map_err(|_| AuthError::InvalidToken("payload is not UTF-8"))?;

    let key = "\"scp\"";
    let Some(start) = payload.find(key) else {
        return Ok(Vec::new());
    };
    let rest = &payload[start + key.len()..];
    let rest = rest.trim_start();
    let rest = rest
        .strip_prefix(':')
        .ok_or(AuthError::InvalidToken("malformed scp claim"))?
        .trim_start();
    let rest = rest
        .strip_prefix('"')
        .ok_or(AuthError::InvalidToken("scp claim is not a string"))?;
    let end = rest
        .find('"')
        .ok_or(AuthError::InvalidToken("unterminated scp claim"))?;
    Ok(rest[..end].split_whitespace().map(str::to_string).collect())
}

/// Checks that `token` carries every scope in `required`.
///
/// Returns [`AuthError::MissingScope`] naming the first absent scope.
pub fn validate_scopes(token: &str, required: &[&str]) -> Result<(), AuthError> {
    let present = jwt_scopes(token)?;
    for scope in required {
        if !present.iter().any(|have| have == scope) {
            return Err(AuthError::MissingScope((*scope).to_string()));
        }
    }
    Ok(())
}

/// Token store on disk.
///
/// The file is created with mode 0600 and re-tightened on every write, so a
/// pre-existing world-readable file cannot leak a token.
pub struct SecureStorage {
    path: PathBuf,
}

impl SecureStorage {
    /// Creates the store, ensuring the parent directory exists.
    ///
    /// A newly created parent directory is restricted to 0700.
    pub fn new(path: PathBuf) -> Result<Self, AuthError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                std::fs::create_dir_all(parent)?;
                std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))?;
            }
        }
        Ok(Self { path })
    }

    /// Path of the token file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes `token` to disk with mode 0600.
    pub fn save_token(&self, token: &str) -> Result<(), AuthError> {
        let mut file: File = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            // Applied at creation time: avoids a window where the file is
            // world-readable before chmod.
            .mode(0o600)
            .open(&self.path)?;
        // Tighten permissions for files that already existed with a looser mode.
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(token.as_bytes())?;
        file.sync_all()?;
        Ok(())
    }

    /// Reads the stored token.
    pub fn read_token(&self) -> Result<String, AuthError> {
        let mut file = File::open(&self.path)?;
        let mut token = String::new();
        file.read_to_string(&mut token)?;
        Ok(token)
    }

    /// Removes the stored token (missing file is success).
    pub fn clear_token(&self) -> Result<(), AuthError> {
        match std::fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(AuthError::Io(e)),
        }
    }

    /// Current permission bits of the token file (for tests/diagnostics).
    pub fn mode(&self) -> Result<u32, AuthError> {
        let meta = std::fs::metadata(&self.path)?;
        Ok(meta.permissions().mode() & 0o777)
    }
}

/// Parses `account.json`-style data into a profile, requiring the XUID.
///
/// Kept dependency-free: the caller passes a list of `key=value` pairs.
pub fn profile_from_pairs(pairs: &BTreeMap<String, String>) -> Result<XboxProfile, AuthError> {
    let xuid = pairs
        .get("xuid")
        .filter(|v| !v.is_empty())
        .ok_or(AuthError::MissingField("xuid"))?
        .clone();
    Ok(XboxProfile {
        xuid,
        gamertag: pairs.get("gamertag").cloned().filter(|v| !v.is_empty()),
        modern_gamertag: pairs
            .get("modern_gamertag")
            .cloned()
            .filter(|v| !v.is_empty()),
        picture_url: pairs.get("picture_url").cloned().filter(|v| !v.is_empty()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let unique = format!(
            "netherite-auth-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        );
        std::env::temp_dir().join(unique).join("account.json")
    }

    const TOKEN_WITH_SCOPES: &str = "eyJhbGciOiJub25lIn0.\
eyJzY3AiOiJYYm94TGl2ZS5zaWduaW4gWGJveExpdmUub2ZmbGluZV9hY2Nlc3MiLCJ4dWlkIjoiMjUzNTQwMDAwMDAwMDAwMCJ9.sig";

    #[test]
    fn storage_round_trips_a_token_with_mode_0600() {
        let storage = SecureStorage::new(temp_path("roundtrip")).unwrap();
        storage.save_token("token-value").unwrap();
        assert_eq!(storage.read_token().unwrap(), "token-value");
        assert_eq!(storage.mode().unwrap(), 0o600);
        storage.clear_token().unwrap();
        assert!(matches!(
            storage.read_token(),
            Err(AuthError::Io(ref e)) if e.kind() == std::io::ErrorKind::NotFound
        ));
    }

    #[test]
    fn save_token_tightens_a_loose_existing_file() {
        let storage = SecureStorage::new(temp_path("tighten")).unwrap();
        storage.save_token("first").unwrap();
        std::fs::set_permissions(storage.path(), std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(storage.mode().unwrap(), 0o644);
        storage.save_token("second").unwrap();
        assert_eq!(storage.mode().unwrap(), 0o600);
        assert_eq!(storage.read_token().unwrap(), "second");
    }

    #[test]
    fn new_restricts_a_fresh_parent_directory() {
        let path = temp_path("parent");
        let parent = path.parent().unwrap().to_path_buf();
        let _ = std::fs::remove_dir_all(&parent);
        let storage = SecureStorage::new(path.clone()).unwrap();
        storage.save_token("x").unwrap();
        let mode = std::fs::metadata(&parent).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
        storage.clear_token().unwrap();
        std::fs::remove_dir_all(parent).ok();
    }

    #[test]
    fn logout_removes_the_file_and_is_idempotent() {
        let storage = SecureStorage::new(temp_path("logout")).unwrap();
        storage.save_token("t").unwrap();
        assert_eq!(logout(storage.path()).unwrap(), AuthStatus::Logout);
        assert_eq!(logout(storage.path()).unwrap(), AuthStatus::Logout);
    }

    #[test]
    fn jwt_scopes_are_parsed_from_the_payload() {
        let scopes = jwt_scopes(TOKEN_WITH_SCOPES).unwrap();
        assert_eq!(
            scopes,
            vec![
                "XboxLive.signin".to_string(),
                "XboxLive.offline_access".to_string()
            ]
        );
        validate_scopes(TOKEN_WITH_SCOPES, &["XboxLive.signin"]).unwrap();
        assert!(matches!(
            validate_scopes(TOKEN_WITH_SCOPES, &["XboxLive.signin", "user.read"]),
            Err(AuthError::MissingScope(ref s)) if s == "user.read"
        ));
    }

    #[test]
    fn jwt_without_scp_claim_has_no_scopes() {
        let token = "eyJhbGciOiJub25lIn0.eyJhdWQiOiJ4In0.sig";
        assert!(jwt_scopes(token).unwrap().is_empty());
        assert!(matches!(
            validate_scopes(token, &["any"]),
            Err(AuthError::MissingScope(_))
        ));
    }

    #[test]
    fn malformed_tokens_are_rejected() {
        assert!(matches!(
            jwt_scopes("not-a-jwt"),
            Err(AuthError::InvalidToken(_))
        ));
        assert!(matches!(
            jwt_scopes("a.b.c"),
            Err(AuthError::InvalidToken(_))
        ));
        assert!(matches!(
            jwt_scopes("eyJhbGciOiJub25lIn0.!!!.sig"),
            Err(AuthError::InvalidToken(_))
        ));
    }

    #[test]
    fn network_flows_report_not_implemented_instead_of_faking_success() {
        assert!(matches!(
            begin_device_code("id", "common", &["XboxLive.signin"]),
            Err(AuthError::NotImplemented(_))
        ));
        assert!(matches!(
            authenticate_device_code("id", "common", &[]),
            Err(AuthError::NotImplemented(_))
        ));
        assert!(matches!(
            authenticate_browser_flow("id", "http://localhost", &[]),
            Err(AuthError::NotImplemented(_))
        ));
        assert!(matches!(
            refresh_token("refresh", "id"),
            Err(AuthError::NotImplemented(_))
        ));
    }

    #[test]
    fn profile_requires_a_non_empty_xuid() {
        let mut pairs = BTreeMap::new();
        assert!(matches!(
            profile_from_pairs(&pairs),
            Err(AuthError::MissingField("xuid"))
        ));
        pairs.insert("xuid".to_string(), String::new());
        assert!(profile_from_pairs(&pairs).is_err());
        pairs.insert("xuid".to_string(), "2535400000000000".to_string());
        let profile = profile_from_pairs(&pairs).unwrap();
        assert_eq!(profile.xuid, "2535400000000000");
        assert!(profile.gamertag.is_none());
    }

    #[test]
    fn auth_error_display_mentions_the_official_flow() {
        let message = AuthError::NotImplemented("x").to_string();
        assert!(message.contains("loginxbox.sh"), "{message}");
    }
}
