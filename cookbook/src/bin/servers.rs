use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let client = McClient::builder().timeout(Duration::from_secs(3)).build();

    let java = async { client.java("127.0.0.1:25565").await };
    let bedrock = async { client.bedrock("127.0.0.1:19132").await };
    let (java, bedrock) = tokio::join!(java, bedrock);

    match java {
        Ok(s) => println!("Java     {} players | {}", s.display_players(), s.version()),
        Err(e) => eprintln!("Java     unknown ({e})"),
    }
    match bedrock {
        Ok(s) => println!(
            "Bedrock  {} players | {}",
            s.display_players(),
            s.game_mode()
        ),
        Err(e) => eprintln!("Bedrock  unknown ({e})"),
    }
}
