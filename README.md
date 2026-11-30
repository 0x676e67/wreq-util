# wreq-util

A collection of utilities to do common things with [wreq](https://github.com/0x676e67/wreq).

[![Crates.io](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fcrates.io%2Fapi%2Fv1%2Fcrates%2Fwreq-util&query=%24.crate.max_stable_version&prefix=v&label=crates.io&color=orange&logo=rust)](https://crates.io/crates/wreq-util)
[![GitHub License](https://img.shields.io/github/license/0x676e67/wreq-util)](https://github.com/0x676e67/wreq-util/blob/main/LICENSE)
[![Discord chat][discord-badge]][discord-url]

[discord-badge]: https://img.shields.io/discord/1486741856397164788.svg?logo=discord
[discord-url]: https://discord.gg/rfbvyFkgq3

See the [crate documentation](https://docs.rs/wreq-util/latest/wreq_util) for more details.

## Features

**wreq-util** offers a set of [tower](https://github.com/tower-rs/tower) middleware and utilities designed specifically for the [wreq](https://github.com/0x676e67/wreq) HTTP client:

- **Emulation** various mainstream browsers (Chrome, Firefox, Safari, Opera, OkHttp) and their versions.
- **Delay/JitterDelay**: Add fixed or jittered delays to HTTP [request](https://docs.rs/http/latest/http/request/index.html) with customizable strategies and predicates.
- **WebSocket** connections over HTTP/1.1 and HTTP/2, enabled by the `ws` feature.

Chrome 150 and newer advertise ML-DSA signature algorithms. Chrome 152 and newer
also enable signature algorithm GREASE and send an empty `trust_anchors`
extension by default. Enable `emulation-chromium-pki` to send Chromium's Trust
Anchor IDs and enable wreq's matching Chromium root store. A custom certificate
store must trust the requested anchors. The bundled roots do not provide
Chromium's complete certificate verification policy.

## Example

The following example uses the [Tokio](https://tokio.rs) runtime with optional features enabled by adding this to your `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
wreq = "0.16"
wreq-util = "0.2"
```

And then the code:

```rust
use wreq::Client;
use wreq_util::Emulation;

#[tokio::main]
async fn main() -> wreq::Result<()> {
    // Build a client
    let client = Client::builder()
        .emulation(Emulation::Chrome147)
        .build()?;

    // Use the API you're already familiar with
    let resp = client.get("https://pingly.us.kg/api/all").send().await?;
    println!("{}", resp.text().await?);
    Ok(())
}
```

## WebSocket

To migrate an existing client, move the `ws` feature from `wreq` to `wreq-util`
and import `wreq_util::WebSocketExt`. Existing `client.websocket(uri)` calls
then use the extension trait. Import any WebSocket message or error types from
`wreq_util::ws`.

```rust
use wreq::Client;
use wreq_util::{WebSocketExt, ws::message::Message};

async fn echo(client: &Client) -> wreq_util::ws::Result<()> {
    let response = client.websocket("wss://echo.websocket.org").send().await?;
    let mut socket = response.into_websocket().await?;
    socket.send(Message::text("hello")).await?;
    if let Some(message) = socket.recv().await {
        println!("{:?}", message?);
    }
    Ok(())
}
```

If another dependency still enables `wreq/ws`, Rust selects the client's
inherent method. Use `WebSocketExt::websocket(&client, uri)` while both features
are enabled.

`wreq_util::websocket(uri)` creates a client for a single connection. The
handshake defaults to HTTP/1.1. Enable `http2` and set
`.version(wreq::Version::HTTP_2)` to use Extended CONNECT with a server that
supports it. The default `emulation` feature already enables `http2`.
`ws-json` adds JSON message helpers and `ws-query` adds request query parameters.

## License

Licensed under either of Apache License, Version 2.0 ([LICENSE](./LICENSE) or http://www.apache.org/licenses/LICENSE-2.0).

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the [Apache-2.0](./LICENSE) license, shall be licensed as above, without any additional terms or conditions.

## FAQ

**For all issues and feedback, please head over to the [wreq](https://github.com/0x676e67/wreq) repository.**
