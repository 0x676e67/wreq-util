use super::*;
use crate::emulate::wtf_hash;

pub fn header_initializer(
    sec_ch_ua: &'static str,
    ua: &'static str,
    emulation_os: Platform,
    strategy: Strategy,
) -> HeaderMap {
    let mut headers = HeaderMap::new();
    match strategy {
        Strategy::Navigate => {
            header_chrome_sec_ch_ua!(
                headers,
                sec_ch_ua,
                emulation_os.platform(),
                emulation_os.is_mobile()
            );
            headers.insert(
                UPGRADE_INSECURE_REQUESTS,
                HeaderValue::from_static("1"),
            );
            header_chrome_ua!(headers, ua);
            header_chrome_accept!(headers);
            header_chrome_sec_fetch!(headers);
            header_chrome_accept_encoding!(headers);
        }
        Strategy::Fetch => {
            let mobile = if emulation_os.is_mobile() { "?1" } else { "?0" };
            let platform = emulation_os.platform();
            for name in wtf_hash::header_order(&[
                "sec-ch-ua",
                "sec-ch-ua-mobile",
                "sec-ch-ua-platform",
                "user-agent",
            ]) {
                match name {
                    "sec-ch-ua" => {
                        headers.insert(SEC_CH_UA, HeaderValue::from_static(sec_ch_ua));
                    }
                    "sec-ch-ua-mobile" => {
                        headers.insert(SEC_CH_UA_MOBILE, HeaderValue::from_static(mobile));
                    }
                    "sec-ch-ua-platform" => {
                        headers.insert(
                            SEC_CH_UA_PLATFORM,
                            HeaderValue::from_static(platform),
                        );
                    }
                    "user-agent" => {
                        header_chrome_ua!(headers, ua);
                    }
                    _ => {}
                }
            }
            headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
            headers.insert(SEC_FETCH_SITE, HeaderValue::from_static("none"));
            headers.insert(SEC_FETCH_MODE, HeaderValue::from_static("cors"));
            headers.insert(SEC_FETCH_DEST, HeaderValue::from_static("empty"));
            header_chrome_accept_encoding!(headers);
        }
    }
    headers
}

pub fn header_initializer_with_zstd(
    sec_ch_ua: &'static str,
    ua: &'static str,
    emulation_os: Platform,
    strategy: Strategy,
) -> HeaderMap {
    let mut headers = HeaderMap::new();
    match strategy {
        Strategy::Navigate => {
            header_chrome_sec_ch_ua!(
                headers,
                sec_ch_ua,
                emulation_os.platform(),
                emulation_os.is_mobile()
            );
            headers.insert(
                UPGRADE_INSECURE_REQUESTS,
                HeaderValue::from_static("1"),
            );
            header_chrome_ua!(headers, ua);
            header_chrome_accept!(headers);
            header_chrome_sec_fetch!(headers);
            header_chrome_accept_encoding!(zstd, headers);
        }
        Strategy::Fetch => {
            let mobile = if emulation_os.is_mobile() { "?1" } else { "?0" };
            let platform = emulation_os.platform();
            for name in wtf_hash::header_order(&[
                "sec-ch-ua",
                "sec-ch-ua-mobile",
                "sec-ch-ua-platform",
                "user-agent",
            ]) {
                match name {
                    "sec-ch-ua" => {
                        headers.insert(SEC_CH_UA, HeaderValue::from_static(sec_ch_ua));
                    }
                    "sec-ch-ua-mobile" => {
                        headers.insert(SEC_CH_UA_MOBILE, HeaderValue::from_static(mobile));
                    }
                    "sec-ch-ua-platform" => {
                        headers.insert(
                            SEC_CH_UA_PLATFORM,
                            HeaderValue::from_static(platform),
                        );
                    }
                    "user-agent" => {
                        header_chrome_ua!(headers, ua);
                    }
                    _ => {}
                }
            }
            headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
            headers.insert(SEC_FETCH_SITE, HeaderValue::from_static("none"));
            headers.insert(SEC_FETCH_MODE, HeaderValue::from_static("cors"));
            headers.insert(SEC_FETCH_DEST, HeaderValue::from_static("empty"));
            header_chrome_accept_encoding!(zstd, headers);
        }
    }
    headers
}

