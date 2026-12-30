//! Proxy configuration for routing Minecraft pings through SOCKS5 or HTTP
//! CONNECT proxies.
//!
//! Enabled with `features = ["proxy"]` in `Cargo.toml`.
//!
//! # Supported proxy types
//!
//! | Constructor | Protocol | UDP (Bedrock) | Auth |
//! |-------------|----------|--------------|------|
//! | [`ProxyConfig::socks5`] | SOCKS5 | No | optional |
//! | [`ProxyConfig::socks5_with_udp`] | SOCKS5 | No | optional |
//! | [`ProxyConfig::http`] | HTTP CONNECT | No | optional (Basic) |
//!
//! # Quick start
//!
//! ```rust,no_run
//! use rust_mc_status::{McClient, ProxyConfig};
//!
//! # #[tokio::main] async fn main() -> Result<(), rust_mc_status::McError> {
//! # #[cfg(feature = "proxy")] {
//! // Anonymous SOCKS5
//! let client = McClient::builder()
//!     .proxy(ProxyConfig::socks5("127.0.0.1:1080"))
//!     .build();
//!
//! // Authenticated HTTP CONNECT
//! let client = McClient::builder()
//!     .proxy(ProxyConfig::http("squid.corp.example.com:3128")
//!         .with_auth("alice", "s3cr3t"))
//!     .build();
//! # }
//! # Ok(()) }
//! ```
//!
//! # Bedrock and UDP
//!
//! Bedrock pings return `ProxyError::UdpUnsupported` for every proxy.
//! UDP ASSOCIATE is not implemented. No direct UDP fallback is attempted.

#[cfg(feature = "proxy")]
pub mod http;
pub mod socks5;

pub use socks5::{ProxyAddr, ProxyAuth, ProxyConfig, ProxyKind, UdpSupport};
