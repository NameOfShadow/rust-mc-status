use rust_mc_status::{McClient, McError, NetworkError, ServerData, ServerEdition};
use std::time::Duration;

#[tokio::main]
async fn main() {
    // Keep this client in the bot's shared state.
    let client = McClient::builder().timeout(Duration::from_secs(3)).build();
    match client.server("127.0.0.1:25565", ServerEdition::Java).await {
        Ok(status) => {
            if let ServerData::Java(j) = &status.data {
                println!("Online: {}/{}", j.players.online, j.players.max);
                match &j.players.sample {
                    Some(names) => println!("Sample entries: {}", names.len()),
                    None => println!("Sample unavailable"),
                }
            }
        }
        Err(McError::Network(NetworkError::Timeout)) => eprintln!("Unknown (timeout)"),
        Err(error) => eprintln!("Unknown ({error})"),
    }
}
