//! API database for GDK/Win32/Xbox interfaces.

/// Status de uma API no portamento
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ApiStatus {
    NaoAnalisada,
    Analisada,
    Documentada,
    EmDesenvolvimento,
    Implementada,
    Testada,
    Compatível,
}

/// Classificação de dependência de DLL
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum DllClass {
    A,
    B,
    C,
    D,
    E,
    F,
}

/// Uma API do GDK/Win32/Xbox com evidência de uso
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ApiEntry {
    pub name: String,
    pub iid: Option<String>,
    pub status: ApiStatus,
    pub dll_class: DllClass,
    pub evidence: String,
    pub notes: Option<String>,
}

/// Catálogo simples de APIs do projeto
pub struct ApiDatabase {
    entries: Vec<ApiEntry>,
}

impl Default for ApiDatabase {
    fn default() -> Self {
        Self { entries: Vec::new() }
    }
}

impl ApiDatabase {
    /// Criar banco de dados vazio
    pub fn new() -> Self {
        Self::default()
    }

    /// Adicionar uma entrada de API (atualiza se já existir)
    pub fn add(&mut self, entry: ApiEntry) {
        if let Some(existing) = self.entries.iter_mut().find(|e| e.name == entry.name) {
            *existing = entry;
        } else {
            self.entries.push(entry);
        }
    }

    /// Buscar API por nome
    pub fn get(&self, name: &str) -> Option<&ApiEntry> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// Listar APIs por status
    pub fn by_status(&self, status: &ApiStatus) -> Vec<ApiEntry> {
        self.entries
            .iter()
            .filter(|e| e.status == *status)
            .cloned()
            .collect()
    }
}

/// Evidência de uso de API (baseada em análise real)
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ApiEvidence {
    pub source_file: String,
    pub va: Option<String>,
    pub r#type: String,
    pub description: String,
}
