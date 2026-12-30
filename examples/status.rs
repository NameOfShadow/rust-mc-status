//! Query a Java server with `cargo run --quiet --example status -- HOST[:PORT]`.
use rust_mc_status::{StatusExt, ping_java};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = std::env::args()
        .nth(1)
        .ok_or("usage: cargo run --quiet --example status -- HOST[:PORT]")?;
    let status = ping_java(address).await?;
    let version: String = status
        .version()
        .chars()
        .filter(|c| !c.is_control())
        .collect();

    println!("Players   {}", status.display_players());
    println!("Version   {version}");
    println!("Latency   {:.1} ms", status.latency_ms());
    Ok(())
}
