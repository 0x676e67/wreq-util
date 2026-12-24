mod support;

use futures_util::{SinkExt, StreamExt};
use http::{Method, StatusCode, Version, header};
use hyper_util::rt::TokioIo;
use tokio::io::AsyncWriteExt;
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{Message as ServerMessage, handshake::derive_accept_key, protocol::Role},
};
use wreq::Client;
use wreq_util::{WebSocketExt, ws::message::Message};

use self::support::server;

#[tokio::test]
async fn http1_upgrade_and_frames() {
    check_handshake_and_frames(Version::HTTP_11, StatusCode::SWITCHING_PROTOCOLS).await;
}

#[cfg(feature = "http2")]
#[tokio::test]
async fn http2_extended_connect_and_frames() {
    check_handshake_and_frames(Version::HTTP_2, StatusCode::OK).await;
}

#[cfg(feature = "http2")]
#[tokio::test]
async fn http2_extended_connect_accepts_created() {
    check_handshake_and_frames(Version::HTTP_2, StatusCode::CREATED).await;
}

async fn check_handshake_and_frames(version: Version, status: StatusCode) {
    let server = server::http_with_config(
        move |mut request| async move {
            assert_eq!(request.version(), version);
            let headers = request.headers();
            assert_eq!(headers[header::SEC_WEBSOCKET_VERSION], "13");
            assert_eq!(headers[header::SEC_WEBSOCKET_PROTOCOL], "echo");

            let response = http::Response::builder()
                .status(status)
                .header(header::SEC_WEBSOCKET_PROTOCOL, "echo");
            let response = if version == Version::HTTP_11 {
                assert_eq!(request.method(), Method::GET);
                assert_eq!(headers[header::CONNECTION], "upgrade");
                assert_eq!(headers[header::UPGRADE], "websocket");
                let accept = derive_accept_key(headers[header::SEC_WEBSOCKET_KEY].as_bytes());
                response
                    .header(header::CONNECTION, "upgrade")
                    .header(header::UPGRADE, "websocket")
                    .header(header::SEC_WEBSOCKET_ACCEPT, accept)
            } else {
                assert_eq!(request.method(), Method::CONNECT);
                let protocol = request.extensions().get::<hyper::ext::Protocol>().unwrap();
                assert_eq!(protocol.as_str(), "websocket");
                assert!(!headers.contains_key(header::SEC_WEBSOCKET_KEY));
                assert!(!headers.contains_key(header::CONNECTION));
                assert!(!headers.contains_key(header::UPGRADE));
                response
            };

            let upgrade = hyper::upgrade::on(&mut request);
            tokio::spawn(async move {
                let io = TokioIo::new(upgrade.await.unwrap());
                let mut websocket = WebSocketStream::from_raw_socket(io, Role::Server, None).await;
                assert_eq!(
                    websocket.next().await.unwrap().unwrap(),
                    ServerMessage::text("hello")
                );
                websocket.send(ServerMessage::text("reply")).await.unwrap();
                // Reserved opcode 0x3 exercises the client's frame error classification.
                websocket.into_inner().write_all(&[0x83, 0]).await.unwrap();
            });
            response.body(wreq::Body::default()).unwrap()
        },
        |builder| {
            builder.http2().enable_connect_protocol();
        },
    );

    let uri = format!("wS://{}/echo", server.addr());
    let request = match version {
        Version::HTTP_11 => wreq_util::websocket(uri),
        #[cfg(feature = "http2")]
        Version::HTTP_2 => {
            let client = Client::builder().http2_only().build().unwrap();
            client.websocket(uri).version(version)
        }
        _ => unreachable!(),
    };
    let response = request.protocols(["echo"]).send().await.unwrap();
    assert_eq!(response.version(), version);
    assert_eq!(response.status(), status);
    let mut websocket = response.into_websocket().await.unwrap();
    assert_eq!(websocket.protocol().unwrap(), "echo");
    websocket.send(Message::text("hello")).await.unwrap();
    assert_eq!(
        websocket.recv().await.unwrap().unwrap(),
        Message::text("reply")
    );
    assert!(websocket.recv().await.unwrap().unwrap_err().is_websocket());
}

