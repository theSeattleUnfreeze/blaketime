use axum::{Json, Router, extract::State, routing::post};
use blaketime_core::{
    collector::NodeService,
    config::Config,
    contracts::{ConnectionState, ErrorCode, Snapshot},
};
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};
use tokio::time::{Duration, timeout};

#[derive(Clone)]
struct Fake {
    tip: Arc<AtomicU32>,
    mode: Arc<AtomicU32>,
}
async fn handler(State(fake): State<Fake>, Json(request): Json<Value>) -> Json<Value> {
    let tip = fake.tip.load(Ordering::Relaxed);
    let mode = fake.mode.load(Ordering::Relaxed);
    let hash = |height: u32| format!("{height:064x}");
    let method = request["method"].as_str().unwrap();
    if mode == 10 {
        return Json(
            json!({"result":null,"error":{"code":-28,"message":"loading"},"id":request["id"]}),
        );
    }
    let result = match method {
        "getblockchaininfo" => {
            json!({"chain":"testnet4","blocks":tip,"bestblockhash":hash(tip),"initialblockdownload":false})
        }
        "getblockhash" => json!("00000000da84f2bafbbc53dee25a72ae507ff4914b867c565be350b0da8bf043"),
        "getdeploymentinfo" => {
            json!({"hash":hash(tip),"blake2b":{"height":150308,"active":tip+1>=150308}})
        }
        "getblockheader" => {
            let height = u32::from_str_radix(
                request["params"][0]
                    .as_str()
                    .unwrap()
                    .trim_start_matches('0'),
                16,
            )
            .unwrap();
            let difficulty_key = if mode == 11 {
                "difficulty_blake2b"
            } else {
                "difficulty"
            };
            let mut header = json!({"hash":hash(height),"height":height,"time":1700000000_i64+i64::from(height)*600,"header_version":if height>=150308 {2} else {0},"previousblockhash":hash(height.saturating_sub(1))});
            header[difficulty_key] = json!(1234.0);
            header
        }
        "getblockstats" => {
            json!({"blockhash":hash(tip),"height":tip,"subsidy":5000000000_u64,"totalfee":12345,"txs":40})
        }
        "getblock" => json!({"hash":hash(tip),"size":12000,"txcount":40}),
        "getnetworkhashps" => json!(123456.0),
        "getmempoolinfo" => {
            json!({"size":0,"bytes":0,"usage":100,"maxmempool":300000000,"mempoolminfee":0.00001})
        }
        "getnetworkinfo" => json!({"connections":8}),
        "estimatesmartfee" => json!({"blocks":request["params"][0],"feerate":0.00001}),
        _ => panic!("unexpected RPC"),
    };
    Json(json!({"result":result,"error":null,"id":request["id"]}))
}

async fn spawn_fixture(tip: u32) -> (Config, Fake, tempfile::TempDir, tokio::task::JoinHandle<()>) {
    let fake = Fake {
        tip: Arc::new(AtomicU32::new(tip)),
        mode: Arc::new(AtomicU32::new(0)),
    };
    let server = Router::new()
        .route("/", post(handler))
        .with_state(fake.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, server).await.unwrap();
    });
    let dir = tempfile::tempdir().unwrap();
    let cookie = dir.path().join("cookie");
    std::fs::write(&cookie, "test-only:dummy").unwrap();
    let config: Config = serde_json::from_value(json!({
        "schemaVersion":1,
        "node":{
            "url":format!("http://{addr}"),
            "network":"testnet4",
            "label":"fixture",
            "auth":{"type":"cookie","file":cookie}
        }
    }))
    .unwrap();
    (config, fake, dir, task)
}

async fn wait_healthy(service: &NodeService) -> Snapshot {
    timeout(Duration::from_secs(15), async {
        loop {
            let snapshot = service.snapshot().await;
            if snapshot.state == ConnectionState::Connected
                && snapshot.chain.is_some()
                && snapshot.error.is_none()
            {
                return snapshot;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("healthy snapshot")
}

#[tokio::test]
async fn recovers_after_transient_unreachable_errors() {
    let (config, fake, _dir, task) = spawn_fixture(150310).await;
    let service = NodeService::start(Some(config)).unwrap();
    let connected = wait_healthy(&service).await;
    assert_eq!(connected.chain.unwrap().tip.height, 150310);
    fake.mode.store(10, Ordering::Relaxed);
    timeout(Duration::from_secs(8), async {
        loop {
            let snapshot = service.snapshot().await;
            if snapshot.error == Some(ErrorCode::Unreachable) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("error after failure");
    let mid = service.snapshot().await;
    assert_eq!(mid.chain.unwrap().tip.height, 150310);
    fake.mode.store(0, Ordering::Relaxed);
    service.check().await.unwrap();
    let recovered = wait_healthy(&service).await;
    assert_eq!(recovered.chain.unwrap().tip.height, 150310);
    service.shutdown();
    task.abort();
}

#[tokio::test]
async fn marks_snapshot_stale_when_polls_stop_updating() {
    let (config, fake, _dir, task) = spawn_fixture(150310).await;
    let service = NodeService::start(Some(config)).unwrap();
    wait_healthy(&service).await;
    fake.mode.store(10, Ordering::Relaxed);
    timeout(Duration::from_secs(8), async {
        loop {
            if service.snapshot().await.error == Some(ErrorCode::Unreachable) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_secs(31)).await;
    assert_eq!(service.snapshot().await.state, ConnectionState::Stale);
    service.shutdown();
    task.abort();
}

#[tokio::test]
async fn publishes_reorg_tip_changes_from_the_collector_loop() {
    let (config, fake, _dir, task) = spawn_fixture(150310).await;
    let service = NodeService::start(Some(config)).unwrap();
    wait_healthy(&service).await;
    fake.tip.store(150308, Ordering::Relaxed);
    service.check().await.unwrap();
    timeout(Duration::from_secs(8), async {
        loop {
            let height = service
                .snapshot()
                .await
                .chain
                .as_ref()
                .map(|c| c.tip.height);
            if height == Some(150308) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("reorg height");
    service.shutdown();
    task.abort();
}

#[tokio::test]
async fn accepts_difficulty_blake2b_headers() {
    let (config, fake, _dir, task) = spawn_fixture(150310).await;
    fake.mode.store(11, Ordering::Relaxed);
    let service = NodeService::start(Some(config)).unwrap();
    let connected = wait_healthy(&service).await;
    assert_eq!(connected.chain.unwrap().tip.height, 150310);
    service.shutdown();
    task.abort();
}

#[tokio::test]
async fn starts_disconnected_when_the_node_never_responds() {
    let (config, fake, _dir, task) = spawn_fixture(150310).await;
    fake.mode.store(10, Ordering::Relaxed);
    let service = NodeService::start(Some(config)).unwrap();
    timeout(Duration::from_secs(12), async {
        loop {
            let snapshot = service.snapshot().await;
            if snapshot.state == ConnectionState::Disconnected {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("disconnected");
    service.shutdown();
    task.abort();
}
