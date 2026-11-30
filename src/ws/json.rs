use serde::{
    Serialize,
    de::{DeserializeOwned, Error as _},
};

use super::{Error, Message, Utf8Bytes};

impl Message {
    /// Serializes a value as a UTF-8 JSON text message.
    #[cfg_attr(docsrs, doc(cfg(feature = "ws-json")))]
    pub fn text_from_json<T: Serialize + ?Sized>(json: &T) -> super::Result<Self> {
        serde_json::to_string(json)
            .map(Utf8Bytes::from)
            .map(Message::Text)
            .map_err(Error::decode)
    }

    /// Serializes a value as a binary message containing JSON bytes.
    #[cfg_attr(docsrs, doc(cfg(feature = "ws-json")))]
    pub fn binary_from_json<T: Serialize + ?Sized>(json: &T) -> super::Result<Self> {
        serde_json::to_vec(json)
            .map(bytes::Bytes::from)
            .map(Message::Binary)
            .map_err(Error::decode)
    }

    /// Deserializes a text or binary JSON message. Control messages return a decode error.
    #[cfg_attr(docsrs, doc(cfg(feature = "ws-json")))]
    pub fn json<T: DeserializeOwned>(&self) -> super::Result<T> {
        match self {
            Self::Text(x) => serde_json::from_str(x).map_err(Error::decode),
            Self::Binary(x) => serde_json::from_slice(x).map_err(Error::decode),
            Self::Ping(_) | Self::Pong(_) | Self::Close(_) => Err(Error::decode(
                serde_json::Error::custom("neither text nor binary"),
            )),
        }
    }
}

#[cfg(test)]
mod test {
    use serde::{Deserialize, Serialize};

    use super::Message;

    #[derive(Default, Serialize, Deserialize)]
    struct Content {
        message: String,
    }

    #[test]
    pub fn text_json() -> crate::ws::Result<()> {
        let content = Content::default();
        let message = Message::text_from_json(&content)?;
        assert!(matches!(message, Message::Text(_)));
        let _: Content = message.json()?;

        Ok(())
    }

    #[test]
    pub fn binary_json() -> crate::ws::Result<()> {
        let content = Content::default();
        let message = Message::binary_from_json(&content)?;
        assert!(matches!(message, Message::Binary(_)));
        let _: Content = message.json()?;

        Ok(())
    }
}
