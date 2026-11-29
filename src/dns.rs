//! DNS resolvers that plug into [`wreq::ClientBuilder::dns_resolver`].

mod doh;

pub use self::doh::{DohProvider, DohResolver, DohResolverBuilder};

/// Error type returned by the resolvers in this module.
pub type BoxError = Box<dyn std::error::Error + Send + Sync>;
