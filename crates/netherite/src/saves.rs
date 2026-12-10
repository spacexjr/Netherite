//! Save-directory configuration.
//!
//! `saves.json` lives **inside the game folder**, next to
//! `Minecraft.Windows.exe` (ADR 0004/0005), so an installation can point
//! worlds/config/logs anywhere without touching the original game files.
//! Nothing is written unless the user asks for it (`--init`, `--create`).
//!
//! The workspace has no external crates, so this module carries a small,
//! strict JSON reader for exactly the schema documented in
//! `docs/adr/0005-saves-config.md`.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// File name inside the game folder.
pub const CONFIG_NAME: &str = "saves.json";
/// Environment override, mainly for tests and unusual installs.
pub const CONFIG_ENV: &str = "NETHERITE_SAVES_CONFIG";

/// Logical save locations the game/tools may write to.
pub const PATH_KEYS: [&str; 6] = [
    "worlds",
    "behavior_packs",
    "resource_packs",
    "config",
    "screenshots",
    "logs",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub preserve_original: bool,
    pub create_missing_directories: bool,
    pub backup_before_migration: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            preserve_original: true,
            create_missing_directories: false,
            backup_before_migration: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SavesConfig {
    pub version: u32,
    /// Raw values from the file, exactly as written.
    pub paths: BTreeMap<String, String>,
    pub options: Options,
    /// Where the config was read from (its directory anchors relative paths).
    pub source: PathBuf,
}

#[derive(Debug)]
pub enum SavesError {
    Io(std::io::Error),
    Json(String),
    Invalid(String),
}

impl fmt::Display for SavesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SavesError::Io(e) => write!(f, "io error: {e}"),
            SavesError::Json(m) => write!(f, "invalid JSON: {m}"),
            SavesError::Invalid(m) => write!(f, "invalid saves.json: {m}"),
        }
    }
}

impl std::error::Error for SavesError {}

impl From<std::io::Error> for SavesError {
    fn from(e: std::io::Error) -> Self {
        SavesError::Io(e)
    }
}

/// Location of the config for an installation: `GAME_DIR/saves.json`,
/// unless `$NETHERITE_SAVES_CONFIG` points somewhere else.
pub fn discover(game_dir: &Path) -> PathBuf {
    if let Some(p) = std::env::var_os(CONFIG_ENV) {
        return PathBuf::from(p);
    }
    game_dir.join(CONFIG_NAME)
}

/// Default document written by `netherite saves --init`. Save data lives in
/// the user's data directory, never inside the game folder.
pub fn default_document() -> String {
    let mut out = String::from("{\n  \"version\": 1,\n  \"paths\": {\n");
    let keys = PATH_KEYS;
    for (i, key) in keys.iter().enumerate() {
        let comma = if i + 1 == keys.len() { "" } else { "," };
        out.push_str(&format!(
            "    \"{key}\": \"~/.local/share/netherite/{key}\"{comma}\n"
        ));
    }
    out.push_str(
        "  },\n  \"options\": {\n    \"preserve_original\": true,\n    \"create_missing_directories\": false,\n    \"backup_before_migration\": true\n  }\n}\n",
    );
    out
}

/// Write the default config **only if it does not exist**. Additive: an
/// existing file is never overwritten.
pub fn init(game_dir: &Path) -> Result<PathBuf, SavesError> {
    let path = discover(game_dir);
    if path.exists() {
        return Err(SavesError::Invalid(format!(
            "{} already exists; refusing to overwrite",
            path.display()
        )));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, default_document())?;
    Ok(path)
}

impl SavesConfig {
    /// Expand `~` and resolve relative paths against the config file's own
    /// directory (the game folder for a standard install).
    pub fn resolve(&self, key: &str) -> Option<PathBuf> {
        let raw = self.paths.get(key)?;
        let expanded = expand_tilde(raw);
        let p = PathBuf::from(expanded);
        if p.is_absolute() {
            Some(normalize(&p))
        } else {
            let base = self.source.parent().unwrap_or(Path::new("."));
            Some(normalize(&base.join(p)))
        }
    }

    pub fn resolved_paths(&self) -> BTreeMap<String, PathBuf> {
        self.paths
            .keys()
            .filter_map(|k| self.resolve(k).map(|p| (k.clone(), p)))
            .collect()
    }
}

/// Lexically normalize `.`/`..` without touching the filesystem (paths may
/// not exist yet). A leading `..` is preserved rather than silently dropped.
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn expand_tilde(raw: &str) -> String {
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join(rest)
                .to_string_lossy()
                .into_owned();
        }
    }
    raw.to_string()
}

