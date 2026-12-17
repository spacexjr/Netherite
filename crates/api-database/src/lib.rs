//! Catalog of GDK/Win32/Xbox APIs with their porting status and evidence.
//!
//! The database is intentionally plain data: entries are created by the CLI
//! and by tests, and every entry must cite where the usage was observed.
//! Statuses follow `AGENTS.md` §6 and are never inferred from "it compiles".

/// Porting status of a single API (AGENTS.md §6 taxonomy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ApiStatus {
    NaoAnalisada,
    Analisada,
    Documentada,
    EmDesenvolvimento,
    Implementada,
    Testada,
    Compativel,
}

impl ApiStatus {
    /// Parse the canonical label used in reports.
    pub fn from_label(label: &str) -> Option<Self> {
        Some(match label {
            "NaoAnalisada" | "Não analisada" => Self::NaoAnalisada,
            "Analisada" => Self::Analisada,
            "Documentada" => Self::Documentada,
            "EmDesenvolvimento" | "Em desenvolvimento" => Self::EmDesenvolvimento,
            "Implementada" => Self::Implementada,
            "Testada" => Self::Testada,
            "Compativel" | "Compatível" => Self::Compativel,
            _ => return None,
        })
    }

    /// Canonical label.
    pub fn label(self) -> &'static str {
        match self {
            Self::NaoAnalisada => "NaoAnalisada",
            Self::Analisada => "Analisada",
            Self::Documentada => "Documentada",
            Self::EmDesenvolvimento => "EmDesenvolvimento",
            Self::Implementada => "Implementada",
            Self::Testada => "Testada",
            Self::Compativel => "Compativel",
        }
    }
}

/// Portability class of the DLL that owns the API (AGENTS.md §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DllClass {
    /// Compatible as-is.
    A,
    /// Reimplementable in Rust.
    B,
    /// Requires C/C++ for ABI reasons.
    C,
    /// Depends on the GDK.
    D,
    /// External Microsoft/Xbox service.
    E,
    /// Not portable / technical blocker.
    F,
}

impl DllClass {
    /// Parse a single class letter.
    pub fn from_letter(letter: &str) -> Option<Self> {
        Some(match letter {
            "A" => Self::A,
            "B" => Self::B,
            "C" => Self::C,
            "D" => Self::D,
            "E" => Self::E,
            "F" => Self::F,
            _ => return None,
        })
    }

    /// Single letter.
    pub fn letter(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
        }
    }
}

/// One API entry with evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiEntry {
    /// API name as it appears in the binary (`XUserAddAsync`, `CreateFileW`, ...).
    pub name: String,
    /// Interface identifier when the API is reached through `QueryApiImpl`.
    pub iid: Option<String>,
    /// Current porting status.
    pub status: ApiStatus,
    /// Portability class of the owning module.
    pub dll_class: DllClass,
    /// Where the usage was observed (`analysis/reports/...`, VA, ...).
    pub evidence: String,
    /// Free-form notes.
    pub notes: Option<String>,
}

/// Evidence record pointing at a concrete location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiEvidence {
    /// File that contains the evidence.
    pub source_file: String,
    /// Optional virtual address.
    pub va: Option<String>,
    /// Kind of evidence (`call-site`, `rtti`, `string`, ...).
    pub kind: String,
    /// What the evidence shows.
    pub description: String,
}

/// Catalog of APIs.
#[derive(Debug, Default, Clone)]
pub struct ApiDatabase {
    entries: Vec<ApiEntry>,
}

impl ApiDatabase {
    /// Empty catalog.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace an entry (keyed by `name`).
    pub fn add(&mut self, entry: ApiEntry) {
        match self.entries.iter_mut().find(|e| e.name == entry.name) {
            Some(existing) => *existing = entry,
            None => self.entries.push(entry),
        }
    }

    /// Look up by exact name.
    pub fn get(&self, name: &str) -> Option<&ApiEntry> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// All entries with a given status.
    pub fn by_status(&self, status: ApiStatus) -> Vec<&ApiEntry> {
        self.entries.iter().filter(|e| e.status == status).collect()
    }

