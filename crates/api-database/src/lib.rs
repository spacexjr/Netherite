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

impl ApiDatabase {
    /// Criar um novo banco de dados vazio.
    pub fn new() -> Self {
        Self { entries: Vec::new() }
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

// Função de conveniência para criar banco a partir de texto formatado
/// Parse format: "Nome | Status | Classe | Evidência" (linhas separadas por |)
/// Retorna Result para compatibilidade com error handling.
pub fn from_text(text: &str) -> Result<ApiDatabase, String> {
    let mut db = ApiDatabase::new();
    // Parse simples linha por linha: "Nome | Status | Classe | Evidência"
    for line in text.lines() {
        let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
        if parts.len() >= 3 {
            let name = parts[0].to_string();
            let status = match parts[1] {
                "Analisada" => ApiStatus::Analisada,
                "Documentada" => ApiStatus::Documentada,
                "EmDesenvolvimento" => ApiStatus::EmDesenvolvimento,
                "Implementada" => ApiStatus::Implementada,
                "Testada" => ApiStatus::Testada,
                "Compatível" => ApiStatus::Compatível,
                _ => ApiStatus::NaoAnalisada,
            };
            let dll_class = match parts[2] {
                "A" => DllClass::A,
                "B" => DllClass::B,
                "C" => DllClass::C,
                "D" => DllClass::D,
                "E" => DllClass::E,
                "F" => DllClass::F,
                _ => DllClass::A,
            };
            let iid = if parts.len() > 3 && !parts[3].is_empty() {
                Some(parts[3].to_string())
            } else {
                None
            };
            let evidence = if parts.len() > 4 {
                parts[4].to_string()
            } else {
                String::new()
            };
            let notes = if parts.len() > 5 && !parts[5].is_empty() {
                Some(parts[5].to_string())
            } else {
                None
            };

            db.add(ApiEntry {
                name,
                iid,
                status,
                dll_class,
                evidence,
                notes,
            });
        }
    }
    Ok(db)
}
