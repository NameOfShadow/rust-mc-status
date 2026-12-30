//! Java Edition modern ping protocol (Minecraft 1.7+ / wire protocol 47+).
//!
//! Implements the [Server List Ping](https://wiki.vg/Server_List_Ping)
//! handshake over TCP:
//!
//! ```text
//! Client → Server: Handshake packet (0x00)
//!   - Protocol version: 47
//!   - Server address (hostname string)
//!   - Server port
//!   - Next state: 1 (Status)
//!
//! Client → Server: Status Request (0x00, no body)
//!
//! Server → Client: Status Response (0x00)
//!   - JSON payload with version, players, description, favicon
//! ```
//!
//! Connection is established directly (TCP), or tunnelled through a SOCKS5
//! or HTTP CONNECT proxy when one is configured.
//!
//! # Unit struct design
//!
//! [`JavaModernProtocol`] is a zero-size unit struct — `Copy`, `Clone`, and
//! `Default`.  No heap allocation occurs when dispatching a ping.

use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
#[cfg(feature = "proxy")]
use tokio_socks::tcp::Socks5Stream;

use super::{PingProtocol, ResolvedTarget};
use crate::core::time::{elapsed_ms, start_timer};
use crate::error::McError;
use crate::models::{JavaStatus, PingResult, ServerData};
use crate::proxy::ProxyConfig;
#[cfg(feature = "proxy")]
use crate::proxy::ProxyKind;

const PROTOCOL_VERSION: i32 = 47;
const MAX_JSON_BYTES: usize = 32767 * 3;

static STATUS_REQUEST: &[u8] = &[0x00];

// ─── Protocol impl ────────────────────────────────────────────────────────────

/// Java Edition modern ping (1.7+).
///
/// Unit struct — zero-size, `Copy`, no heap allocation.
#[derive(Debug, Clone, Copy, Default)]
pub struct JavaModernProtocol;

impl PingProtocol for JavaModernProtocol {
    fn name(&self) -> &'static str {
        "java-modern"
    }

    async fn ping(
        &self,
        target: &ResolvedTarget,
        tout: Duration,
        proxy: Option<&ProxyConfig>,
    ) -> Result<PingResult, McError> {
        timeout(tout, async {
            let start = start_timer();
            let mut stream = connect_tcp(target, proxy, tout).await?;
            stream.set_nodelay(true)?;
            send_packet(
                &mut stream,
                &build_handshake(&target.hostname, target.addr.port()),
                tout,
            )
            .await?;
            send_packet(&mut stream, STATUS_REQUEST, tout).await?;
            let json = read_response(stream).await?;
            let latency = elapsed_ms(start);
            let data = ServerData::Java(JavaStatus::from_json(json)?);
            Ok(PingResult::new(data, latency))
        })
        .await
        .map_err(|_| McError::timeout())?
    }
}

// ─── Connection (direct or SOCKS5) ───────────────────────────────────────────

async fn connect_tcp(
    target: &ResolvedTarget,
    proxy: Option<&ProxyConfig>,
    tout: Duration,
) -> Result<TcpStream, McError> {
    #[cfg(feature = "proxy")]
    if let Some(cfg) = proxy {
        let proxy_addr = format!("{}:{}", cfg.addr().host, cfg.addr().port);
        return match cfg.kind() {
            // ── SOCKS5 ────────────────────────────────────────────────────────
            ProxyKind::Socks5 => {
                let target_addr = (target.hostname.as_str(), target.addr.port());
                let stream = match cfg.auth() {
                    None => timeout(
                        tout,
                        Socks5Stream::connect(proxy_addr.as_str(), target_addr),
                    )
                    .await
                    .map_err(|_| McError::timeout())?
                    .map_err(|e| McError::proxy_error(e.to_string()))?,
                    Some(auth) => timeout(
                        tout,
                        Socks5Stream::connect_with_password(
                            proxy_addr.as_str(),
                            target_addr,
                            &auth.username,
                            &auth.password,
                        ),
                    )
                    .await
                    .map_err(|_| McError::timeout())?
                    .map_err(|e| McError::proxy_error(e.to_string()))?,
                };
                Ok(stream.into_inner())
            }

            // ── HTTP CONNECT ──────────────────────────────────────────────────
            ProxyKind::Http => {
                crate::proxy::http::connect(
                    &proxy_addr,
                    &target.hostname,
                    target.addr.port(),
                    cfg.auth(),
                    tout,
                )
                .await
            }
        };
    }

    // Direct connection — proxy is None or feature is disabled.
    let _ = proxy;
    timeout(tout, TcpStream::connect(target.addr))
        .await
        .map_err(|_| McError::timeout())?
        .map_err(|e| McError::connection(e.to_string()))
}

