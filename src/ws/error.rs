use std::{error, fmt};

type BoxError = Box<dyn error::Error + Send + Sync>;

/// An error building a WebSocket request, upgrading the connection, or exchanging messages.
#[derive(Debug)]
pub struct Error(Kind);

#[derive(Debug)]
enum Kind {
    Http(wreq::Error),
    Builder(BoxError),
    Upgrade(BoxError),
    WebSocket(BoxError),
    Decode(BoxError),
}

impl Error {
    pub(super) fn builder(source: impl Into<BoxError>) -> Self {
        Self(Kind::Builder(source.into()))
    }

    pub(super) fn upgrade(source: impl Into<BoxError>) -> Self {
        Self(Kind::Upgrade(source.into()))
    }

    pub(super) fn websocket(source: tokio_tungstenite::tungstenite::Error) -> Self {
        Self(Kind::WebSocket(source.into()))
    }

    pub(super) fn decode(source: impl Into<BoxError>) -> Self {
        Self(Kind::Decode(source.into()))
    }

    /// Returns the underlying HTTP client error, if one occurred.
    pub fn as_http(&self) -> Option<&wreq::Error> {
        match &self.0 {
            Kind::Http(error) => Some(error),
            _ => None,
        }
    }

    /// Returns true if building the request or configuring the socket failed.
    pub fn is_builder(&self) -> bool {
        matches!(self.0, Kind::Builder(_)) || self.as_http().is_some_and(wreq::Error::is_builder)
    }

    /// Returns true if the handshake was rejected or the transport upgrade failed.
    pub fn is_upgrade(&self) -> bool {
        matches!(self.0, Kind::Upgrade(_)) || self.as_http().is_some_and(wreq::Error::is_upgrade)
    }

    /// Returns true if reading or writing WebSocket frames failed after the upgrade.
    pub fn is_websocket(&self) -> bool {
        matches!(self.0, Kind::WebSocket(_))
    }

    /// Returns true if a message or HTTP response could not be encoded or decoded.
    pub fn is_decode(&self) -> bool {
        matches!(self.0, Kind::Decode(_)) || self.as_http().is_some_and(wreq::Error::is_decode)
    }

    /// Returns true if the underlying HTTP request or response body failed.
    pub fn is_body(&self) -> bool {
        self.as_http().is_some_and(wreq::Error::is_body)
    }
}

impl From<wreq::Error> for Error {
    fn from(source: wreq::Error) -> Self {
        Self(Kind::Http(source))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Kind::Http(error) => fmt::Display::fmt(error, f),
            Kind::Builder(error) => write!(f, "WebSocket request error: {error}"),
            Kind::Upgrade(error) => write!(f, "WebSocket upgrade error: {error}"),
            Kind::WebSocket(error) => write!(f, "WebSocket stream error: {error}"),
            Kind::Decode(error) => write!(f, "WebSocket message conversion error: {error}"),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match &self.0 {
            Kind::Http(error) => error,
            Kind::Builder(error)
            | Kind::Upgrade(error)
            | Kind::WebSocket(error)
            | Kind::Decode(error) => error.as_ref(),
        })
    }
}
