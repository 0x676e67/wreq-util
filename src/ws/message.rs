//! WebSocket messages, UTF-8 payloads, and close codes.

use std::{fmt, ops::Deref};

use bytes::Bytes;

use super::{Error, tungstenite};

/// A byte buffer containing valid UTF-8.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Utf8Bytes(pub(super) tungstenite::Utf8Bytes);

// ===== impl Utf8Bytes =====

impl Utf8Bytes {
    /// Wraps a static string without copying it.
    #[inline]
    pub const fn from_static(str: &'static str) -> Self {
        Self(tungstenite::Utf8Bytes::from_static(str))
    }

    /// Borrows the contents as a string slice.
    #[inline]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Deref for Utf8Bytes {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl fmt::Display for Utf8Bytes {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl TryFrom<Bytes> for Utf8Bytes {
    type Error = std::str::Utf8Error;

    #[inline]
    fn try_from(bytes: Bytes) -> Result<Self, Self::Error> {
        Ok(Self(bytes.try_into()?))
    }
}

impl TryFrom<Vec<u8>> for Utf8Bytes {
    type Error = std::str::Utf8Error;

    #[inline]
    fn try_from(v: Vec<u8>) -> Result<Self, Self::Error> {
        Ok(Self(v.try_into()?))
    }
}

impl From<String> for Utf8Bytes {
    #[inline]
    fn from(s: String) -> Self {
        Self(s.into())
    }
}

impl From<&str> for Utf8Bytes {
    #[inline]
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl From<&String> for Utf8Bytes {
    #[inline]
    fn from(s: &String) -> Self {
        Self(s.into())
    }
}

impl From<Utf8Bytes> for Bytes {
    #[inline]
    fn from(Utf8Bytes(bytes): Utf8Bytes) -> Self {
        bytes.into()
    }
}

impl<T> PartialEq<T> for Utf8Bytes
where
    for<'a> &'a str: PartialEq<T>,
{
    #[inline]
    fn eq(&self, other: &T) -> bool {
        self.as_str() == *other
    }
}

/// Status code used to indicate why an endpoint is closing the WebSocket connection.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CloseCode(pub(super) u16);

// ===== impl CloseCode =====

impl CloseCode {
    /// The connection completed normally.
    pub const NORMAL: CloseCode = CloseCode(1000);

    /// The peer is going away, for example during server shutdown.
    pub const AWAY: CloseCode = CloseCode(1001);

    /// The peer detected a protocol error.
    pub const PROTOCOL: CloseCode = CloseCode(1002);

    /// The peer received an unsupported type of message.
    pub const UNSUPPORTED: CloseCode = CloseCode(1003);

    /// The close frame did not include a status code. Reserved for local use.
    pub const STATUS: CloseCode = CloseCode(1005);

    /// The connection ended without a close frame. Reserved for local use.
    pub const ABNORMAL: CloseCode = CloseCode(1006);

    /// A message contained invalid data, such as invalid UTF-8 in a text frame.
    pub const INVALID: CloseCode = CloseCode(1007);

    /// A message violated the peer's policy.
    pub const POLICY: CloseCode = CloseCode(1008);

    /// The message exceeded the peer's size limit.
    pub const SIZE: CloseCode = CloseCode(1009);

    /// The server did not negotiate an extension required by the client.
    pub const EXTENSION: CloseCode = CloseCode(1010);

    /// The server encountered an unexpected error.
    pub const ERROR: CloseCode = CloseCode(1011);

    /// The server is restarting.
    pub const RESTART: CloseCode = CloseCode(1012);

    /// The server is overloaded. The client can try again later.
    pub const AGAIN: CloseCode = CloseCode(1013);
}

impl From<CloseCode> for u16 {
    #[inline]
    fn from(code: CloseCode) -> u16 {
        code.0
    }
}

impl From<u16> for CloseCode {
    #[inline]
    fn from(code: u16) -> CloseCode {
        CloseCode(code)
    }
}

/// The status code and reason carried by a close frame.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CloseFrame {
    /// The close status code.
    pub code: CloseCode,
    /// The UTF-8 reason supplied by the peer or application.
    pub reason: Utf8Bytes,
}

/// A WebSocket message.
//
// This code comes from https://github.com/snapview/tungstenite-rs/blob/master/src/protocol/message.rs and is under following license:
// Copyright (c) 2017 Alexey Galakhov
// Copyright (c) 2016 Jason Housley
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.
#[derive(Debug, Eq, PartialEq, Clone)]
pub enum Message {
    /// A UTF-8 text message.
    Text(Utf8Bytes),
    /// A binary message.
    Binary(Bytes),
    /// A ping carrying up to 125 bytes. The stream automatically queues a matching pong.
    Ping(Bytes),
    /// A pong carrying up to 125 bytes.
    Pong(Bytes),
    /// Starts or acknowledges the [closing handshake](https://www.rfc-editor.org/rfc/rfc6455#section-7.1.2).
    /// After sending a close frame, continue reading to receive the peer's reply.
    Close(Option<CloseFrame>),
}

