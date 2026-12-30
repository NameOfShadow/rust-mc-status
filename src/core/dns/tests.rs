//! Exercise the hostname-only path from #2 with a private SRV authority.
use super::*;
use crate::{McClient, McError, NetworkError, StatusExt};
use hickory_resolver::{
    config::NameServerConfig,
    proto::{
        op::Message,
        rr::{Name, RData, Record, RecordType, rdata::SRV},
    },
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, UdpSocket},
};

tokio::task_local! {
    pub(super) static TEST_CONFIG: ResolverConfig;
}

const HOST: &str = "status.test";

async fn answer_srv(socket: UdpSocket, port: u16) {
    let mut buf = [0; 2048];
    let (n, peer) = socket.recv_from(&mut buf).await.unwrap();
    let mut reply = Message::from_vec(&buf[..n]).unwrap().into_response();
    let question = &reply.queries[0];
    assert_eq!(question.query_type, RecordType::SRV);
    assert_eq!(
        question.name,
        Name::from_ascii("_minecraft._tcp.status.test.").unwrap()
    );
    let record = Record::from_rdata(
        question.name.clone(),
        60,
        RData::SRV(SRV::new(
            0,
            0,
            port,
            Name::from_ascii("127.0.0.1.").unwrap(),
        )),
    );
    reply.add_answer(record);
    socket
        .send_to(&reply.to_vec().unwrap(), peer)
        .await
        .unwrap();
}

#[derive(Clone, Copy)]
enum Reply {
    Valid,
    InflatedLength,
    Silent,
}

async fn scenario(reply: Reply, explicit_port: bool) {
    let dns = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let addr = dns.local_addr().unwrap();
    let mut ns = NameServerConfig::udp(addr.ip());
    ns.connections[0].port = addr.port();
    let config = ResolverConfig::from_parts(None, vec![], vec![ns]);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let client = McClient::builder().build();
    // If SRV unexpectedly fails, fail the test without looking up HOST externally.
    client.dns.dns_cache.write().await.put(
        format!("{HOST}:25565"),
        (listener.local_addr().unwrap(), SystemTime::now()),
    );
    let server = async {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut expected = vec![(HOST.len() + 6) as u8, 0, 47, HOST.len() as u8];
        expected.extend(HOST.as_bytes());
        expected.extend(port.to_be_bytes());
        expected.extend([1, 1, 0]); // next state, status request length and id
        let mut got = vec![0; expected.len()];
        stream.read_exact(&mut got).await.unwrap();
        assert_eq!(got, expected);
        if !matches!(reply, Reply::Silent) {
            let body = br#"{"version":{"name":"test","protocol":47},"players":{"online":1,"max":8},"description":"ready"}"#;
            let declared = body.len() + 2 + usize::from(matches!(reply, Reply::InflatedLength));
            assert!(declared < 128);
            stream.write_u8(declared as u8).await.unwrap();
            tokio::task::yield_now().await;
            let mut packet = vec![0, body.len() as u8];
            packet.extend(body);
            stream.write_all(&packet).await.unwrap();
        }
        // Leave TCP open. A complete status frame must suffice without EOF.
        match stream.read(&mut [0]).await {
            Ok(0) => {}
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => {}
            other => panic!("expected client disconnect, got {other:?}"),
        }
    };
    let budget = if matches!(reply, Reply::Valid) {
        Duration::from_secs(2)
    } else {
        Duration::from_millis(500)
    };
    let address = if explicit_port {
        format!("{HOST}:25565")
    } else {
        HOST.to_owned()
    };
    let ping = TEST_CONFIG.scope(config, client.java(address).timeout(budget).into_future());
    let result = if explicit_port {
        // The cached A result maps the explicit default port to the local fixture.
        let (_, result) = tokio::join!(server, ping);
        assert_eq!(
            dns.try_recv_from(&mut [0]).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        result
    } else {
        let (_, _, result) = tokio::join!(answer_srv(dns, port), server, ping);
        result
    };
    assert_eq!(
        client.cache_stats().await.srv_entries,
        usize::from(!explicit_port)
    );
    match reply {
        Reply::Valid => {
            let status = result.unwrap();
            assert_eq!(status.hostname(), HOST);
            assert_eq!(status.port(), port);
            assert_eq!(status.motd(), "ready");
        }
        Reply::Silent => assert!(
            matches!(result, Err(McError::Network(NetworkError::Timeout))),
            "{result:?}"
        ),
        Reply::InflatedLength => assert!(
            matches!(
                result,
                Err(McError::Protocol(crate::ProtocolError::InvalidResponse(_)))
            ),
            "{result:?}"
        ),
    }
}

#[tokio::test]
async fn srv_status_does_not_wait_for_eof() {
    timeout(Duration::from_secs(4), scenario(Reply::Valid, false))
        .await
        .unwrap();
}

#[tokio::test]
async fn srv_silent_peer_times_out() {
    timeout(Duration::from_secs(4), scenario(Reply::Silent, false))
        .await
        .unwrap();
}

#[tokio::test]
async fn srv_inconsistent_lengths_are_not_a_timeout() {
    timeout(
        Duration::from_secs(4),
        scenario(Reply::InflatedLength, false),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn explicit_default_port_skips_srv() {
    timeout(Duration::from_secs(4), scenario(Reply::Valid, true))
        .await
        .unwrap();
}

#[test]
fn empty_config_disables_srv() {
    assert!(build_resolver(ResolverConfig::default(), ResolverOpts::default()).is_none());
}