// ---------------------------------------------------------------------------
// JSON reader (strict subset: object/string/number/bool/null/array)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Str(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn err<T>(&self, msg: &str) -> Result<T, SavesError> {
        Err(SavesError::Json(format!("{msg} at byte {}", self.pos)))
    }

    fn skip_ws(&mut self) {
        while matches!(self.bytes.get(self.pos), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn expect(&mut self, b: u8) -> Result<(), SavesError> {
        self.skip_ws();
        if self.peek() != Some(b) {
            return self.err(&format!("expected '{}'", b as char));
        }
        self.pos += 1;
        Ok(())
    }

    fn parse_value(&mut self) -> Result<Json, SavesError> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => Ok(Json::Str(self.parse_string()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(),
            Some(_) => self.err("unexpected character"),
            None => self.err("unexpected end of input"),
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Result<Json, SavesError> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            self.err("invalid literal")
        }
    }

    fn parse_number(&mut self) -> Result<Json, SavesError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == b'.' || c == b'e' || c == b'E' || c == b'+' || c == b'-')
        {
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| SavesError::Json("invalid utf-8 in number".into()))?;
        text.parse::<f64>()
            .map(Json::Number)
            .map_err(|_| SavesError::Json(format!("invalid number `{text}`")))
    }

    fn parse_string(&mut self) -> Result<String, SavesError> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let Some(c) = self.peek() else {
                return self.err("unterminated string");
            };
            self.pos += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(esc) = self.peek() else {
                        return self.err("unterminated escape");
                    };
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or_else(|| SavesError::Json("short \\u escape".into()))?;
                            let hex = std::str::from_utf8(hex)
                                .map_err(|_| SavesError::Json("invalid \\u escape".into()))?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| SavesError::Json("invalid \\u escape".into()))?;
                            self.pos += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return self.err("invalid escape"),
                    }
                }
                _ => {
                    // The input is &str, so multi-byte sequences are valid UTF-8.
                    if c < 0x80 {
                        out.push(c as char);
                    } else {
                        let start = self.pos - 1;
                        let len = utf8_len(c);
                        let slice = self
                            .bytes
                            .get(start..start + len)
                            .ok_or_else(|| SavesError::Json("truncated utf-8".into()))?;
                        out.push_str(
                            std::str::from_utf8(slice)
                                .map_err(|_| SavesError::Json("invalid utf-8".into()))?,
                        );
                        self.pos = start + len;
                    }
                }
            }
        }
    }

    fn parse_array(&mut self) -> Result<Json, SavesError> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Array(items));
                }
                _ => return self.err("expected ',' or ']'"),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, SavesError> {
        self.expect(b'{')?;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Object(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.expect(b':')?;
            let value = self.parse_value()?;
            map.insert(key, value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Object(map));
                }
                _ => return self.err("expected ',' or '}'"),
            }
        }
    }
}

fn utf8_len(first: u8) -> usize {
    match first {
        0x00..=0x7f => 1,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        _ => 4,
    }
}

fn parse_json(text: &str) -> Result<Json, SavesError> {
    let mut p = Parser::new(text);
    let v = p.parse_value()?;
    p.skip_ws();
    if p.peek().is_some() {
        return Err(SavesError::Json(format!("trailing data at byte {}", p.pos)));
    }
    Ok(v)
}

fn as_bool(obj: &BTreeMap<String, Json>, key: &str, default: bool) -> Result<bool, SavesError> {
    match obj.get(key) {
        None => Ok(default),
        Some(Json::Bool(b)) => Ok(*b),
        Some(_) => Err(SavesError::Invalid(format!(
            "options.{key} must be a boolean"
        ))),
    }
}

