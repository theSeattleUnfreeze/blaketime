use axum::{Json, Router, routing::post};
use blaketime_core::{
    config::NodeConfig,
    rpc::{Method, RpcClient},
};
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use hyper_util::service::TowerToHyperService;
use rustls::ServerConfig;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio_rustls::TlsAcceptor;

fn install_tls_provider() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}

async fn handler(Json(request): Json<Value>) -> Json<Value> {
    assert_eq!(request["method"].as_str(), Some("getblockchaininfo"));
    Json(json!({
        "id": request["id"],
        "error": null,
        "result": {
            "chain": "testnet4",
            "blocks": 1,
            "bestblockhash": "00".repeat(32),
            "initialblockdownload": false
        }
    }))
}

fn tls_acceptor() -> TlsAcceptor {
    let cert = rcgen::generate_simple_self_signed(vec!["localhost".into(), "127.0.0.1".into()])
        .expect("cert");
    let cert_der = CertificateDer::from(cert.cert.der().to_vec());
    let key = PrivateKeyDer::Pkcs8(cert.signing_key.serialize_der().into());
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key)
        .expect("tls config");
    TlsAcceptor::from(Arc::new(config))
}

async fn spawn_https_server() -> (u16, tokio::task::JoinHandle<()>) {
    let acceptor = tls_acceptor();
    let app = Router::new().route("/", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        loop {
            let Ok((tcp, _)) = listener.accept().await else {
                break;
            };
            let acceptor = acceptor.clone();
            let app = app.clone();
            tokio::spawn(async move {
                let Ok(tls) = acceptor.accept(tcp).await else {
                    return;
                };
                let io = TokioIo::new(tls);
                let _ = Builder::new(TokioExecutor::new())
                    .serve_connection(io, TowerToHyperService::new(app))
                    .await;
            });
        }
    });
    (port, task)
}

fn https_client(port: u16, allow_insecure_tls: bool) -> (RpcClient, TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let cookie = dir.path().join("cookie");
    std::fs::write(&cookie, "test-only:dummy").unwrap();
    let config: NodeConfig = serde_json::from_value(json!({
        "url": format!("https://127.0.0.1:{port}"),
        "network": "testnet4",
        "label": "tls fixture",
        "auth": { "type": "cookie", "file": cookie },
        "allowInsecureTls": allow_insecure_tls
    }))
    .unwrap();
    (RpcClient::new(config).expect("client"), dir)
}

#[tokio::test]
async fn rejects_self_signed_tls_by_default() {
    install_tls_provider();
    let (port, task) = spawn_https_server().await;
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let (client, _dir) = https_client(port, false);
    assert_eq!(
        client.call(Method::ChainInfo, json!([])).await,
        Err(blaketime_core::contracts::ErrorCode::Unreachable)
    );
    task.abort();
}

#[tokio::test]
async fn accepts_self_signed_tls_when_opted_in() {
    install_tls_provider();
    let (port, task) = spawn_https_server().await;
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let (client, _dir) = https_client(port, true);
    let value = client
        .call(Method::ChainInfo, json!([]))
        .await
        .expect("rpc");
    assert_eq!(value["chain"].as_str(), Some("testnet4"));
    assert_eq!(value["blocks"].as_u64(), Some(1));
    task.abort();
}
