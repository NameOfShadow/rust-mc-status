use rust_mc_status::{StatusExt, ping_java};

#[tokio::main]
async fn main() -> Result<(), rust_mc_status::McError> {
    let address = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:25565".to_owned());
    let status = ping_java(&address).await?;

    println!("Server   {address}");
    println!("Players  {}", status.display_players());
    println!("Version  {}", status.version());
    println!("Latency  {:.2} ms", status.latency_ms());
    Ok(())
}