pub fn header_initializer_with_zstd_priority(
    sec_ch_ua: &'static str,
    ua: &'static str,
    emulation_os: Platform,
    strategy: Strategy,
) -> HeaderMap {
    let mut headers = HeaderMap::new();
    match strategy {
        Strategy::Navigate => {
            header_chrome_sec_ch_ua!(
                headers,
                sec_ch_ua,
                emulation_os.platform(),
                emulation_os.is_mobile()
            );
            headers.insert(
                UPGRADE_INSECURE_REQUESTS,
                HeaderValue::from_static("1"),
            );
            header_chrome_ua!(headers, ua);
            header_chrome_accept!(headers);
            header_chrome_sec_fetch!(headers);
            header_chrome_accept_encoding!(zstd, headers);
            headers.insert(
                PRIORITY,
                HeaderValue::from_static("u=0, i"),
            );
        }
        Strategy::Fetch => {
            let mobile = if emulation_os.is_mobile() { "?1" } else { "?0" };
            let platform = emulation_os.platform();
            for name in wtf_hash::header_order(&[
                "sec-ch-ua",
                "sec-ch-ua-mobile",
                "sec-ch-ua-platform",
                "user-agent",
            ]) {
                match name {
                    "sec-ch-ua" => {
                        headers.insert(SEC_CH_UA, HeaderValue::from_static(sec_ch_ua));
                    }
                    "sec-ch-ua-mobile" => {
                        headers.insert(SEC_CH_UA_MOBILE, HeaderValue::from_static(mobile));
                    }
                    "sec-ch-ua-platform" => {
                        headers.insert(
                            SEC_CH_UA_PLATFORM,
                            HeaderValue::from_static(platform),
                        );
                    }
                    "user-agent" => {
                        header_chrome_ua!(headers, ua);
                    }
                    _ => {}
                }
            }
            headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
            headers.insert(SEC_FETCH_SITE, HeaderValue::from_static("none"));
            headers.insert(SEC_FETCH_MODE, HeaderValue::from_static("cors"));
            headers.insert(SEC_FETCH_DEST, HeaderValue::from_static("empty"));
            header_chrome_accept_encoding!(zstd, headers);
            headers.insert(
                PRIORITY,
                HeaderValue::from_static("u=1, i"),
            );
        }
    }
    headers
}

pub fn header_initializer_chrome157(
    sec_ch_ua: &'static str,
    ua: &'static str,
    emulation_os: Platform,
) -> HeaderMap {
    let mut headers = header_initializer_with_zstd_priority(sec_ch_ua, ua, emulation_os);
    headers.insert(ACCEPT, HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,image/jxl,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7"));
    headers
}

pub fn header_initializer_chrome152(
    sec_ch_ua: &'static str,
    ua: &'static str,
    emulation_os: Platform,
) -> HeaderMap {
    let mut headers = HeaderMap::new();
    header_chrome_sec_ch_ua!(
        headers,
        sec_ch_ua,
        emulation_os.platform(),
        emulation_os.is_mobile()
    );
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US,en;q=0.9"));
    headers.insert(
        HeaderName::from_static("upgrade-insecure-requests"),
        HeaderValue::from_static("1"),
    );
    header_chrome_ua!(headers, ua);
    header_chrome_accept!(headers);
    header_chrome_sec_fetch!(headers);
    header_chrome_accept_encoding!(zstd_only, headers);
    headers.insert(
        HeaderName::from_static("priority"),
        HeaderValue::from_static("u=0, i"),
    );
    headers
}
