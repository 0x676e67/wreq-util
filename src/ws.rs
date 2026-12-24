//! WebSocket handshakes and message streams for [`wreq::Client`].
//!
//! ```no_run
//! use wreq_util::{WebSocketExt, ws::message::Message};
//!
//! # async fn run(client: &wreq::Client) -> Result<(), wreq_util::ws::Error> {
//! let response = client.websocket("wss://example.com/echo").send().await?;
//! let mut socket = response.into_websocket().await?;
//! socket.send(Message::text("hello")).await?;
//! # Ok(())
//! # }
//! ```

mod error;
#[cfg(feature = "ws-json")]
mod json;
pub mod message;

use std::{
    borrow::Cow,
    fmt,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    ops::{Deref, DerefMut},
    pin::Pin,
    task::{Context, Poll, ready},
};

use bytes::Bytes;
use futures_util::{Sink, SinkExt, Stream, StreamExt, stream::FusedStream};
use http::{
    HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, Version, header, uri::Scheme,
};
#[cfg(feature = "http2")]
use http2::ext::Protocol;
use pin_project_lite::pin_project;
use tokio_tungstenite::tungstenite::{
    self,
    protocol::{self, CloseFrame, WebSocketConfig},
};
use wreq::{
    Client, IntoEmulation, IntoUri, Proxy, RequestBuilder, Response, Upgraded,
    header::OrigHeaderMap,
};

pub use self::error::Error;
use self::message::{CloseCode, Message, Utf8Bytes};

/// The result of a WebSocket operation.
pub type Result<T> = std::result::Result<T, Error>;

/// Starts a WebSocket handshake with a new client.
pub fn websocket<U: IntoUri>(uri: U) -> WebSocketRequestBuilder {
    WebSocketExt::websocket(&Client::new(), uri)
}

/// Adds `client.websocket(uri)` to an existing [`Client`].
///
/// If the older `wreq/ws` feature is also enabled, the client's inherent method takes
/// precedence. Call `WebSocketExt::websocket(&client, uri)` to select this implementation.
pub trait WebSocketExt {
    /// Starts a handshake using this client's settings and connection pool.
    fn websocket<U: IntoUri>(&self, uri: U) -> WebSocketRequestBuilder;
}

// ===== impl Client =====

impl WebSocketExt for Client {
    fn websocket<U: IntoUri>(&self, uri: U) -> WebSocketRequestBuilder {
        WebSocketRequestBuilder::new(self.get(uri))
    }
}

type WebSocketStream = tokio_tungstenite::WebSocketStream<Upgraded>;

/// Builds a WebSocket handshake with the settings of a [`RequestBuilder`].
pub struct WebSocketRequestBuilder {
    inner: RequestBuilder,
    accept_key: Option<Cow<'static, str>>,
    protocols: Vec<Cow<'static, str>>,
    config: WebSocketConfig,
}

// ===== impl WebSocketRequestBuilder =====

impl WebSocketRequestBuilder {
    /// Starts a WebSocket handshake using HTTP/1.1 and the supplied request settings.
    pub fn new(inner: RequestBuilder) -> Self {
        Self {
            inner: inner.version(Version::HTTP_11),
            accept_key: None,
            protocols: Vec::new(),
            config: WebSocketConfig::default(),
        }
    }

    /// Sets the HTTP/1.1 `Sec-WebSocket-Key` nonce. The default is a fresh random key.
    #[inline]
    pub fn accept_key<K>(mut self, key: K) -> Self
    where
        K: Into<Cow<'static, str>>,
    {
        self.accept_key = Some(key.into());
        self
    }

    /// Selects the handshake version. HTTP/1.0 and HTTP/1.1 use HTTP/1.1 Upgrade.
    /// The HTTP/1.1 response must include the [`Upgrade` token](https://www.rfc-editor.org/rfc/rfc6455#section-4.1)
    /// in its `Connection` fields.
    /// HTTP/2 requires the `http2` feature and a server that enables
    /// [Extended CONNECT](https://www.rfc-editor.org/rfc/rfc8441#section-5).
    #[inline]
    pub fn version(mut self, version: Version) -> Self {
        self.inner = self.inner.version(version);
        self
    }

