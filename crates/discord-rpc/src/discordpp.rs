//! API no estilo do Discord Social SDK (`discordpp`), em cima do IPC local.
//!
//! ```no_run
//! use discord_rpc_client::discordpp::*;
//!
//! let mut client = Client::new("SEU_APPLICATION_ID");
//! client.connect();
//!
//! let mut activity = Activity::new();
//! activity.set_type(ActivityTypes::Playing);
//! activity.set_details("Minecraft version: 26.63");
//! activity.set_state("Players Online: 1/20");
//!
//! let mut timestamps = ActivityTimestamps::new();
//! timestamps.set_start(1797344775);
//! activity.set_timestamps(timestamps);
//!
//! let mut button = ActivityButton::new();
//! button.set_label("Github");
//! button.set_url("https://github.com/spacexjr/Netherite");
//! activity.add_button(button);
//!
//! client.update_rich_presence(activity, |result| {
//!     if !result.successful() {
//!         eprintln!("Failed to update Rich Presence: {}", result.error());
//!     }
//! });
//! ```

use crate::DiscordClient;

pub use crate::activity::{Activity, Assets as ActivityAssets, Party as ActivityParty};

/// Tipos de atividade (valores do protocolo do Discord).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityTypes {
    Playing = 0,
    Streaming = 1,
    Listening = 2,
    Watching = 3,
    Competing = 5,
}

/// Resultado de uma operação, como o `ClientResult` do SDK.
#[derive(Debug, Clone)]
pub struct ClientResult {
    error: Option<String>,
}

impl ClientResult {
    pub fn successful(&self) -> bool {
        self.error.is_none()
    }

    /// Mensagem de erro (vazia se deu certo).
    pub fn error(&self) -> &str {
        self.error.as_deref().unwrap_or("")
    }
}

impl<T> From<crate::Result<T>> for ClientResult {
    fn from(r: crate::Result<T>) -> Self {
        Self {
            error: r.err().map(|e| e.to_string()),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ActivityTimestamps(crate::Timestamps);

impl ActivityTimestamps {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_start(&mut self, secs: u64) {
        self.0.start = Some(secs as i64);
    }
    pub fn set_end(&mut self, secs: u64) {
        self.0.end = Some(secs as i64);
    }
}

#[derive(Debug, Clone, Default)]
pub struct ActivityButton(crate::Button);

impl ActivityButton {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_label(&mut self, label: impl Into<String>) {
        self.0.label = label.into();
    }
    pub fn set_url(&mut self, url: impl Into<String>) {
        self.0.url = url.into();
    }
}

impl Activity {
    pub fn set_type(&mut self, t: ActivityTypes) {
        self.activity_type = Some(t as u8);
    }
    pub fn set_details(&mut self, v: impl Into<String>) {
        self.details = Some(v.into());
    }
    pub fn set_state(&mut self, v: impl Into<String>) {
        self.state = Some(v.into());
    }
    pub fn set_timestamps(&mut self, t: ActivityTimestamps) {
        self.timestamps = Some(t.0);
    }
    pub fn set_assets(&mut self, a: ActivityAssets) {
        self.assets = Some(a);
    }
    pub fn set_party(&mut self, p: ActivityParty) {
        self.party = Some(p);
    }
    /// Adiciona um botão (o Discord aceita no máximo 2; extras são ignorados).
    pub fn add_button(&mut self, b: ActivityButton) {
        if self.buttons.len() < 2 {
            self.buttons.push(b.0);
        }
    }
}

impl ActivityAssets {
    pub fn new() -> Self {
        Self::default()
    }
    /// Chave do asset (nome no portal, em minúsculas) ou uma URL https de imagem.
    pub fn set_large_image(&mut self, key: impl Into<String>) {
        self.large_image = Some(key.into());
    }
    pub fn set_large_text(&mut self, text: impl Into<String>) {
        self.large_text = Some(text.into());
    }
    pub fn set_small_image(&mut self, key: impl Into<String>) {
        self.small_image = Some(key.into());
    }
    pub fn set_small_text(&mut self, text: impl Into<String>) {
        self.small_text = Some(text.into());
    }
}

/// Cliente no estilo `discordpp::Client`.
pub struct Client {
    inner: DiscordClient,
}

impl Client {
    pub fn new(application_id: impl Into<String>) -> Self {
        Self {
            inner: DiscordClient::new(application_id),
        }
    }

    pub fn connect(&mut self) -> ClientResult {
        self.inner.connect().into()
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }

    /// Atualiza a presença e chama o callback com o resultado.
    pub fn update_rich_presence<F: FnOnce(ClientResult)>(
        &mut self,
        activity: Activity,
        callback: F,
    ) {
        callback(self.inner.set_activity(activity).into());
    }

    pub fn clear_rich_presence(&mut self) -> ClientResult {
        self.inner.clear_activity().into()
    }
}
