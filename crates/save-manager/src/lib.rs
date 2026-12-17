// provenance: reimplemented — evidence: docs/adr/0005 (saves.json spec), saves.json template
//
// save-manager: controle de caminhos de dados de jogo (saves.json).
// Nunca sobrescreve mundos existentes; backup antes de migração; cria dirs só quando autorizado.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid version: {0} (expected {1})")]
    BadVersion(u32, u32),
    #[error("missing path field: {0}")]
    MissingField(&'static str),
    #[error("path would overwrite existing world: {0}")]
    WouldOverwrite(PathBuf),
    #[error("directory creation not authorized")]
    CreationNotAuthorized,
    #[error("path escapes config root: {0}")]
    PathEscape(PathBuf),
}

pub const CURRENT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RawPaths {
    pub worlds: String,
    pub behavior_packs: String,
    pub resource_packs: String,
    pub config: String,
    pub screenshots: String,
    pub logs: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveOptions {
    #[serde(default = "default_true")]
    pub preserve_original: bool,
    #[serde(default)]
    pub create_missing_directories: bool,
    #[serde(default = "default_true")]
    pub backup_before_migration: bool,
}

fn default_true() -> bool {
    true
}

impl Default for SaveOptions {
    fn default() -> Self {
        Self {
            preserve_original: true,
            create_missing_directories: false,
            backup_before_migration: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SaveConfig {
    #[serde(default = "default_version")]
    pub version: u32,
    pub paths: RawPaths,
    #[serde(default)]
    pub options: SaveOptions,
}

fn default_version() -> u32 {
    CURRENT_VERSION
}

impl SaveConfig {
    pub fn from_template() -> Self {
        Self {
            version: CURRENT_VERSION,
            paths: RawPaths {
                worlds: "~/.local/share/netherite/worlds".into(),
                behavior_packs: "~/.local/share/netherite/behavior_packs".into(),
                resource_packs: "~/.local/share/netherite/resource_packs".into(),
                config: "~/.local/share/netherite/config".into(),
                screenshots: "~/.local/share/netherite/screenshots".into(),
                logs: "~/.local/share/netherite/logs".into(),
            },
            options: SaveOptions::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPaths {
    pub worlds: PathBuf,
    pub behavior_packs: PathBuf,
    pub resource_packs: PathBuf,
    pub config: PathBuf,
    pub screenshots: PathBuf,
    pub logs: PathBuf,
}

impl ResolvedPaths {
    pub fn as_pairs(&self) -> [(&'static str, &Path); 6] {
        [
            ("worlds", self.worlds.as_path()),
            ("behavior_packs", self.behavior_packs.as_path()),
            ("resource_packs", self.resource_packs.as_path()),
            ("config", self.config.as_path()),
            ("screenshots", self.screenshots.as_path()),
            ("logs", self.logs.as_path()),
        ]
    }
}

/// Expande `~` para o diretório home do usuário.
pub fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return home.join(rest);
        }
    } else if raw == "~" {
        if let Some(home) = home_dir() {
            return home;
        }
    }
    PathBuf::from(raw)
}

fn home_dir() -> Option<PathBuf> {
    if let Ok(h) = std::env::var("HOME") {
        if !h.is_empty() {
            return Some(PathBuf::from(h));
        }
    }
    // fallback via passwd não implementado; retorna None
    None
}

/// Resolve um caminho bruto: absoluto (com ~) ou relativo ancorado em `anchor`.
pub fn resolve_path(raw: &str, anchor: &Path) -> PathBuf {
    let expanded = expand_tilde(raw);
    if expanded.is_absolute() {
        expanded
    } else {
        anchor.join(expanded)
    }
}

/// Valida config e resolve caminhos. Não cria diretórios.
pub fn resolve(config: &SaveConfig, config_dir: &Path) -> Result<ResolvedPaths, SaveError> {
    if config.version != CURRENT_VERSION {
        return Err(SaveError::BadVersion(config.version, CURRENT_VERSION));
    }
    // anchor para relativos é o diretório do config (pasta do saves.json)
    let anchor = config_dir;
    let resolved = ResolvedPaths {
        worlds: resolve_path(&config.paths.worlds, anchor),
        behavior_packs: resolve_path(&config.paths.behavior_packs, anchor),
        resource_packs: resolve_path(&config.paths.resource_packs, anchor),
        config: resolve_path(&config.paths.config, anchor),
        screenshots: resolve_path(&config.paths.screenshots, anchor),
        logs: resolve_path(&config.paths.logs, anchor),
    };
    // anti-escape: nenhum caminho pode ser prefixo de outro? Não; apenas verificar
    // que relativos não escapam via ".." do anchor (já resolvido absolutamente).
    // Verificar que paths não são vazios.
    for (name, p) in resolved.as_pairs() {
        if p.as_os_str().is_empty() {
            return Err(SaveError::MissingField(match name {
                "worlds" => "worlds",
                "behavior_packs" => "behavior_packs",
                "resource_packs" => "resource_packs",
                "config" => "config",
                "screenshots" => "screenshots",
                "logs" => "logs",
                _ => "unknown",
            }));
        }
    }
    Ok(resolved)
}

/// Carrega config de um arquivo.
pub fn load_config(path: &Path) -> Result<SaveConfig, SaveError> {
    let data = fs::read_to_string(path)?;
    let cfg: SaveConfig = serde_json::from_str(&data)?;
    Ok(cfg)
}

/// Salva config atomicamente (tmp + rename).
pub fn save_config(path: &Path, config: &SaveConfig) -> Result<(), SaveError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_string_pretty(config)?;
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Backup de saves.json antes de migração. Retorna caminho do backup se criado.
pub fn backup(path: &Path) -> Result<Option<PathBuf>, SaveError> {
    if !path.exists() {
        return Ok(None);
    }
    let bak = path.with_extension("json.bak");
    fs::copy(path, &bak)?;
    Ok(Some(bak))
}

/// Migra config: faz backup (se autorizado), valida, escreve nova config.
/// Nunca sobrescreve mundos existentes: se `worlds` já existe e contém dados,
/// e a nova config aponta para o mesmo path, mantém; se aponta para path
/// existente com conteúdo diferente, erro WouldOverwrite.
pub fn migrate(config_path: &Path, new_config: &SaveConfig) -> Result<ResolvedPaths, SaveError> {
    let config_dir = config_path.parent().unwrap_or_else(|| Path::new("."));
    // backup
    if new_config.options.backup_before_migration {
        let _ = backup(config_path)?;
    }
    // se existe config antiga, verificar mundos
    if config_path.exists() {
        if let Ok(old) = load_config(config_path) {
            let old_resolved = resolve(&old, config_dir)?;
            let new_resolved = resolve(new_config, config_dir)?;
            // anti-sobrescrita: se worlds path mudou mas o antigo existe com conteúdo,
            // não deletar; apenas avisar via WouldOverwrite se o novo já existe e difere
            if old_resolved.worlds != new_resolved.worlds
                && old_resolved.worlds.exists()
                && new_resolved.worlds.exists()
            {
                // ambos existem com conteúdo potencialmente diferente → bloquear
                return Err(SaveError::WouldOverwrite(new_resolved.worlds));
            }
        }
    }
    let resolved = resolve(new_config, config_dir)?;
    save_config(config_path, new_config)?;
    Ok(resolved)
}

/// Cria diretórios ausentes apenas se autorizado.
pub fn ensure_directories(resolved: &ResolvedPaths, authorized: bool) -> Result<(), SaveError> {
    if !authorized {
        // verificar se todos existem; se algum ausente → erro
        for (_, p) in resolved.as_pairs() {
            if !p.exists() {
                return Err(SaveError::CreationNotAuthorized);
            }
        }
        return Ok(());
    }
    for (_, p) in resolved.as_pairs() {
        fs::create_dir_all(p)?;
    }
    Ok(())
}

/// Valida que um diretório de mundos não será sobrescrito (existe e não vazio).
pub fn worlds_safe_to_write(worlds: &Path) -> bool {
    if !worlds.exists() {
        return true;
    }
    // se existe mas vazio, pode escrever
    match fs::read_dir(worlds) {
        Ok(mut it) => it.next().is_none(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn expand_tilde_home() {
        std::env::set_var("HOME", "/home/tester");
        let p = expand_tilde("~/foo/bar");
        assert_eq!(p, PathBuf::from("/home/tester/foo/bar"));
    }

    #[test]
    fn expand_tilde_no_tilde() {
        let p = expand_tilde("/abs/path");
        assert_eq!(p, PathBuf::from("/abs/path"));
    }

    #[test]
    fn resolve_relative_anchors_config_dir() {
        let cfg_dir = Path::new("/cfg");
        let r = resolve_path("worlds", cfg_dir);
        assert_eq!(r, PathBuf::from("/cfg/worlds"));
    }

    #[test]
    fn resolve_absolute_unchanged() {
        let cfg_dir = Path::new("/cfg");
        let r = resolve_path("/data/worlds", cfg_dir);
        assert_eq!(r, PathBuf::from("/data/worlds"));
    }

    #[test]
    fn roundtrip_config() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("saves.json");
        let cfg = SaveConfig::from_template();
        save_config(&path, &cfg).unwrap();
        let loaded = load_config(&path).unwrap();
        assert_eq!(loaded, cfg);
    }

    #[test]
    fn resolve_version_check() {
        let dir = tempdir().unwrap();
        let mut cfg = SaveConfig::from_template();
        cfg.version = 99;
        let res = resolve(&cfg, dir.path());
        assert!(matches!(res, Err(SaveError::BadVersion(99, 1))));
    }

    #[test]
    fn backup_creates_bak() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("saves.json");
        let cfg = SaveConfig::from_template();
        save_config(&path, &cfg).unwrap();
        let bak = backup(&path).unwrap();
        assert!(bak.is_some());
        assert!(path.with_extension("json.bak").exists());
    }

    #[test]
    fn backup_missing_returns_none() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nope.json");
        assert!(backup(&path).unwrap().is_none());
    }

    #[test]
    fn ensure_dirs_not_authorized_fails_if_missing() {
        let dir = tempdir().unwrap();
        let resolved = ResolvedPaths {
            worlds: dir.path().join("w"),
            behavior_packs: dir.path().join("bp"),
            resource_packs: dir.path().join("rp"),
            config: dir.path().join("c"),
            screenshots: dir.path().join("s"),
            logs: dir.path().join("l"),
        };
        assert!(ensure_directories(&resolved, false).is_err());
    }

    #[test]
    fn ensure_dirs_authorized_creates() {
        let dir = tempdir().unwrap();
        let resolved = ResolvedPaths {
            worlds: dir.path().join("w"),
            behavior_packs: dir.path().join("bp"),
            resource_packs: dir.path().join("rp"),
            config: dir.path().join("c"),
            screenshots: dir.path().join("s"),
            logs: dir.path().join("l"),
        };
        ensure_directories(&resolved, true).unwrap();
        assert!(resolved.worlds.exists());
    }

    #[test]
    fn migrate_backs_up_and_writes() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("saves.json");
        let cfg = SaveConfig::from_template();
        save_config(&path, &cfg).unwrap();
        let mut new_cfg = cfg.clone();
        new_cfg.paths.worlds = dir.path().join("newworlds").to_string_lossy().to_string();
        let resolved = migrate(&path, &new_cfg).unwrap();
        assert!(path.with_extension("json.bak").exists());
        assert!(resolved.worlds.ends_with("newworlds"));
    }

    #[test]
    fn worlds_safe_to_write_empty_or_missing() {
        let dir = tempdir().unwrap();
        let empty = dir.path().join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert!(worlds_safe_to_write(&empty));
        assert!(worlds_safe_to_write(&dir.path().join("missing")));
    }

    #[test]
    fn worlds_safe_false_if_nonempty() {
        let dir = tempdir().unwrap();
        let d = dir.path().join("nonempty");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("x.txt"), "hi").unwrap();
        assert!(!worlds_safe_to_write(&d));
    }

    #[test]
    fn template_parses() {
        let raw = include_str!("../../../saves.json");
        let cfg: SaveConfig = serde_json::from_str(raw).unwrap();
        assert_eq!(cfg.version, 1);
    }
}
