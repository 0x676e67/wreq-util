use wreq::{Client, Version};
use wreq_util::ws::{Error, WebSocketExt, message::Message};

#[tokio::main]
async fn main() -> Result<(), Error> {
    // The local HTTP/2 server must enable extended CONNECT.
    let client = Client::builder().http2_only().build()?;
    let response = WebSocketExt::websocket(&client, "ws://127.0.0.1:3000/ws")
        .version(Version::HTTP_2)
        .send()
        .await?;
    let mut websocket = response.into_websocket().await?;
    websocket.send(Message::text("Hello over HTTP/2!")).await?;

    if let Some(message) = websocket.recv().await.transpose()? {
        println!("{message:?}");
    }
    Ok(())
}
