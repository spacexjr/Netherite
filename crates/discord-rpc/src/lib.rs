//! Cliente leve de Discord Rich Presence via IPC local.
//!
//! Funciona em Linux, macOS (Unix socket) e Windows (named pipe),
//! sem runtime assíncrono.

mod activity;
mod client;
pub mod discordpp;
mod error;
mod ipc;

pub use activity::{Activity, Assets, Button, Party, Secrets, Timestamps};
pub use client::DiscordClient;
pub use error::{Error, Result};
