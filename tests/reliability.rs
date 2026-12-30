use rust_mc_status::{McClient, McError, NetworkError, ServerData, ServerEdition, ServerInfo};
use serde_json::json;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::{Duration, timeout},
};

const LIMIT: Duration = Duration::from_secs(2);

async fn listen() -> (TcpListener, String) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap().to_string();
    (l, addr)
}

async fn accept(l: &TcpListener) -> TcpStream {
    let (mut socket, _) = timeout(LIMIT, l.accept()).await.unwrap().unwrap();
    // Both client packets in this fixture have single-byte lengths.
    for _ in 0..2 {
        let len = socket.read_u8().await.unwrap();
        socket.read_exact(&mut vec![0; len as usize]).await.unwrap();
    }
    socket
}

fn prefix(mut bytes: Vec<u8>) -> Vec<u8> {
    let mut n = bytes.len();
    let mut buf = vec![];
    while n >= 128 {
        buf.push(n as u8 | 128);
        n >>= 7;
    }
    buf.push(n as u8);
    buf.append(&mut bytes);
    buf
}

fn packet(desc: serde_json::Value) -> Vec<u8> {
    let json = json!({"version":{"name":"local","protocol":47},"players":{"online":1,"max":2},"description":desc});
    let mut body = vec![0];
    body.extend(prefix(json.to_string().into_bytes()));
    prefix(body)
}

async fn query(bytes: Vec<u8>) -> Result<rust_mc_status::JavaServerStatus, McError> {
    let (l, addr) = listen().await;
    let server = tokio::spawn(async move {
        let mut socket = accept(&l).await;
        for chunk in bytes.chunks(3) {
            if socket.write_all(chunk).await.is_err() {
                break;
            }
            tokio::task::yield_now().await;
        }
    });
    let result = McClient::builder().timeout(LIMIT).build().java(addr).await;
    server.await.unwrap();
    result
}

#[tokio::test]
async fn compound_motd() {
    for desc in [
        json!({"text":"","extra":["§aПривет",{"text":" ","extra":[{"text":"🌍"}]}]}),
        json!(["§aПривет",[" ",{"text":"🌍"}]]),
    ] {
        let status = query(packet(desc.clone())).await.unwrap();
        assert_eq!(status.motd(), "§aПривет 🌍");
        assert_eq!(status.motd_clean(), "Привет 🌍");
        let ServerData::Java(data) = &status.raw().data else {
            panic!()
        };
        assert_eq!(data.raw_data["description"], desc);
    }
}

#[tokio::test]
async fn malformed_frames() {
    let valid = packet(json!("a"));
    assert!(valid[0] < 128);
    let mut short = valid.clone();
    short[0] -= 1;
    let mut long = valid.clone();
    long[0] += 1;
    let mut padding = long.clone();
    padding.push(0);
    for bytes in [
        short,
        long,
        padding,
        vec![0x80; 6],
        vec![0xff, 0xff, 0xff, 1],
        vec![6, 0, 128, 128, 128, 128, 16],
        vec![3, 0, 2, 123],
    ] {
        assert!(matches!(query(bytes).await, Err(McError::Protocol(_))));
    }
    let mut next = valid;
    next.extend([1, 1]);
    query(next).await.unwrap();
}

fn client() -> McClient {
    McClient::builder()
        .response_cache(LIMIT, 2)
        .timeout(LIMIT)
        .build()
}

#[tokio::test]
async fn early_failure_releases_key() {
    let c = client();
    for _ in 0..2 {
        assert!(matches!(
            timeout(LIMIT, c.java("localhost:bad")).await.unwrap(),
            Err(McError::Config(_))
        ));
        assert!(matches!(
            timeout(LIMIT, c.java("bad\0host:1")).await.unwrap(),
            Err(McError::Network(NetworkError::Dns(_)))
        ));
    }
}

#[tokio::test]
async fn waiter_deadline_and_leader_cancellation() {
    let c = client();
    let (l, a) = listen().await;
    let leader = tokio::spawn(c.java(&a).into_future());
    let _socket = accept(&l).await;
    let result = timeout(
        Duration::from_secs(1),
        c.java(&a).timeout(Duration::from_millis(50)),
    )
    .await
    .unwrap();
    assert!(matches!(
        result,
        Err(McError::Network(NetworkError::Timeout))
    ));
    let waiter = tokio::spawn(c.java(&a).into_future());
    tokio::task::yield_now().await;
    leader.abort();
    let mut socket = accept(&l).await;
    socket.write_all(&packet(json!("ok"))).await.unwrap();
    assert_eq!(waiter.await.unwrap().unwrap().motd(), "ok");
}

#[tokio::test]
async fn slow_frame_times_out_for_both_callers() {
    let c = client();
    let (l, a) = listen().await;
    let leader = tokio::spawn(c.java(&a).timeout(Duration::from_millis(250)).into_future());
    let mut socket = accept(&l).await;
    let waiter = tokio::spawn(c.java(&a).into_future());
    let writer = tokio::spawn(async move {
        for b in packet(json!("slow")) {
            if socket.write_u8(b).await.is_err() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
    });
    timeout(Duration::from_secs(1), async {
        for task in [leader, waiter] {
            assert!(matches!(
                task.await.unwrap(),
                Err(McError::Network(NetworkError::Timeout))
            ));
        }
    })
    .await
    .unwrap();
    writer.abort();
}

#[tokio::test]
async fn zero_limits() {
    let c = McClient::builder()
        .max_parallel(0)
        .dns_cache_size(0)
        .response_cache(LIMIT, 0)
        .build();
    assert_eq!(c.max_parallel(), 1);
    let servers = vec![
        ServerInfo {
            address: "localhost:bad".into(),
            edition: ServerEdition::Java
        };
        3
    ];
    let out = timeout(LIMIT, c.ping_many(&servers)).await.unwrap();
    assert_eq!(out.len(), 3);
    assert!(
        out.iter()
            .all(|(_, r)| matches!(r, Err(McError::Config(_))))
    );
}
