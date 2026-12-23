use crate::activity::Activity;
use crate::error::{Error, Result};
use crate::ipc::{Connection, OpCode};
use serde_json::{json, Value};
use uuid::Uuid;

/// Cliente de Rich Presence do Discord.
///
/// ```no_run
/// use discord_rpc_client::{Activity, DiscordClient};
///
/// let mut client = DiscordClient::new("123456789012345678");
/// client.connect()?;
/// client.set_activity(Activity::new().details("Jogando").state("Nível 5"))?;
/// # Ok::<(), discord_rpc_client::Error>(())
/// ```
pub struct DiscordClient {
    client_id: String,
    conn: Option<Connection>,
}

impl DiscordClient {
    pub fn new(client_id: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            conn: None,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.conn.is_some()
    }

    /// Conecta ao Discord local e faz o handshake.
    pub fn connect(&mut self) -> Result<()> {
        let mut conn = Connection::connect()?;
        let hello = json!({ "v": 1, "client_id": self.client_id });
        conn.send(OpCode::Handshake, hello.to_string().as_bytes())?;

        // Espera o evento READY.
        let (_, payload) = conn.recv()?;
        let v: Value = serde_json::from_slice(&payload)?;
        if v.get("evt").and_then(Value::as_str) != Some("READY") {
            return Err(rpc_error(&v));
        }
        self.conn = Some(conn);
        Ok(())
    }

    /// Define a atividade atual.
    pub fn set_activity(&mut self, activity: Activity) -> Result<()> {
        let args = json!({
            "pid": std::process::id(),
            "activity": activity,
        });
        self.command("SET_ACTIVITY", args).map(|_| ())
    }

    /// Remove a atividade atual.
    pub fn clear_activity(&mut self) -> Result<()> {
        let args = json!({ "pid": std::process::id(), "activity": Value::Null });
        self.command("SET_ACTIVITY", args).map(|_| ())
    }

    /// Fecha a conexão educadamente.
    pub fn close(&mut self) -> Result<()> {
        if let Some(mut conn) = self.conn.take() {
            conn.send(OpCode::Close, b"{}")?;
        }
        Ok(())
    }

    fn command(&mut self, cmd: &str, args: Value) -> Result<Value> {
        let conn = self.conn.as_mut().ok_or(Error::NotConnected)?;
        let nonce = Uuid::new_v4().to_string();
        let msg = json!({ "cmd": cmd, "args": args, "nonce": nonce });
        conn.send(OpCode::Frame, msg.to_string().as_bytes())?;

        loop {
            let (op, payload) = conn.recv()?;
            match op {
                OpCode::Ping => conn.send(OpCode::Pong, &payload)?,
                OpCode::Close => {
                    self.conn = None;
                    return Err(Error::Closed);
                }
                OpCode::Frame => {
                    let v: Value = serde_json::from_slice(&payload)?;
                    if v.get("evt").and_then(Value::as_str) == Some("ERROR") {
                        return Err(rpc_error(&v));
                    }
                    if v.get("nonce").and_then(Value::as_str) == Some(&nonce) {
                        return Ok(v);
                    }
                }
                _ => {}
            }
        }
    }
}

impl Drop for DiscordClient {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

fn rpc_error(v: &Value) -> Error {
    let data = v.get("data").unwrap_or(v);
    Error::Rpc {
        code: data.get("code").and_then(Value::as_i64).unwrap_or(-1),
        message: data
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("erro desconhecido")
            .to_owned(),
    }
}