    /// Offers subprotocols in preference order. When the list is nonempty, the server
    /// must select one of them.
    #[inline]
    pub fn protocols<P>(mut self, protocols: P) -> Self
    where
        P: IntoIterator,
        P::Item: Into<Cow<'static, str>>,
    {
        self.protocols = protocols.into_iter().map(Into::into).collect();
        self
    }

    /// Limits the size of an incoming frame, in bytes.
    #[inline]
    pub fn max_frame_size(mut self, max_frame_size: usize) -> Self {
        self.config.max_frame_size = Some(max_frame_size);
        self
    }

    /// Sets the read buffer size in bytes.
    #[inline]
    pub fn read_buffer_size(mut self, read_buffer_size: usize) -> Self {
        self.config.read_buffer_size = read_buffer_size;
        self
    }

    /// Sets the target write buffer size in bytes. Zero writes each message immediately.
    #[inline]
    pub fn write_buffer_size(mut self, write_buffer_size: usize) -> Self {
        self.config.write_buffer_size = write_buffer_size;
        self
    }

    /// Limits the write buffer in bytes. This must exceed the target write buffer size.
    #[inline]
    pub fn max_write_buffer_size(mut self, max_write_buffer_size: usize) -> Self {
        self.config.max_write_buffer_size = max_write_buffer_size;
        self
    }

    /// Limits the size of an incoming message, in bytes.
    #[inline]
    pub fn max_message_size(mut self, max_message_size: usize) -> Self {
        self.config.max_message_size = Some(max_message_size);
        self
    }

    /// Sets whether to accept unmasked frames when acting as a server.
    /// This setting has no effect on a client connection.
    #[inline]
    pub fn accept_unmasked_frames(mut self, accept_unmasked_frames: bool) -> Self {
        self.config.accept_unmasked_frames = accept_unmasked_frames;
        self
    }

    /// Sets a handshake request header.
    #[inline]
    pub fn header<K, V>(mut self, key: K, value: V) -> Self
    where
        HeaderName: TryFrom<K>,
        <HeaderName as TryFrom<K>>::Error: Into<http::Error>,
        HeaderValue: TryFrom<V>,
        <HeaderValue as TryFrom<V>>::Error: Into<http::Error>,
    {
        self.inner = self.inner.header(key, value);
        self
    }

    /// Merges headers into the handshake request.
    #[inline]
    pub fn headers(mut self, headers: HeaderMap) -> Self {
        self.inner = self.inner.headers(headers);
        self
    }

    /// Sets the original header names and order for the handshake.
    #[inline]
    pub fn orig_headers(mut self, orig_headers: OrigHeaderMap) -> Self {
        self.inner = self.inner.orig_headers(orig_headers);
        self
    }

    /// Includes client default headers in the handshake when enabled. Defaults to true.
    pub fn default_headers(mut self, enable: bool) -> Self {
        self.inner = self.inner.default_headers(enable);
        self
    }

    /// Sets the `Authorization` header on the handshake request.
    #[inline]
    pub fn auth<V>(mut self, value: V) -> Self
    where
        HeaderValue: TryFrom<V>,
        <HeaderValue as TryFrom<V>>::Error: Into<http::Error>,
    {
        self.inner = self.inner.auth(value);
        self
    }

    /// Sets HTTP Basic authentication credentials for the handshake.
    #[inline]
    pub fn basic_auth<U, P>(mut self, username: U, password: Option<P>) -> Self
    where
        U: fmt::Display,
        P: fmt::Display,
    {
        self.inner = self.inner.basic_auth(username, password);
        self
    }

