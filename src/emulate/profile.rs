//! Emulation for different browsers.

pub mod chrome;
pub mod firefox;
pub mod okhttp;
pub mod opera;
pub mod safari;

use typed_builder::TypedBuilder;
#[cfg(feature = "emulation-compression")]
use wreq::header::ACCEPT_ENCODING;
use wreq::{
    Group,
    header::{ACCEPT, ACCEPT_LANGUAGE, HeaderMap, HeaderName, HeaderValue, USER_AGENT},
    http2::{
        HeadersDependency, HeadersPriority, Http2Options, Priorities, Priority, PseudoId,
        PseudoOrder, SettingId, SettingsOrder, StreamDependency, StreamId,
    },
    tls::{
        AlpnProtocol, AlpsProtocol, EchGrease, EchGreaseAead, ExtensionType, KeyShare, Tls13Cipher,
        TlsOptions, TlsVersion, compress::CertificateCompressor,
    },
};

use super::{
    Emulation, Platform,
    compress::{BrotliCompressor, ZlibCompressor, ZstdCompressor},
};

trait Http2ForPlatform {
    fn for_platform(self, platform: Platform) -> Http2Options;
}

impl Http2ForPlatform for Http2Options {
    fn for_platform(self, _: Platform) -> Http2Options {
        self
    }
}

struct PerPlatform(fn(Platform) -> Http2Options);

impl Http2ForPlatform for PerPlatform {
    fn for_platform(self, platform: Platform) -> Http2Options {
        (self.0)(platform)
    }
}

fn build_standard_emulation(
    group: &'static str,
    tls_options: TlsOptions,
    http2_options: Option<Http2Options>,
    default_headers: Option<HeaderMap>,
) -> wreq::Emulation {
    let mut builder = wreq::Emulation::builder().tls_options(tls_options);

    if let Some(http2_options) = http2_options {
        builder = builder.http2_options(http2_options);
    }

    if let Some(headers) = default_headers {
        builder = builder.headers(headers);
    }

    builder.build(Group::new(group))
}

/// TLS 1.3 suites in the order BoringSSL picks when AES hardware is present.
///
/// Profiles that used `aes_hw_override(true)` got this order on every machine,
/// so it is now spelled out instead of following the local CPU.
const TLS13_AES_FIRST: &[Tls13Cipher] = &[
    Tls13Cipher::AES_128_GCM_SHA256,
    Tls13Cipher::AES_256_GCM_SHA384,
    Tls13Cipher::CHACHA20_POLY1305_SHA256,
];

/// ECH GREASE as BoringSSL sends it with AES hardware present.
fn boringssl_ech_grease(enabled: bool) -> Option<EchGrease> {
    enabled.then_some(EchGrease::Aead(EchGreaseAead::AES_128_GCM))
}
