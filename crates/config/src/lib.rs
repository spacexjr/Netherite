//! Centralized configuration for Netherite.
//!
//! `Netherite.toml` (at the project root) is the canonical source. Environment
//! variables override file values. See `docs/configuration.md`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Top-level configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub project: ProjectConfig,
    pub build: BuildConfig,
    pub xbox: XboxConfig,
    pub paths: PathsConfig,
    pub assets: AssetsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectConfig {
    pub name: String,
    pub version: String,
    pub codename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BuildConfig {
    pub profile: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct XboxConfig {
    pub client_id: String,
    pub tenant_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PathsConfig {
    pub gdk: String,
    pub output: String,
    pub resource_pack: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AssetsConfig {
    pub start_screen: String,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "Netherite".into(),
            version: "1.0.0".into(),
            codename: "netherite".into(),
        }
    }
}
impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            profile: "dev".into(),
            target: "x86_64-unknown-linux-gnu".into(),
        }
    }
}
impl Default for XboxConfig {
    fn default() -> Self {
        Self {
            client_id: "8702ad77-3ea5-473d-89b3-32c87434f38a".into(),
            tenant_id: "60a74a78-9e2a-4551-a59f-b1f32f82e98d".into(),
        }
    }
}
impl Default for PathsConfig {
    fn default() -> Self {
        Self {
            gdk: "Minecraft26.63GDK".into(),
            output: "target".into(),
            resource_pack: "assets/NetheriteRP".into(),
        }
    }
}
impl Default for AssetsConfig {
    fn default() -> Self {
        Self {
            start_screen: "assets/NetheriteRP/ui/start_screen.json".into(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("toml parse error: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("validation error: {0}")]
    Validation(String),
}

/// Load configuration from `Netherite.toml` (searched from `root`), applying
/// environment overrides. Missing file yields defaults.
pub fn load(root: &Path) -> Result<Config, ConfigError> {
    let path = root.join("Netherite.toml");
    let mut cfg = if path.is_file() {
        let text = std::fs::read_to_string(&path)?;
        toml::from_str::<Config>(&text)?
    } else {
        Config::default()
    };
    apply_env(&mut cfg);
    validate(&cfg)?;
    Ok(cfg)
}

/// Load from the current working directory.
pub fn load_default() -> Result<Config, ConfigError> {
    load(Path::new("."))
}

fn apply_env(cfg: &mut Config) {
    if let Ok(v) = std::env::var("NETHERITE_VER").or_else(|_| std::env::var("NETHERITE_VERSION")) {
        if !v.trim().is_empty() {
            cfg.project.version = v;
        }
    }
    if let Ok(v) = std::env::var("CLIENT_ID")
        .or_else(|_| std::env::var("NETHERITE_XBOX_CLIENT_ID"))
        .or_else(|_| std::env::var("XBOX_CLIENT_ID"))
    {
        if !v.trim().is_empty() {
            cfg.xbox.client_id = v;
        }
    }
    if let Ok(v) = std::env::var("TENANT_ID")
        .or_else(|_| std::env::var("NETHERITE_XBOX_TENANT_ID"))
        .or_else(|_| std::env::var("XBOX_TENANT_ID"))
    {
        if !v.trim().is_empty() {
            cfg.xbox.tenant_id = v;
        }
    }
    if let Ok(v) = std::env::var("BUILD_PROFILE") {
        if !v.trim().is_empty() {
            cfg.build.profile = v;
        }
    }
    if let Ok(v) = std::env::var("GDK_DIR")
        .or_else(|_| std::env::var("NETHERITE_GAME_DIR"))
        .or_else(|_| std::env::var("NETHERITE_GDK_DIR"))
    {
        if !v.trim().is_empty() {
            cfg.paths.gdk = v;
        }
    }
    if let Ok(v) = std::env::var("BUILD_TARGET") {
        if !v.trim().is_empty() {
            cfg.build.target = v;
        }
    }
    if let Ok(v) = std::env::var("NETHERITE_OUTPUT") {
        if !v.trim().is_empty() {
            cfg.paths.output = v;
        }
    }
    if let Ok(v) = std::env::var("NETHERITE_RESOURCE_PACK") {
        if !v.trim().is_empty() {
            cfg.paths.resource_pack = v;
        }
    }
    if let Ok(v) = std::env::var("NETHERITE_START_SCREEN") {
        if !v.trim().is_empty() {
            cfg.assets.start_screen = v;
        }
    }
    if let Ok(v) = std::env::var("PROJECT_NAME") {
        if !v.trim().is_empty() {
            cfg.project.name = v;
        }
    }
    if let Ok(v) = std::env::var("CODENAME") {
        if !v.trim().is_empty() {
            cfg.project.codename = v;
        }
    }
}

pub fn validate(cfg: &Config) -> Result<(), ConfigError> {
    if cfg.project.name.trim().is_empty() {
        return Err(ConfigError::Validation("project.name is required".into()));
    }
    if cfg.project.version.trim().is_empty() {
        return Err(ConfigError::Validation(
            "project.version is required".into(),
        ));
    }
    if cfg.xbox.client_id.trim().is_empty() {
        return Err(ConfigError::Validation("xbox.client_id is required".into()));
    }
    if cfg.xbox.tenant_id.trim().is_empty() {
        return Err(ConfigError::Validation("xbox.tenant_id is required".into()));
    }
    if cfg.paths.gdk.trim().is_empty() {
        return Err(ConfigError::Validation("paths.gdk is required".into()));
    }
    if cfg.paths.resource_pack.trim().is_empty() {
        return Err(ConfigError::Validation(
            "paths.resource_pack is required".into(),
        ));
    }
    if cfg.paths.output.trim().is_empty() {
        return Err(ConfigError::Validation("paths.output is required".into()));
    }
    if cfg.assets.start_screen.trim().is_empty() {
        return Err(ConfigError::Validation(
            "assets.start_screen is required".into(),
        ));
    }
    Ok(())
}

/// Resolve a path relative to the project root.
pub fn resolve(root: &Path, rel: &str) -> PathBuf {
    let p = Path::new(rel);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Render release metadata as JSON from the loaded configuration.
pub fn release_metadata(cfg: &Config) -> String {
    format!(
        "{{\n  \"name\": {},\n  \"version\": {},\n  \"codename\": {},\n  \"build\": {{\n    \"profile\": {},\n    \"target\": {}\n  }},\n  \"xbox\": {{\n    \"client_id\": {},\n    \"tenant_id\": {}\n  }},\n  \"paths\": {{\n    \"gdk\": {},\n    \"output\": {},\n    \"resource_pack\": {}\n  }},\n  \"assets\": {{\n    \"start_screen\": {}\n  }}\n}}\n",
        json_str(&cfg.project.name),
        json_str(&cfg.project.version),
        json_str(&cfg.project.codename),
        json_str(&cfg.build.profile),
        json_str(&cfg.build.target),
        json_str(&cfg.xbox.client_id),
        json_str(&cfg.xbox.tenant_id),
        json_str(&cfg.paths.gdk),
        json_str(&cfg.paths.output),
        json_str(&cfg.paths.resource_pack),
        json_str(&cfg.assets.start_screen),
    )
}

/// Render release metadata as JSON, optionally embedding a git commit hash.
pub fn release_metadata_with_commit(cfg: &Config, git_commit: Option<&str>) -> String {
    let base = release_metadata(cfg);
    if let Some(commit) = git_commit {
        if !commit.trim().is_empty() {
            let needle = "\n}\n";
            if let Some(idx) = base.rfind(needle) {
                let mut out = String::with_capacity(base.len() + commit.len() + 24);
                out.push_str(&base[..idx]);
                out.push_str(&format!(",\n  \"git_commit\": {}", json_str(commit.trim())));
                out.push_str(&base[idx..]);
                return out;
            }
        }
    }
    base
}

/// Write release metadata JSON to `output` (defaults to `<root>/dist/release.json`).
pub fn write_release_metadata(
    root: &Path,
    output: Option<&Path>,
    git_commit: Option<&str>,
) -> Result<PathBuf, ConfigError> {
    let cfg = load(root)?;
    let path = match output {
        Some(p) if p.is_absolute() => p.to_path_buf(),
        Some(p) => root.join(p),
        None => root.join("dist").join("release.json"),
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = release_metadata_with_commit(&cfg, git_commit);
    std::fs::write(&path, body)?;
    Ok(path)
}

/// Update the version string in the Resource Pack start_screen.json.
pub fn sync_resource_pack_version(root: &Path, version: &str) -> Result<(), ConfigError> {
    let path = resolve(root, "assets/NetheriteRP/ui/start_screen.json");
    let cfg = load(root).ok();
    let actual = cfg
        .as_ref()
        .map(|c| resolve(root, &c.assets.start_screen))
        .unwrap_or(path);
    let text = std::fs::read_to_string(&actual)?;
    let re_needle = "with Netherite v";
    let new_text = if let Some(idx) = text.find(re_needle) {
        let start = idx + re_needle.len();
        let mut end = start;
        let bytes = text.as_bytes();
        while end < bytes.len() {
            let c = bytes[end] as char;
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                end += 1;
            } else {
                break;
            }
        }
        format!("{}{}{}", &text[..start], version, &text[end..])
    } else {
        text
    };
    std::fs::write(&actual, new_text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parse_minimal() {
        let toml = r#"
[project]
name = "Netherite"
version = "2.0.0"
"#;
        let cfg: Config = toml::from_str(toml).unwrap();
        assert_eq!(cfg.project.name, "Netherite");
        assert_eq!(cfg.project.version, "2.0.0");
        assert_eq!(cfg.build.profile, "dev");
    }

    #[test]
    fn validate_requires_fields() {
        let mut cfg = Config::default();
        cfg.project.name = "".into();
        assert!(validate(&cfg).is_err());
        cfg.project.name = "X".into();
        cfg.xbox.client_id = "".into();
        assert!(validate(&cfg).is_err());
        cfg.xbox.client_id = "c".into();
        cfg.paths.output = "".into();
        assert!(validate(&cfg).is_err());
    }

    #[test]
    fn env_override() {
        std::env::set_var("NETHERITE_VER", "9.9.9");
        std::env::set_var("CLIENT_ID", "abc");
        std::env::set_var("BUILD_PROFILE", "release");
        std::env::set_var("GDK_DIR", "/tmp/gdk");
        std::env::set_var("TENANT_ID", "tenant-xyz");
        let dir = std::env::temp_dir().join("netherite-cfg-test");
        let _ = fs::create_dir_all(&dir);
        let cfg = load(&dir).unwrap();
        assert_eq!(cfg.project.version, "9.9.9");
        assert_eq!(cfg.xbox.client_id, "abc");
        assert_eq!(cfg.build.profile, "release");
        assert_eq!(cfg.paths.gdk, "/tmp/gdk");
        assert_eq!(cfg.xbox.tenant_id, "tenant-xyz");
        std::env::remove_var("NETHERITE_VER");
        std::env::remove_var("CLIENT_ID");
        std::env::remove_var("BUILD_PROFILE");
        std::env::remove_var("GDK_DIR");
        std::env::remove_var("TENANT_ID");
    }

    #[test]
    fn sync_version() {
        let dir = std::env::temp_dir().join("netherite-sync-test");
        let _ = fs::create_dir_all(dir.join("assets/NetheriteRP/ui"));
        let src = r#"{"suffix_text":{"text":" with Netherite v1.0.0"}}"#;
        fs::write(dir.join("assets/NetheriteRP/ui/start_screen.json"), src).unwrap();
        fs::write(
            dir.join("Netherite.toml"),
            "[project]\nname=\"N\"\nversion=\"1.0.0\"\n",
        )
        .unwrap();
        sync_resource_pack_version(&dir, "2.3.4").unwrap();
        let out = fs::read_to_string(dir.join("assets/NetheriteRP/ui/start_screen.json")).unwrap();
        assert!(out.contains("with Netherite v2.3.4"), "{}", out);
    }

    #[test]
    fn release_metadata_contains_version() {
        let cfg = Config::default();
        let json = release_metadata(&cfg);
        assert!(json.contains("\"version\": \"1.0.0\""));
        assert!(json.contains("\"name\": \"Netherite\""));
    }

    #[test]
    fn write_release_metadata_default_path() {
        let dir = std::env::temp_dir().join("netherite-relmeta-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("Netherite.toml"),
            "[project]\nname=\"N\"\nversion=\"1.2.3\"\n",
        )
        .unwrap();
        let path = write_release_metadata(&dir, None, Some("abc123")).unwrap();
        assert!(path.ends_with("dist/release.json"));
        let body = fs::read_to_string(&path).unwrap();
        assert!(body.contains("\"version\": \"1.2.3\""));
        assert!(body.contains("\"git_commit\": \"abc123\""));
    }

    #[test]
    fn invalid_toml_errors() {
        let dir = std::env::temp_dir().join("netherite-bad-toml");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Netherite.toml"), "this is not [valid toml").unwrap();
        assert!(load(&dir).is_err());
    }
}