    /// Sets the bearer token for the handshake.
    #[inline]
    pub fn bearer_auth<T>(mut self, token: T) -> Self
    where
        T: fmt::Display,
    {
        self.inner = self.inner.bearer_auth(token);
        self
    }

    /// Appends serialized parameters to the URI. See [`RequestBuilder::query`].
    #[inline]
    #[cfg(feature = "ws-query")]
    #[cfg_attr(docsrs, doc(cfg(feature = "ws-query")))]
    pub fn query<T: serde::Serialize + ?Sized>(mut self, query: &T) -> Self {
        self.inner = self.inner.query(query);
        self
    }

    /// Set the proxy for this request.
    #[inline]
    pub fn proxy(mut self, proxy: Proxy) -> Self {
        self.inner = self.inner.proxy(proxy);
        self
    }

    /// Set the local address for this request.
    #[inline]
    pub fn local_address<V>(mut self, local_address: V) -> Self
    where
        V: Into<Option<IpAddr>>,
    {
        self.inner = self.inner.local_address(local_address);
        self
    }

    /// Set the local addresses for this request.
    #[inline]
    pub fn local_addresses<V4, V6>(mut self, ipv4: V4, ipv6: V6) -> Self
    where
        V4: Into<Option<Ipv4Addr>>,
        V6: Into<Option<Ipv6Addr>>,
    {
        self.inner = self.inner.local_addresses(ipv4, ipv6);
        self
    }

    /// Binds the connection to the named network interface. See [`RequestBuilder::interface`].
    #[cfg(any(
        target_os = "android",
        target_os = "fuchsia",
        target_os = "illumos",
        target_os = "ios",
        target_os = "linux",
        target_os = "macos",
        target_os = "solaris",
        target_os = "tvos",
        target_os = "visionos",
        target_os = "watchos",
    ))]
    #[cfg_attr(
        docsrs,
        doc(cfg(any(
            target_os = "android",
            target_os = "fuchsia",
            target_os = "illumos",
            target_os = "ios",
            target_os = "linux",
            target_os = "macos",
            target_os = "solaris",
            target_os = "tvos",
            target_os = "visionos",
            target_os = "watchos",
        )))
    )]
    pub fn interface<I>(mut self, interface: I) -> Self
    where
        I: Into<std::borrow::Cow<'static, str>>,
    {
        self.inner = self.inner.interface(interface);
        self
    }

    /// Applies an emulation profile to the handshake. Set it before further HTTP or TLS tuning.
    #[inline]
    pub fn emulation<T: IntoEmulation>(mut self, emulation: T) -> Self {
        self.inner = self.inner.emulation(emulation);
        self
    }

    /// Sends the handshake and returns the HTTP response for inspection.
    /// The `ws` and `wss` URI schemes select HTTP and HTTPS respectively, regardless of case.
    /// Call [`WebSocketResponse::into_websocket`] to validate it and exchange messages.
    pub async fn send(self) -> Result<WebSocketResponse> {
        let (client, request) = self.inner.build_split();
        let mut request = request?;

        if self.config.max_write_buffer_size <= self.config.write_buffer_size {
            return Err(Error::builder(
                "max_write_buffer_size must exceed write_buffer_size",
            ));
        }

        let uri = request.uri_mut();
        let scheme = match uri.scheme() {
            Some(scheme) if scheme == "ws" => Some(Scheme::HTTP),
            Some(scheme) if scheme == "wss" => Some(Scheme::HTTPS),
            _ => None,
        };
        if let Some(scheme) = scheme {
            let mut parts = uri.clone().into_parts();
            parts.scheme = Some(scheme);
            *uri = Uri::from_parts(parts).map_err(Error::builder)?;
        }

        let version = request.version();

        let headers = request.headers_mut();
        headers.insert(
            header::SEC_WEBSOCKET_VERSION,
            HeaderValue::from_static("13"),
        );

        let accept_key = match version {
            Some(Version::HTTP_10 | Version::HTTP_11) => {
                let nonce = self
                    .accept_key
                    .unwrap_or_else(|| Cow::Owned(tungstenite::handshake::client::generate_key()));

                headers.insert(header::UPGRADE, HeaderValue::from_static("websocket"));
                headers.insert(header::CONNECTION, HeaderValue::from_static("upgrade"));
                headers.insert(
                    header::SEC_WEBSOCKET_KEY,
                    HeaderValue::from_str(&nonce).map_err(Error::builder)?,
                );

                *request.method_mut() = Method::GET;
                *request.version_mut() = Some(Version::HTTP_11);
                Some(nonce)
            }
            #[cfg(feature = "http2")]
            Some(Version::HTTP_2) => {
                *request.method_mut() = Method::CONNECT;
                request
                    .extensions_mut()
                    .insert(Protocol::from_static("websocket"));
                None
            }
            unsupported => {
                return Err(Error::upgrade(format!(
                    "unsupported version: {unsupported:?}"
                )));
            }
        };

        if !self.protocols.is_empty() {
            let protocols = Bytes::from(self.protocols.join(", "));
            request.headers_mut().insert(
                header::SEC_WEBSOCKET_PROTOCOL,
                HeaderValue::from_maybe_shared(protocols).map_err(Error::builder)?,
            );
        }

        Ok(WebSocketResponse {
            inner: client.execute(request).await?,
            accept_key,
            protocols: self.protocols,
            config: self.config,
        })
    }
}

