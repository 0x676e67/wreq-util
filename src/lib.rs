#![deny(unused)]
#![deny(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(test, deny(warnings))]
#![cfg_attr(not(test), warn(unused_crate_dependencies))]
#![doc = include_str!("../README.md")]

#[cfg(feature = "doh")]
#[cfg_attr(docsrs, doc(cfg(feature = "doh")))]
pub mod dns;
#[cfg(feature = "emulation")]
pub mod emulate;
#[cfg(feature = "emulation")]
mod rand;
pub mod tower;
#[cfg(feature = "ws")]
#[cfg_attr(docsrs, doc(cfg(feature = "ws")))]
pub mod ws;

#[cfg(all(feature = "http2", not(feature = "ws")))]
use http2 as _;

#[cfg(feature = "emulation")]
pub use self::emulate::{Emulation, Platform, Profile};
#[cfg(feature = "ws")]
pub use self::ws::{WebSocketExt, websocket};