// ─── Wire helpers ─────────────────────────────────────────────────────────────

async fn send_packet(stream: &mut TcpStream, data: &[u8], tout: Duration) -> Result<(), McError> {
    let mut packet = Vec::with_capacity(data.len() + 5);
    write_varint(&mut packet, data.len() as i32);
    packet.extend_from_slice(data);
    timeout(tout, stream.write_all(&packet))
        .await
        .map_err(|_| McError::timeout())?
        .map_err(McError::Io)
}

// Packet length is a VarInt21. Restrict subsequent reads to this frame,
// even if the server has already sent another packet.
async fn read_response(mut stream: TcpStream) -> Result<Value, McError> {
    let len = read_length(&mut stream, 3).await?;
    if !(2..=MAX_JSON_BYTES + 10).contains(&len) {
        return Err(McError::invalid_response("invalid status frame length"));
    }
    let mut frame = stream.take(len as u64);
    if read_length(&mut frame, 5).await? != 0 {
        return Err(McError::invalid_response("unexpected packet id"));
    }
    let json_len = read_length(&mut frame, 5).await?;
    if json_len > MAX_JSON_BYTES || json_len as u64 != frame.limit() {
        return Err(McError::invalid_response(
            "JSON length does not match status frame",
        ));
    }
    let mut bytes = vec![0; json_len];
    frame.read_exact(&mut bytes).await.map_err(frame_error)?;
    serde_json::from_slice(&bytes).map_err(|e| crate::error::ProtocolError::Json(e).into())
}

fn frame_error(err: std::io::Error) -> McError {
    if err.kind() == std::io::ErrorKind::UnexpectedEof {
        McError::invalid_response("truncated status frame")
    } else {
        err.into()
    }
}

async fn read_length(
    reader: &mut (impl tokio::io::AsyncRead + Unpin),
    width: usize,
) -> Result<usize, McError> {
    let mut value = 0u32;
    for i in 0..width {
        let byte = reader.read_u8().await.map_err(frame_error)?;
        if i == 4 && byte > 7 {
            return Err(McError::invalid_response("negative or overflowing VarInt"));
        }
        value |= u32::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            return Ok(value as usize);
        }
    }
    Err(McError::invalid_response("VarInt too long"))
}

fn build_handshake(host: &str, port: u16) -> Vec<u8> {
    let mut buf = Vec::with_capacity(7 + host.len());
    write_varint(&mut buf, 0x00);
    write_varint(&mut buf, PROTOCOL_VERSION);
    write_varint(&mut buf, host.len() as i32);
    buf.extend_from_slice(host.as_bytes());
    buf.extend_from_slice(&port.to_be_bytes());
    write_varint(&mut buf, 1);
    buf
}

// ─── VarInt ──────────────────────────────────────────────────────────────────

pub(crate) fn write_varint(buf: &mut Vec<u8>, v: i32) {
    let mut v = v as u32;
    while v >= 0x80 {
        buf.push((v as u8 & 0x7F) | 0x80);
        v >>= 7;
    }
    buf.push(v as u8);
}