/// Parse and validate a `saves.json` document.
pub fn parse(text: &str, source: PathBuf) -> Result<SavesConfig, SavesError> {
    let root = parse_json(text)?;
    let Json::Object(obj) = root else {
        return Err(SavesError::Invalid("top level must be an object".into()));
    };

    let version = match obj.get("version") {
        Some(Json::Number(n)) if *n >= 1.0 && n.fract() == 0.0 => *n as u32,
        Some(_) => {
            return Err(SavesError::Invalid(
                "version must be an integer >= 1".into(),
            ))
        }
        None => return Err(SavesError::Invalid("missing `version`".into())),
    };

    let Json::Object(raw_paths) = obj
        .get("paths")
        .ok_or_else(|| SavesError::Invalid("missing `paths`".into()))?
    else {
        return Err(SavesError::Invalid("`paths` must be an object".into()));
    };

    let mut paths = BTreeMap::new();
    for (key, value) in raw_paths {
        let Json::Str(s) = value else {
            return Err(SavesError::Invalid(format!("paths.{key} must be a string")));
        };
        if s.trim().is_empty() {
            return Err(SavesError::Invalid(format!("paths.{key} is empty")));
        }
        paths.insert(key.clone(), s.clone());
    }

    let unknown: Vec<&String> = paths
        .keys()
        .filter(|k| !PATH_KEYS.contains(&k.as_str()))
        .collect();
    if !unknown.is_empty() {
        return Err(SavesError::Invalid(format!(
            "unknown path key(s): {}",
            unknown
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }

    let options = match obj.get("options") {
        None => Options::default(),
        Some(Json::Object(o)) => Options {
            preserve_original: as_bool(o, "preserve_original", true)?,
            create_missing_directories: as_bool(o, "create_missing_directories", false)?,
            backup_before_migration: as_bool(o, "backup_before_migration", true)?,
        },
        Some(_) => return Err(SavesError::Invalid("`options` must be an object".into())),
    };

    Ok(SavesConfig {
        version,
        paths,
        options,
        source,
    })
}

/// Load `GAME_DIR/saves.json` (or `$NETHERITE_SAVES_CONFIG`).
pub fn load(game_dir: &Path) -> Result<SavesConfig, SavesError> {
    let path = discover(game_dir);
    let text = fs::read_to_string(&path)?;
    parse(&text, path)
}

/// Create the directories declared by the config, but only when
/// `options.create_missing_directories` allows it. Returns what was created.
pub fn create_dirs(config: &SavesConfig) -> Result<Vec<PathBuf>, SavesError> {
    if !config.options.create_missing_directories {
        return Err(SavesError::Invalid(
            "create_missing_directories is false; set it in saves.json first".into(),
        ));
    }
    let mut created = Vec::new();
    for path in config.resolved_paths().values() {
        if !path.exists() {
            fs::create_dir_all(path)?;
            created.push(path.clone());
        }
    }
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(text: &str) -> Result<SavesConfig, SavesError> {
        parse(text, PathBuf::from("/games/mc/saves.json"))
    }

    #[test]
    fn default_document_round_trips() {
        let c = cfg(&default_document()).expect("default parses");
        assert_eq!(c.version, 1);
        assert_eq!(c.paths.len(), PATH_KEYS.len());
        assert!(c.options.preserve_original);
        assert!(!c.options.create_missing_directories);
        let worlds = c.resolve("worlds").unwrap();
        assert!(worlds.ends_with("netherite/worlds"));
        assert!(worlds.is_absolute(), "~ must expand to an absolute path");
    }

    #[test]
    fn relative_paths_anchor_on_config_dir() {
        let text = r#"{"version":1,"paths":{"worlds":"saves/worlds"}}"#;
        let c = cfg(text).unwrap();
        assert_eq!(
            c.resolve("worlds").unwrap(),
            PathBuf::from("/games/mc/saves/worlds")
        );
        assert!(c.options.backup_before_migration);
    }

    #[test]
    fn rejects_unknown_keys_and_bad_types() {
        let text = r#"{"version":1,"paths":{"worlds":"a","nope":"b"}}"#;
        assert!(matches!(cfg(text), Err(SavesError::Invalid(_))));
        let text = r#"{"version":"1","paths":{"worlds":"a"}}"#;
        assert!(matches!(cfg(text), Err(SavesError::Invalid(_))));
        let text = r#"{"version":1,"paths":{"worlds":5}}"#;
        assert!(matches!(cfg(text), Err(SavesError::Invalid(_))));
        let text = r#"{"version":1,"paths":{"worlds":"a"},"options":{"preserve_original":"yes"}}"#;
        assert!(matches!(cfg(text), Err(SavesError::Invalid(_))));
    }

    #[test]
    fn rejects_malformed_json() {
        for text in [
            "",
            "{",
            "{\"version\":1,",
            "{\"version\":1,\"paths\":{\"worlds\":\"a\"}} x",
            "{\"version\":1,\"paths\":{\"worlds\":\"a\\q\"}}",
        ] {
            assert!(
                matches!(cfg(text), Err(SavesError::Json(_))),
                "text: {text}"
            );
        }
    }

    #[test]
    fn normalizes_dot_segments_without_touching_disk() {
        assert_eq!(normalize(Path::new("/a/./b/../c")), PathBuf::from("/a/c"));
        assert_eq!(normalize(Path::new("../x")), PathBuf::from("../x"));
    }
}