/// The handshake response. Its status and headers are accessible through [`Response`].
#[derive(Debug)]
pub struct WebSocketResponse {
    inner: Response,
    accept_key: Option<Cow<'static, str>>,
    protocols: Vec<Cow<'static, str>>,
    config: WebSocketConfig,
}

// ===== impl WebSocketResponse =====

impl Deref for WebSocketResponse {
    type Target = Response;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for WebSocketResponse {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl WebSocketResponse {
    /// Validates the handshake and selected subprotocol, then opens the message stream.
    /// HTTP/1.1 requires `101 Switching Protocols`. HTTP/2 Extended CONNECT accepts any
    /// [2xx response](https://www.rfc-editor.org/rfc/rfc9113.html#section-8.5).
    ///
    /// The message stream supports no [WebSocket extensions](https://www.rfc-editor.org/rfc/rfc6455#section-9.1).
    /// A `Sec-WebSocket-Extensions` response header causes an upgrade error even if the
    /// request offered an extension through a custom header.
    pub async fn into_websocket(self) -> Result<WebSocket> {
        let status = self.inner.status();
        let headers = self.inner.headers();

        match self.inner.version() {
            Version::HTTP_10 | Version::HTTP_11 => {
                if status != StatusCode::SWITCHING_PROTOCOLS {
                    return Err(Error::upgrade(format!("unexpected status code: {status}")));
                }
                if !connection_has_upgrade(headers) {
                    return Err(Error::upgrade("missing upgrade token in connection header"));
                }
                if !headers
                    .get(header::UPGRADE)
                    .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"websocket"))
                {
                    return Err(Error::upgrade("invalid upgrade header"));
                }
                let (nonce, accept) = self
                    .accept_key
                    .zip(headers.get(header::SEC_WEBSOCKET_ACCEPT))
                    .ok_or_else(|| Error::upgrade("missing accept key"))?;
                let expected = tungstenite::handshake::derive_accept_key(nonce.as_bytes());
                if accept.as_bytes() != expected.as_bytes() {
                    return Err(Error::upgrade(format!("invalid accept key: {accept:?}")));
                }
            }
            Version::HTTP_2 if status.is_success() => {}
            Version::HTTP_2 => {
                return Err(Error::upgrade(format!("unexpected status code: {status}")));
            }
            version => return Err(Error::upgrade(format!("unsupported version: {version:?}"))),
        }

        if headers.contains_key(header::SEC_WEBSOCKET_EXTENSIONS) {
            return Err(Error::upgrade("unsupported WebSocket extension"));
        }

        let protocol = headers.get(header::SEC_WEBSOCKET_PROTOCOL).cloned();
        let replied = protocol.as_ref().and_then(|value| value.to_str().ok());
        match (self.protocols.is_empty(), replied) {
            (false, Some(selected)) if self.protocols.contains(&Cow::Borrowed(selected)) => {}
            (true, None) => {}
            (_, Some(selected)) => {
                return Err(Error::upgrade(format!("invalid protocol: {selected}")));
            }
            (false, None) => {
                return Err(Error::upgrade(format!(
                    "missing protocol: {:?}",
                    self.protocols
                )));
            }
        }

        let upgraded = self.inner.upgrade().await?;
        let inner =
            WebSocketStream::from_raw_socket(upgraded, protocol::Role::Client, Some(self.config))
                .await;
        Ok(WebSocket { inner, protocol })
    }
}

