use wreq_util::ws::{Error, message::Message};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let response = wreq_util::websocket("wss://pingly.us.kg/api/websocket")
        .send()
        .await?;
    let mut websocket = response.into_websocket().await?;
    websocket.send(Message::text("Hello!")).await?;

    if let Some(message) = websocket.recv().await.transpose()? {
        println!("{message:?}");
    }
    Ok(())
}
