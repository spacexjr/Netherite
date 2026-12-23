# discord-rpc-client

Cliente leve de Discord Rich Presence em Rust, via IPC local (sem async, sem OAuth).

- Linux (inclui Flatpak/Snap), macOS e Windows
- API em builder para `Activity`
- Responde automaticamente a pings do Discord

## Uso

```rust
use discord_rpc_client::{Activity, DiscordClient};

fn main() -> discord_rpc_client::Result<()> {
    let mut client = DiscordClient::new("SEU_APPLICATION_ID");
    client.connect()?;
    client.set_activity(
        Activity::new()
            .details("Jogando")
            .state("Nível 5")
            .large_image("logo", Some("Meu jogo"))
            .button("Site", "https://exemplo.com"),
    )?;
    std::thread::park();
    Ok(())
}
```

Crie o Application ID em <https://discord.com/developers/applications> e
envie as imagens em *Rich Presence → Art Assets*.

```
DISCORD_CLIENT_ID=123... cargo run --example basic
```

O app do Discord precisa estar aberto na mesma máquina.
