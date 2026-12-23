use discord_rpc_client::discordpp::*;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn update_presence(client: &mut Client, players: u32) {
    let mut activity = Activity::new();
    activity.set_type(ActivityTypes::Playing);
    activity.set_details("Minecraft version: 26.63");
    activity.set_state(format!("Players Online: {players}/20"));

    let start = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let mut timestamps = ActivityTimestamps::new();
    timestamps.set_start(start);
    activity.set_timestamps(timestamps);

    let mut button = ActivityButton::new();
    button.set_label("Github");
    button.set_url("https://github.com/spacexjr/Netherite");
    activity.add_button(button);

    // Chave do asset em Rich Presence > Art Assets (ou uma URL https de imagem).
    let image = std::env::var("DISCORD_IMAGE").unwrap_or_else(|_| "minecraft".to_string());
    let mut assets = ActivityAssets::new();
    assets.set_large_image(image);
    assets.set_large_text("Netherite");
    activity.set_assets(assets);

    client.update_rich_presence(activity, |result| {
        if !result.successful() {
            eprintln!("Failed to update Rich Presence: {}", result.error());
        }
    });
}

fn main() {
    let id = std::env::var("DISCORD_CLIENT_ID").expect("defina DISCORD_CLIENT_ID");
    let mut client = Client::new(id);

    let r = client.connect();
    if !r.successful() {
        eprintln!("Não conectou ao Discord: {}", r.error());
        return;
    }

    update_presence(&mut client, 1);
    println!("Presence ativa! Ctrl+C para sair.");
    loop {
        std::thread::sleep(Duration::from_secs(15));
    }
}