// ===== impl Message =====

impl Message {
    pub(super) fn into_tungstenite(self) -> tungstenite::Message {
        match self {
            Self::Text(text) => tungstenite::Message::Text(text.0),
            Self::Binary(binary) => tungstenite::Message::Binary(binary),
            Self::Ping(ping) => tungstenite::Message::Ping(ping),
            Self::Pong(pong) => tungstenite::Message::Pong(pong),
            Self::Close(Some(close)) => {
                tungstenite::Message::Close(Some(tungstenite::protocol::CloseFrame {
                    code: tungstenite::protocol::frame::coding::CloseCode::from(close.code.0),
                    reason: close.reason.0,
                }))
            }
            Self::Close(None) => tungstenite::Message::Close(None),
        }
    }

    pub(super) fn from_tungstenite(message: tungstenite::Message) -> Option<Self> {
        match message {
            tungstenite::Message::Text(text) => Some(Self::Text(Utf8Bytes(text))),
            tungstenite::Message::Binary(binary) => Some(Self::Binary(binary)),
            tungstenite::Message::Ping(ping) => Some(Self::Ping(ping)),
            tungstenite::Message::Pong(pong) => Some(Self::Pong(pong)),
            tungstenite::Message::Close(Some(close)) => Some(Self::Close(Some(CloseFrame {
                code: CloseCode(close.code.into()),
                reason: Utf8Bytes(close.reason),
            }))),
            tungstenite::Message::Close(None) => Some(Self::Close(None)),
            // we can ignore `Frame` frames as recommended by the tungstenite maintainers
            // https://github.com/snapview/tungstenite-rs/issues/268
            tungstenite::Message::Frame(_) => None,
        }
    }

    /// Returns the payload bytes, or the UTF-8 reason for a close message.
    pub fn into_data(self) -> Bytes {
        match self {
            Self::Text(string) => Bytes::from(string),
            Self::Binary(data) | Self::Ping(data) | Self::Pong(data) => data,
            Self::Close(None) => Bytes::new(),
            Self::Close(Some(frame)) => Bytes::from(frame.reason),
        }
    }

    /// Returns the UTF-8 payload or close reason. Invalid UTF-8 produces a decode error.
    pub fn into_text(self) -> super::Result<Utf8Bytes> {
        match self {
            Self::Text(string) => Ok(string),
            Self::Binary(data) | Self::Ping(data) | Self::Pong(data) => {
                Utf8Bytes::try_from(data).map_err(Error::decode)
            }
            Self::Close(None) => Ok(Utf8Bytes::default()),
            Self::Close(Some(frame)) => Ok(frame.reason),
        }
    }

    /// Borrows the UTF-8 payload or close reason. Invalid UTF-8 produces a decode error.
    pub fn to_text(&self) -> super::Result<&str> {
        match self {
            Self::Text(string) => Ok(string.as_str()),
            Self::Binary(data) | Self::Ping(data) | Self::Pong(data) => {
                std::str::from_utf8(data).map_err(Error::decode)
            }
            Self::Close(None) => Ok(""),
            Self::Close(Some(frame)) => Ok(&frame.reason),
        }
    }

    /// Creates a text message.
    pub fn text<S>(string: S) -> Message
    where
        S: Into<Utf8Bytes>,
    {
        Message::Text(string.into())
    }

    /// Creates a binary message.
    pub fn binary<B>(bin: B) -> Message
    where
        B: Into<Bytes>,
    {
        Message::Binary(bin.into())
    }

    /// Creates a ping with the supplied payload.
    pub fn ping<B>(bin: B) -> Message
    where
        B: Into<Bytes>,
    {
        Message::Ping(bin.into())
    }

    /// Creates a pong with the supplied payload.
    pub fn pong<B>(bin: B) -> Message
    where
        B: Into<Bytes>,
    {
        Message::Pong(bin.into())
    }

    /// Creates a close message with an optional status code and reason.
    pub fn close<C>(close: C) -> Message
    where
        C: Into<Option<CloseFrame>>,
    {
        Message::Close(close.into())
    }
}

impl From<String> for Message {
    fn from(string: String) -> Self {
        Message::Text(string.into())
    }
}

impl From<&str> for Message {
    fn from(string: &str) -> Self {
        Message::Text(string.into())
    }
}

impl From<&[u8]> for Message {
    fn from(data: &[u8]) -> Self {
        Message::Binary(Bytes::copy_from_slice(data))
    }
}

impl From<Vec<u8>> for Message {
    fn from(data: Vec<u8>) -> Self {
        Message::Binary(data.into())
    }
}

impl From<Message> for Vec<u8> {
    fn from(msg: Message) -> Self {
        msg.into_data().to_vec()
    }
}