fn connection_has_upgrade(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::CONNECTION)
        .iter()
        .flat_map(|value| value.as_bytes().split(|&byte| byte == b','))
        .any(|token| token.trim_ascii().eq_ignore_ascii_case(b"upgrade"))
}

pin_project! {
    /// A WebSocket connection that sends and receives [`Message`]s.
    #[derive(Debug)]
    pub struct WebSocket {
        #[pin]
        inner: WebSocketStream,
        protocol: Option<HeaderValue>,
    }
}

// ===== impl WebSocket =====

impl WebSocket {
    /// Return the selected WebSocket subprotocol, if one has been chosen.
    #[inline]
    pub fn protocol(&self) -> Option<&HeaderValue> {
        self.protocol.as_ref()
    }

    /// Receive another message.
    ///
    /// Returns `None` if the stream has closed.
    #[inline]
    pub async fn recv(&mut self) -> Option<Result<Message>> {
        self.next().await
    }

    /// Send a message.
    #[inline]
    pub async fn send(&mut self, msg: Message) -> Result<()> {
        self.inner
            .send(msg.into_tungstenite())
            .await
            .map_err(Error::websocket)
    }

    /// Consumes the [`WebSocket`] and returns the underlying stream.
    #[inline]
    pub fn into_inner(self) -> Upgraded {
        self.inner.into_inner()
    }

    /// Sends a close frame with the supplied code and reason.
    pub async fn close<C, R>(mut self, code: C, reason: R) -> Result<()>
    where
        C: Into<CloseCode>,
        R: Into<Utf8Bytes>,
    {
        let close_frame = CloseFrame {
            code: code.into().0.into(),
            reason: reason.into().0,
        };

        self.inner
            .close(Some(close_frame))
            .await
            .map_err(Error::websocket)
    }
}

impl Sink<Message> for WebSocket {
    type Error = Error;

    #[inline]
    fn poll_ready(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        self.project()
            .inner
            .poll_ready(cx)
            .map_err(Error::websocket)
    }

    #[inline]
    fn start_send(self: Pin<&mut Self>, item: Message) -> Result<()> {
        self.project()
            .inner
            .start_send(item.into_tungstenite())
            .map_err(Error::websocket)
    }

    #[inline]
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        self.project()
            .inner
            .poll_flush(cx)
            .map_err(Error::websocket)
    }

    #[inline]
    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        self.project()
            .inner
            .poll_close(cx)
            .map_err(Error::websocket)
    }
}

impl FusedStream for WebSocket {
    #[inline]
    fn is_terminated(&self) -> bool {
        self.inner.is_terminated()
    }
}

impl Stream for WebSocket {
    type Item = Result<Message>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            match ready!(self.inner.poll_next_unpin(cx)) {
                Some(Ok(msg)) => {
                    if let Some(msg) = Message::from_tungstenite(msg) {
                        return Poll::Ready(Some(Ok(msg)));
                    }
                }
                Some(Err(err)) => return Poll::Ready(Some(Err(Error::websocket(err)))),
                None => return Poll::Ready(None),
            }
        }
    }
}
