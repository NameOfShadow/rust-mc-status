//! Run with `cargo run --example quickstart`. Only loopback traffic is used.
use rust_mc_status::{McClient, StatusExt};
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = TcpListener::bind("127.0.0.1:0").await?;
    let addr = server.local_addr()?.to_string();
    let fixture = tokio::spawn(serve_once(server));

    let client = McClient::builder()
        .response_cache(Duration::from_secs(10), 1)
        .build();
    let live = client.java(&addr).await?;
    fixture.await??; // The listener is gone before the second call.
    let cached = client.java(&addr).await?;
    assert!(!live.is_cached() && cached.is_cached());
    assert_eq!(live.motd_clean(), "Hello Rust");
    assert_eq!(live.motd(), cached.motd());
    println!(
        "{} | {} players | 2 calls, 1 TCP connection",
        cached.motd_clean(),
        cached.display_players()
    );
    Ok(())
}

// A single synthetic Java status exchange. All lengths here fit in one byte.
async fn serve_once(listener: TcpListener) -> std::io::Result<()> {
    let (mut stream, _) = listener.accept().await?;
    for _ in 0..2 {
        let len = stream.read_u8().await?;
        stream.read_exact(&mut vec![0; usize::from(len)]).await?;
    }
    let json = br#"{"version":{"name":"demo","protocol":47},"players":{"online":3,"max":8},"description":{"text":"","extra":["Hello ","Rust"]}}"#;
    assert!(json.len() + 2 < 128);
    stream
        .write_all(&[(json.len() + 2) as u8, 0, json.len() as u8])
        .await?;
    stream.write_all(json).await
}