#[tokio::test]
async fn mixed_case_wss_uses_https() {
    let client = Client::builder().no_proxy().build().unwrap();
    // Port zero forces a local connection error that carries the transport URI.
    let error = client
        .websocket("WsS://127.0.0.1:0/Echo?q=One")
        .send()
        .await
        .unwrap_err();
    assert_eq!(
        error.as_http().unwrap().uri().unwrap(),
        "https://127.0.0.1:0/Echo?q=One"
    );
}

#[tokio::test]
async fn rejected_handshake_exposes_http_response() {
    let server = server::http(|_| async {
        http::Response::builder()
            .status(StatusCode::FORBIDDEN)
            .body(wreq::Body::default())
            .unwrap()
    });
    let response = wreq_util::websocket(format!("ws://{}/", server.addr()))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(response.into_websocket().await.unwrap_err().is_upgrade());
}

#[tokio::test]
async fn invalid_write_buffer_sizes_return_a_builder_error() {
    let err = wreq_util::websocket("ws://127.0.0.1:0")
        .write_buffer_size(1024)
        .max_write_buffer_size(1024)
        .send()
        .await
        .unwrap_err();
    assert!(err.is_builder());
}

#[tokio::test]
async fn http1_accepts_upgrade_in_second_connection_field() {
    http1_upgrade_with_headers("Connection: keep-alive\r\nConnection: other,\tUpGrAdE \t, last")
        .await
        .unwrap();
}

#[tokio::test]
async fn http1_rejects_x_upgrade_connection_token() {
    let error = http1_upgrade_with_headers("Connection: x-upgrade")
        .await
        .unwrap_err();
    assert!(error.is_upgrade());
}

#[tokio::test]
async fn http1_rejects_unnegotiated_extension() {
    let error = http1_upgrade_with_headers(
        "Connection: upgrade\r\nSec-WebSocket-Extensions: permessage-deflate",
    )
    .await
    .unwrap_err();
    assert!(error.is_upgrade());
}

#[cfg(feature = "http2")]
#[tokio::test]
async fn http2_rejects_unnegotiated_extension() {
    let server = server::http_with_config(
        |request| async move {
            assert_eq!(request.method(), Method::CONNECT);
            assert!(
                !request
                    .headers()
                    .contains_key(header::SEC_WEBSOCKET_EXTENSIONS)
            );
            http::Response::builder()
                .status(StatusCode::OK)
                .header(header::SEC_WEBSOCKET_EXTENSIONS, "permessage-deflate")
                .body(wreq::Body::default())
                .unwrap()
        },
        |builder| {
            builder.http2().enable_connect_protocol();
        },
    );
    let client = Client::builder().http2_only().build().unwrap();
    let response = client
        .websocket(format!("ws://{}/", server.addr()))
        .version(Version::HTTP_2)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.into_websocket().await.unwrap_err().is_upgrade());
}

async fn http1_upgrade_with_headers(headers: &'static str) -> wreq_util::ws::Result<()> {
    const KEY: &str = "dGhlIHNhbXBsZSBub25jZQ==";
    // Write the fields directly so the HTTP server cannot combine repeated lines.
    let server = server::low_level_with_response(move |_, stream| {
        Box::new(async move {
            let accept = derive_accept_key(KEY.as_bytes());
            let response = format!(
                "HTTP/1.1 101 Switching Protocols\r\n\
                 Upgrade: websocket\r\n\
                 {headers}\r\n\
                 Sec-WebSocket-Accept: {accept}\r\n\r\n"
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        })
    });
    wreq_util::websocket(format!("ws://{}/", server.addr()))
        .accept_key(KEY)
        .send()
        .await
        .unwrap()
        .into_websocket()
        .await?;
    Ok(())
}
