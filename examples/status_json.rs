//! Print one JSON record for a Java server you operate. Errors go to stderr.
use rust_mc_status::McClient;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = std::env::args()
        .nth(1)
        .ok_or("expected a Java server address")?;
    let client = McClient::builder().timeout(Duration::from_secs(3)).build();
    let status = client.java(address).await?;
    println!("{}", serde_json::to_string(&status)?);
    Ok(())
}
