use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let client = McClient::builder()
        .timeout(Duration::from_secs(2))
        .response_cache(Duration::from_secs(10), 8)
        .build();
    for _ in 0..2 {
        match client.java("127.0.0.1:25565").await {
            Ok(j) => {
                let source = if j.is_cached() { "cache" } else { "live" };
                println!(
                    "Java    | {} | {} | {source}",
                    j.motd_clean(),
                    j.display_players()
                );
            }
            Err(e) => eprintln!("Java    | unknown ({e})"),
        }
    }
    match client.bedrock("127.0.0.1:19132").await {
        Ok(b) => println!(
            "Bedrock | {} | {} | {}",
            b.motd_clean(),
            b.display_players(),
            b.game_mode()
        ),
        Err(e) => eprintln!("Bedrock | unknown ({e})"),
    }
}