    /// All entries with a given class.
    pub fn by_class(&self, class: DllClass) -> Vec<&ApiEntry> {
        self.entries
            .iter()
            .filter(|e| e.dll_class == class)
            .collect()
    }

    /// All entries, in insertion order.
    pub fn entries(&self) -> &[ApiEntry] {
        &self.entries
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when the catalog is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Parse the report format used in `analysis/`:
///
/// ```text
/// name | status | class | iid | evidence | notes
/// ```
///
/// The last three fields are optional (trailing `|` may be omitted). An
/// unknown status or class is an error rather than a silent default, so a typo
/// cannot downgrade an API to "NaoAnalisada" without notice.
pub fn from_text(text: &str) -> Result<ApiDatabase, String> {
    let mut db = ApiDatabase::new();
    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('|').map(str::trim).collect();
        if fields.len() < 3 {
            return Err(format!(
                "line {}: expected at least 'name | status | class', got {line:?}",
                line_no + 1
            ));
        }
        let name = fields[0];
        if name.is_empty() {
            return Err(format!("line {}: empty API name", line_no + 1));
        }
        let status = ApiStatus::from_label(fields[1]).ok_or_else(|| {
            format!(
                "line {}: unknown status {:?} (expected one of NaoAnalisada, Analisada, \
                 Documentada, EmDesenvolvimento, Implementada, Testada, Compativel)",
                line_no + 1,
                fields[1]
            )
        })?;
        let dll_class = DllClass::from_letter(fields[2]).ok_or_else(|| {
            format!(
                "line {}: unknown class {:?} (expected A..F)",
                line_no + 1,
                fields[2]
            )
        })?;

        let optional = |index: usize| -> Option<String> {
            fields
                .get(index)
                .map(|s| s.to_string())
                .filter(|s| !s.is_empty())
        };

        db.add(ApiEntry {
            name: name.to_string(),
            iid: optional(3),
            evidence: optional(4).unwrap_or_default(),
            notes: optional(5),
            status,
            dll_class,
        });
    }
    Ok(db)
}

/// Catalog of the APIs examined so far, each with the evidence that backs its
/// status. Kept in code so `netherite report` can print it without parsing a
/// hand-maintained file.
///
/// Statuses are deliberately conservative: an API is `Documentada` when its
/// call path or signature is recorded, `EmDesenvolvimento` when a partial
/// implementation exists, and never `Implementada`/`Testada` without code and
/// tests.
pub fn bundled_catalog() -> ApiDatabase {
    fn entry(
        name: &str,
        iid: Option<&str>,
        status: ApiStatus,
        class: DllClass,
        evidence: &str,
        notes: &str,
    ) -> ApiEntry {
        ApiEntry {
            name: name.to_string(),
            iid: iid.map(str::to_string),
            status,
            dll_class: class,
            evidence: evidence.to_string(),
            notes: Some(notes.to_string()),
        }
    }

    let mut db = ApiDatabase::new();
    db.add(entry(
        "QueryApiImpl",
        None,
        ApiStatus::EmDesenvolvimento,
        DllClass::D,
        "analysis/reports/exe-gdk-decompilation.md §9.3",
        "export ABI implementado em gdk-runtime; nenhuma vtable registrada ainda",
    ));
    db.add(entry(
        "XGameRuntimeInitialize",
        None,
        ApiStatus::Documentada,
        DllClass::D,
        "analysis/reports/exe-gdk-decompilation.md §9.1",
        "versões esperadas (0x6336,0x2712)/(0x65f400001ea9) registradas",
    ));
    db.add(entry(
        "XUserAddAsync",
        Some("01ACD177-91F9-4763-A38E-CCBB55CE32E0"),
        ApiStatus::Documentada,
        DllClass::D,
        "analysis/reports/xuser-addasync.md",
        "thunk 0x14e936794; vtable slot 0x38; call site 0x14007a882 com options=1 e XAsyncBlock; assinatura HRESULT(uint32_t, XAsyncBlock*)",
    ));
    db.add(entry(
        "XUserAddResult",
        Some("01ACD177-91F9-4763-A38E-CCBB55CE32E0"),
        ApiStatus::Documentada,
        DllClass::D,
        "analysis/reports/xuser-iid-01acd177.md",
        "thunk 0x14e93680c; vtable slot 0x40; em 0x140cf4920 recebe XAsyncBlock* e devolve o XUserHandle",
    ));
    db.add(entry(
        "XUserCloseHandle",
        Some("01ACD177-91F9-4763-A38E-CCBB55CE32E0"),
        ApiStatus::Documentada,
        DllClass::D,
        "analysis/reports/xuser-iid-01acd177.md",
        "thunk 0x14e9366c0; vtable slot 0x20; unico slot (ptr)->void, chamado em toda limpeza de handle",
    ));
    db.add(entry(
        "XUserChangeEvent",
        None,
        ApiStatus::Documentada,
        DllClass::D,
        "analysis/reports/exe-gdk-surface.tsv (RTTI XalApiWrapper)",
        "callback registrado por userRegisterChangeEventHandler",
    ));
    // XUser slots implemented in gdk-runtime (code exists; dedicated tests pending).
    for (name, slot, note) in [
        (
            "XUserDuplicateHandle",
            "0x18",
            "RTTI: userDuplicateHandle; slot implementado clonando handle",
        ),
        (
            "XUserGetId",
            "0x58",
            "RTTI: userGetId; slot implementado lendo XUID da conta ativa",
        ),
        (
            "XUserGetGamertag",
            "0xc8",
            "RTTI: userGetGamertag; slot implementado lendo handle",
        ),
        (
            "XUserRegisterForChangeEvent",
            "0x108",
            "RTTI: userRegisterChangeEventHandler; slot implementado",
        ),
        (
            "XUserUnregisterForChangeEvent",
            "0x110",
            "RTTI: userUnregisterChangeEventHandler; slot implementado",
        ),
    ] {
        db.add(entry(
            name,
            Some("01ACD177-91F9-4763-A38E-CCBB55CE32E0"),
            ApiStatus::Documentada,
            DllClass::D,
            "analysis/reports/xuser-rtti-names.md",
            &format!("thunk slot {}; {}", slot, note),
        ));
    }
    // XUser slots not yet implemented (RTTI names recovered, no slot mapping).
    for name in [
        "XUserGetAgeGroup",
        "XUserIsGuest",
        "XUserCheckPrivilege",
        "XUserGetLocalId",
        "XUserGetGamertagSize",
        "XUserGetTokenAndSignatureSilentlyAsync",
        "XUserGetTokenAndSignatureSilentlyResult",
        "XUserGetTokenAndSignatureSilentlyResultSize",
    ] {
        db.add(entry(
            name,
            Some("01ACD177-91F9-4763-A38E-CCBB55CE32E0"),
            ApiStatus::Analisada,
            DllClass::D,
            "analysis/reports/xuser-rtti-names.md",
            "RTTI: nome recuperado de XalApiWrapper; slot não mapeado (sem xref de call site)",
        ));
    }
    db.add(entry(
        "XStoreContextHandle",
        None,
        ApiStatus::Documentada,
        DllClass::D,
        "analysis/reports/exe-gdk-surface.tsv (OneStore)",
        "tipo citado em OneStoreAccessTokenFetcher; nenhum nome XStore* no binário",
    ));
    db.add(entry(
        "XTaskQueueCreate",
        None,
        ApiStatus::EmDesenvolvimento,
        DllClass::D,
        "analysis/reports/exe-gdk-surface.tsv (XTaskQueueObject RTTI)",
        "fila real com thread de trabalho em task-queue; dispatch ports pendentes",
    ));
    db.add(entry(
        "XGameSave*",
        None,
        ApiStatus::NaoAnalisada,
        DllClass::D,
        "0 ocorrências no EXE",
        "saves cobertos por GAME_DIR/saves.json (ADR 0005)",
    ));
    db
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, status: ApiStatus, class: DllClass) -> ApiEntry {
        ApiEntry {
            name: name.to_string(),
            iid: None,
            status,
            dll_class: class,
            evidence: "analysis/reports/test.tsv".to_string(),
            notes: None,
        }
    }

