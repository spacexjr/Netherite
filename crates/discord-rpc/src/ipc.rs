use crate::error::{Error, Result};
use std::io::{Read, Write};

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = std::fs::File;

/// Opcodes do protocolo IPC do Discord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    Handshake = 0,
    Frame = 1,
    Close = 2,
    Ping = 3,
    Pong = 4,
}

impl OpCode {
    fn from_u32(v: u32) -> Option<Self> {
        Some(match v {
            0 => Self::Handshake,
            1 => Self::Frame,
            2 => Self::Close,
            3 => Self::Ping,
            4 => Self::Pong,
            _ => return None,
        })
    }
}

pub struct Connection {
    stream: Stream,
}

impl Connection {
    pub fn connect() -> Result<Self> {
        for i in 0..10 {
            if let Ok(stream) = open(i) {
                return Ok(Self { stream });
            }
        }
        Err(Error::DiscordNotFound)
    }

    pub fn send(&mut self, op: OpCode, payload: &[u8]) -> Result<()> {
        let mut buf = Vec::with_capacity(8 + payload.len());
        buf.extend_from_slice(&(op as u32).to_le_bytes());
        buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        buf.extend_from_slice(payload);
        self.stream.write_all(&buf)?;
        self.stream.flush()?;
        Ok(())
    }

    pub fn recv(&mut self) -> Result<(OpCode, Vec<u8>)> {
        let mut header = [0u8; 8];
        self.stream.read_exact(&mut header).map_err(|e| {
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                Error::Closed
            } else {
                Error::Io(e)
            }
        })?;
        let op = u32::from_le_bytes(header[0..4].try_into().unwrap());
        let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
        if len > 16 * 1024 * 1024 {
            return Err(Error::Protocol(format!("payload grande demais: {len}")));
        }
        let mut payload = vec![0u8; len];
        self.stream.read_exact(&mut payload)?;
        let op = OpCode::from_u32(op).ok_or_else(|| Error::Protocol(format!("opcode {op}")))?;
        Ok((op, payload))
    }
}

#[cfg(unix)]
fn open(i: u32) -> std::io::Result<Stream> {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    for var in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
        if let Ok(v) = std::env::var(var) {
            dirs.push(v.into());
        }
    }
    dirs.push("/tmp".into());

    let name = format!("discord-ipc-{i}");
    let mut last = std::io::Error::from(std::io::ErrorKind::NotFound);
    for d in dirs {
        // Caminhos comuns: nativo, Flatpak e Snap.
        let candidates = [
            d.join(&name),
            d.join("app/com.discordapp.Discord").join(&name),
            d.join("snap.discord").join(&name),
        ];
        for p in candidates {
            match Stream::connect(&p) {
                Ok(s) => return Ok(s),
                Err(e) => last = e,
            }
        }
    }
    Err(last)
}

#[cfg(windows)]
fn open(i: u32) -> std::io::Result<Stream> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!(r"\\.\pipe\discord-ipc-{i}"))
}
