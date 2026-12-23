use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Discord não encontrado: nenhum socket IPC disponível")]
    DiscordNotFound,
    #[error("erro de I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("erro de JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("o Discord retornou um erro ({code}): {message}")]
    Rpc { code: i64, message: String },
    #[error("resposta inesperada do Discord: {0}")]
    Protocol(String),
    #[error("a conexão foi fechada pelo Discord")]
    Closed,
    #[error("o cliente não está conectado")]
    NotConnected,
}

pub type Result<T> = std::result::Result<T, Error>;