    #[test]
    fn add_replaces_entries_with_the_same_name() {
        let mut db = ApiDatabase::new();
        db.add(entry("XUserAddAsync", ApiStatus::Analisada, DllClass::D));
        db.add(entry("XUserAddAsync", ApiStatus::Documentada, DllClass::E));
        assert_eq!(db.len(), 1);
        assert_eq!(
            db.get("XUserAddAsync").unwrap().status,
            ApiStatus::Documentada
        );
        assert_eq!(db.get("XUserAddAsync").unwrap().dll_class, DllClass::E);
    }

    #[test]
    fn filters_by_status_and_class() {
        let mut db = ApiDatabase::new();
        db.add(entry("A", ApiStatus::Implementada, DllClass::D));
        db.add(entry("B", ApiStatus::Implementada, DllClass::B));
        db.add(entry("C", ApiStatus::Testada, DllClass::D));
        assert_eq!(db.by_status(ApiStatus::Implementada).len(), 2);
        assert_eq!(db.by_class(DllClass::D).len(), 2);
        assert!(db.by_status(ApiStatus::Compativel).is_empty());
    }

    #[test]
    fn parses_full_rows() {
        let text = "\
            XUserAddAsync | Documentada | D | 073B7DCB-1FCF-4030-94BE-E3C9EB623428 | \
            analysis/reports/exe-gdk-surface.tsv:114 | aguarda ABI\n";
        let db = from_text(text).unwrap();
        let e = db.get("XUserAddAsync").unwrap();
        assert_eq!(e.status, ApiStatus::Documentada);
        assert_eq!(e.dll_class, DllClass::D);
        assert_eq!(
            e.iid.as_deref(),
            Some("073B7DCB-1FCF-4030-94BE-E3C9EB623428")
        );
        assert!(e.notes.is_some());
    }

