mod support;

use std::{
    net::{IpAddr, Ipv4Addr},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use hickory_proto::{
    op::{Message, OpCode, ResponseCode},
    rr::{RData, Record, RecordType, rdata::A},
};
use http_body_util::BodyExt;
use support::server;
use wreq::{
    Client,
    dns::{Name, Resolve},
};
use wreq_util::dns::{DohResolver, DohResolverBuilder};

/// Resolves `app.test.`, returns NXDOMAIN for `missing.test.`, and NODATA otherwise.
fn doh_server(hits: Arc<AtomicUsize>) -> server::Server {
    server::http(move |req| {
        let hits = hits.clone();
        async move {
            hits.fetch_add(1, Ordering::SeqCst);
            assert_eq!(req.method(), "POST");
            assert_eq!(req.headers()["content-type"], "application/dns-message");
            assert_eq!(req.headers()["accept"], "application/dns-message");

            let body = req.into_body().collect().await.unwrap().to_bytes();
            let request = Message::from_vec(&body).unwrap();
            assert_eq!(request.metadata.id, 0);

            let query = request.queries[0].clone();
            let mut response = Message::response(0, OpCode::Query);
            response.metadata.recursion_desired = true;
            response.metadata.recursion_available = true;

            if query.name().to_ascii() == "app.test." && query.query_type() == RecordType::A {
                response.add_answer(Record::from_rdata(
                    query.name().clone(),
                    300,
                    RData::A(A(Ipv4Addr::LOCALHOST)),
                ));
            } else if query.name().to_ascii() == "missing.test." {
                response.metadata.response_code = ResponseCode::NXDomain;
            }
            response.add_query(query);

            http::Response::builder()
                .header("content-type", "application/dns-message")
                .body(response.to_vec().unwrap().into())
                .unwrap()
        }
    })
}

fn resolver_builder(doh: &server::Server) -> DohResolverBuilder {
    // `doh.test` only resolves through the bootstrap address.
    DohResolver::builder()
        .endpoint(format!("http://doh.test:{}/dns-query", doh.addr().port()))
        .bootstrap([IpAddr::V4(Ipv4Addr::LOCALHOST)])
        .client_builder(Client::builder().no_proxy())
}

#[tokio::test]
async fn resolves_and_caches() {
    let hits = Arc::new(AtomicUsize::new(0));
    let doh = doh_server(hits.clone());
    let app = server::http(|_| async { http::Response::new("ok".into()) });
    let resolver = resolver_builder(&doh).build().unwrap();
    let url = format!("http://app.test:{}/", app.addr().port());

    // Separate clients do not share a connection pool, so each request has to
    // resolve the name. Only the first one should reach the DoH server.
    for _ in 0..2 {
        let client = Client::builder()
            .dns_resolver(resolver.clone())
            .no_proxy()
            .build()
            .unwrap();
        let text = client.get(&url).send().await.unwrap().text().await.unwrap();
        assert_eq!(text, "ok");
        // One A and one AAAA query.
        assert_eq!(hits.load(Ordering::SeqCst), 2);
    }
}

#[tokio::test]
async fn concurrent_lookups_share_one_query() {
    let hits = Arc::new(AtomicUsize::new(0));
    let doh = doh_server(hits.clone());
    let resolver = resolver_builder(&doh).build().unwrap();

    let mut lookups = tokio::task::JoinSet::new();
    for _ in 0..8 {
        lookups.spawn(resolver.resolve(Name::from("app.test")));
    }
    while let Some(addrs) = lookups.join_next().await {
        let addrs: Vec<_> = addrs.unwrap().unwrap().collect();
        assert_eq!(addrs, [(Ipv4Addr::LOCALHOST, 0).into()]);
    }
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}

fn failing_server(hits: Arc<AtomicUsize>) -> server::Server {
    server::http(move |_| {
        hits.fetch_add(1, Ordering::SeqCst);
        async {
            http::Response::builder()
                .status(503)
                .body(wreq::Body::default())
                .unwrap()
        }
    })
}

#[tokio::test]
async fn returns_doh_error_by_default_and_retries() {
    let hits = Arc::new(AtomicUsize::new(0));
    let doh = failing_server(hits.clone());
    let resolver = resolver_builder(&doh).build().unwrap();

    for _ in 0..2 {
        let error = resolver
            .resolve(Name::from("localhost"))
            .await
            .err()
            .unwrap();
        assert_eq!(
            error.to_string(),
            "DoH server returned status 503 Service Unavailable"
        );
    }
    assert_eq!(hits.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn uses_configured_fallback_without_caching_its_answer() {
    let hits = Arc::new(AtomicUsize::new(0));
    let doh = failing_server(hits.clone());
    let fallback_hits = Arc::new(AtomicUsize::new(0));
    let fallback_server = doh_server(fallback_hits.clone());
    let fallback = resolver_builder(&fallback_server)
        .cache_size(0)
        .build()
        .unwrap();
    let resolver = resolver_builder(&doh).fallback(fallback).build().unwrap();

    for _ in 0..2 {
        let addrs: Vec<_> = resolver
            .resolve(Name::from("app.test"))
            .await
            .unwrap()
            .collect();
        assert_eq!(addrs, [(Ipv4Addr::LOCALHOST, 0).into()]);
    }
    assert_eq!(hits.load(Ordering::SeqCst), 4);
    assert_eq!(fallback_hits.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn no_fallback_for_missing_names() {
    let hits = Arc::new(AtomicUsize::new(0));
    let doh = doh_server(hits.clone());

    let fallback_hits = Arc::new(AtomicUsize::new(0));
    let fallback_server = failing_server(fallback_hits.clone());
    let fallback = resolver_builder(&fallback_server).build().unwrap();
    let resolver = resolver_builder(&doh).fallback(fallback).build().unwrap();

    for name in ["missing.test", "empty.test"] {
        let error = resolver.resolve(Name::from(name)).await.err().unwrap();
        assert_eq!(error.to_string(), format!("no addresses found for {name}"));
    }
    assert_eq!(hits.load(Ordering::SeqCst), 4);
    assert_eq!(fallback_hits.load(Ordering::SeqCst), 0);
}
