use serde::Serialize;

/// Atividade (Rich Presence) exibida no perfil do usuário.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Activity {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub activity_type: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamps: Option<Timestamps>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<Assets>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party: Option<Party>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<Secrets>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub buttons: Vec<Button>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Timestamps {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Assets {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_text: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Party {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// `[tamanho_atual, tamanho_máximo]`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[u32; 2]>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Secrets {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "spectate")]
    pub spectate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "match")]
    pub match_secret: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Button {
    pub label: String,
    pub url: String,
}

impl Activity {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn details(mut self, v: impl Into<String>) -> Self {
        self.details = Some(v.into());
        self
    }

    pub fn state(mut self, v: impl Into<String>) -> Self {
        self.state = Some(v.into());
        self
    }

    /// Início em segundos Unix (mostra "decorrido").
    pub fn start_timestamp(mut self, secs: i64) -> Self {
        self.timestamps.get_or_insert_with(Default::default).start = Some(secs);
        self
    }

    /// Fim em segundos Unix (mostra "restante").
    pub fn end_timestamp(mut self, secs: i64) -> Self {
        self.timestamps.get_or_insert_with(Default::default).end = Some(secs);
        self
    }

    pub fn large_image(mut self, key: impl Into<String>, text: Option<&str>) -> Self {
        let a = self.assets.get_or_insert_with(Default::default);
        a.large_image = Some(key.into());
        a.large_text = text.map(str::to_owned);
        self
    }

    pub fn small_image(mut self, key: impl Into<String>, text: Option<&str>) -> Self {
        let a = self.assets.get_or_insert_with(Default::default);
        a.small_image = Some(key.into());
        a.small_text = text.map(str::to_owned);
        self
    }

    pub fn party(mut self, id: impl Into<String>, current: u32, max: u32) -> Self {
        self.party = Some(Party {
            id: Some(id.into()),
            size: Some([current, max]),
        });
        self
    }

    /// Adiciona um botão (o Discord aceita no máximo 2).
    pub fn button(mut self, label: impl Into<String>, url: impl Into<String>) -> Self {
        if self.buttons.len() < 2 {
            self.buttons.push(Button {
                label: label.into(),
                url: url.into(),
            });
        }
        self
    }
}