    #[test]
    fn parses_minimal_rows_and_skips_comments() {
        let text = "# name | status | class\n\nOpenProcess | Analisada | C\n";
        let db = from_text(text).unwrap();
        assert_eq!(db.len(), 1);
        let e = db.get("OpenProcess").unwrap();
        assert!(e.iid.is_none());
        assert_eq!(e.evidence, "");
    }

    #[test]
    fn rejects_unknown_status_instead_of_defaulting() {
        let err = from_text("X | Bogus | D").unwrap_err();
        assert!(err.contains("unknown status"), "{err}");
    }

    #[test]
    fn rejects_unknown_class_and_short_rows() {
        assert!(from_text("X | Analisada | Z").is_err());
        assert!(from_text("X | Analisada").is_err());
        assert!(from_text(" | Analisada | D").is_err());
    }

    #[test]
    fn bundled_catalog_is_non_empty_and_consistent() {
        let db = bundled_catalog();
        assert!(db.len() >= 5);
        for entry in db.entries() {
            assert!(!entry.evidence.is_empty(), "{} has no evidence", entry.name);
            // Nothing is claimed as implemented until it has code + tests.
            assert!(entry.status < ApiStatus::Implementada);
        }
    }

    #[test]
    fn status_and_class_labels_round_trip() {
        for status in [
            ApiStatus::NaoAnalisada,
            ApiStatus::Analisada,
            ApiStatus::Documentada,
            ApiStatus::EmDesenvolvimento,
            ApiStatus::Implementada,
            ApiStatus::Testada,
            ApiStatus::Compativel,
        ] {
            assert_eq!(ApiStatus::from_label(status.label()), Some(status));
        }
        for class in [
            DllClass::A,
            DllClass::B,
            DllClass::C,
            DllClass::D,
            DllClass::E,
            DllClass::F,
        ] {
            assert_eq!(DllClass::from_letter(class.letter()), Some(class));
        }
    }
}
