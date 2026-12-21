use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use std::path::Path;
use tokio::net::TcpListener;
const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const ROWAN: &str = include_str!("../../fixtures/rowan.sitterlight");
const HASH: &str = "500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e";

struct Host {
    url: String,
    client: Client,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Host {
    fn drop(&mut self) {
        self.task.abort()
    }
}
impl Host {
    async fn start(path: &Path) -> Self {
        let app =
            sitterlight_server::app(path, &format!("alice:{A},bob:{B}"), "http://127.0.0.1:4321")
                .unwrap();
        let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/sitterlight.sync.v1.Vault",
            socket.local_addr().unwrap()
        );
        let task = tokio::spawn(async move { axum::serve(socket, app).await.unwrap() });
        Self {
            url,
            client: Client::builder().no_proxy().build().unwrap(),
            task,
        }
    }
    async fn rpc(&self, token: &str, method: &str, body: Value) -> (StatusCode, Value) {
        let response = self
            .client
            .post(format!("{}/{method}", self.url))
            .bearer_auth(token)
            .header("Connect-Protocol-Version", "1")
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = response.status();
        let data = response.bytes().await.unwrap();
        (status, serde_json::from_slice(&data).unwrap_or_default())
    }
}
fn publish(id: &str, base: u32) -> Value {
    json!({"projectId":"rowan","expectedRevision":base,"requestId":id,"document":ROWAN})
}

#[tokio::test]
async fn valid_native_project_persists_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    let server = Host::start(&path).await;
    let (status, rev) = server.rpc(A, "Publish", publish("first", 0)).await;
    assert_eq!(status, StatusCode::OK, "{rev}");
    assert_eq!(rev["revision"], 1);
    assert_eq!(rev["fingerprint"], HASH);
    let mut repeated = publish("first", 0);
    repeated["projectId"] = "other".into();
    assert_eq!(
        server.rpc(A, "Publish", repeated).await.1["code"],
        "already_exists"
    );
    let mut changed = publish("first", 0);
    changed["document"] = format!("{ROWAN} ").into();
    assert_eq!(
        server.rpc(A, "Publish", changed).await.1["code"],
        "already_exists"
    );
    drop(server);
    let fresh = Host::start(&path).await;
    let (status, saved) = fresh.rpc(A, "Read", json!({"projectId":"rowan"})).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(
        storage::decode(saved["document"].as_str().unwrap().as_bytes())
            .unwrap()
            .fingerprint(),
        HASH
    );
}

#[tokio::test]
async fn only_the_authenticated_owner_can_see_their_revisions() {
    let dir = tempfile::tempdir().unwrap();
    let host = Host::start(&dir.path().join("vault.db")).await;
    let read = || json!({"projectId":"rowan"});
    assert_eq!(
        host.rpc("invalid", "Publish", publish("fake", 0)).await.0,
        401
    );
    assert_eq!(host.rpc(A, "Publish", publish("persist", 0)).await.0, 200);
    assert_eq!(host.rpc("", "Read", read()).await.0, 401);
    assert_eq!(host.rpc(B, "Read", read()).await.0, 404);
    assert_eq!(host.rpc(B, "Publish", publish("persist", 0)).await.0, 200);
}

#[tokio::test]
async fn racing_commits_replay_once_and_survive_lost_response() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    let host = Host::start(&path).await;
    assert_eq!(host.rpc(A, "Publish", publish("a", 0)).await.0, 200);
    let mut edited = storage::decode(ROWAN.as_bytes()).unwrap();
    edited.edit("jaw", 50).unwrap();
    let update = |id: &str| {
        let mut input = publish(id, 1);
        input["document"] =
            Value::String(String::from_utf8(storage::encode(&edited).unwrap()).unwrap());
        input
    };
    let (a, b) = tokio::join!(
        host.rpc(A, "Publish", update("b")),
        host.rpc(A, "Publish", update("c"))
    );
    let winning = if a.0 == 200 { "b" } else { "c" };
    let (success, conflict) = if winning == "b" { (a, b) } else { (b, a) };
    assert_eq!(success.1["revision"], 2);
    assert_eq!(conflict.1["code"], "aborted");
    drop(host);
    let fresh = Host::start(&path).await;
    assert_eq!(fresh.rpc(A, "Publish", update(winning)).await, success);
    assert_eq!(
        fresh.rpc(A, "Publish", publish("a", 0)).await.1["revision"],
        1
    );
    assert_eq!(
        fresh.rpc(A, "Publish", update("a")).await.1["code"],
        "already_exists"
    );
    let first = fresh
        .rpc(A, "Read", json!({"projectId":"rowan","revision":1}))
        .await;
    assert_eq!(first.1["fingerprint"], HASH);
    let latest = fresh.rpc(A, "Read", json!({"projectId":"rowan"})).await;
    assert_eq!(latest.1["fingerprint"], edited.fingerprint());
    let history = fresh
        .rpc(A, "History", json!({"projectId":"rowan"}))
        .await
        .1;
    assert_eq!(
        history["items"],
        json!([success.1,{"revision":1,"fingerprint":HASH}])
    );
}

#[tokio::test]
async fn protocol_limits_and_preflight_protect_the_local_service() {
    let dir = tempfile::tempdir().unwrap();
    let host = Host::start(&dir.path().join("vault.db")).await;
    for (origin, allowed) in [
        ("http://127.0.0.1:4321", true),
        ("https://untrusted.invalid", false),
    ] {
        let resp = host
            .client
            .request(reqwest::Method::OPTIONS, format!("{}/Publish", host.url))
            .header("Origin", origin)
            .header("Access-Control-Request-Method", "POST")
            .header(
                "Access-Control-Request-Headers",
                "authorization,content-type,connect-protocol-version",
            )
            .send()
            .await
            .unwrap();
        assert_eq!(
            resp.headers()
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok())
                == Some(origin),
            allowed
        );
    }
    let mut invalid = publish("invalid", 0);
    invalid["document"] = Value::String(ROWAN.replace(HASH, "unknown"));
    assert_eq!(
        host.rpc(A, "Publish", invalid).await.1["code"],
        "invalid_argument"
    );
    assert_eq!(
        host.rpc(A, "Read", json!({"projectId":"../private"}))
            .await
            .0,
        400
    );
    let oversized = host
        .client
        .post(format!("{}/Publish", host.url))
        .bearer_auth(A)
        .header("Content-Type", "application/json")
        .body(vec![0; 5 * 1024 * 1024])
        .send()
        .await
        .unwrap();
    assert_eq!(oversized.status(), 413);
    let mut last = StatusCode::OK;
    for _ in 0..65 {
        last = host.rpc(A, "History", json!({"projectId":"rowan"})).await.0;
        if last == 429 {
            break;
        }
    }
    assert_eq!(last, 429);
    assert_eq!(host.rpc(B, "Publish", publish("persist", 0)).await.0, 200);
}

#[tokio::test]
async fn version_one_database_upgrades_without_losing_binary_protocol_access() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    {
        // Build an old installation, then use only the public HTTP interface to verify it.
        let legacy = rusqlite::Connection::open(&path).unwrap();
        legacy
            .execute_batch(include_str!("../migrations/001.sql"))
            .unwrap();
        legacy
            .execute(
                "INSERT INTO revisions VALUES('alice','rowan',1,?1,?2)",
                [HASH, ROWAN],
            )
            .unwrap();
    }
    let host = Host::start(&path).await;
    // Independent protobuf wire request for field 1, length 5, 'rowan'.
    let response = host
        .client
        .post(format!("{}/Read", host.url))
        .bearer_auth(A)
        .header("Content-Type", "application/proto")
        .header("Connect-Protocol-Version", "1")
        .body(b"\x0a\x05rowan".to_vec())
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "application/proto");
    let body = response.bytes().await.unwrap();
    assert!(body.starts_with(b"\x08\x01\x12\x40"));
    assert_eq!(&body[4..68], HASH.as_bytes());
    assert_eq!(
        host.rpc(A, "Publish", publish("upgrade", 1)).await.1["revision"],
        2
    );
    let page = host
        .rpc(A, "History", json!({"projectId":"rowan","before":2}))
        .await;
    assert_eq!(page.1["items"], json!([{"revision":1,"fingerprint":HASH}]));
}
#[test]
fn unknown_schema_and_ambiguous_credentials_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    let valid = format!("alice:{A}");
    for (auth, origin) in [
        ("alice".to_owned(), "https://host.invalid"),
        (format!("!:{A}"), "https://host.invalid"),
        (format!("alice:{}", "q".repeat(64)), "https://host.invalid"),
        (valid.clone(), "ftp://localhost"),
        (format!("{valid},alice:{B}"), "https://host.invalid"),
        (format!("{valid},bob:{A}"), "https://host.invalid"),
        (valid.clone(), "http://untrusted.invalid"),
        (valid.clone(), "*"),
        (valid.clone(), "https://host.invalid/a"),
        (valid.clone(), "https://host.invalid/?"),
        (valid.clone(), "https://*.invalid"),
        (valid.clone(), "https://host.invalid/"),
    ] {
        assert!(sitterlight_server::app(&path, &auth, origin).is_err());
    }
    assert!(!path.exists());
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.pragma_update(None, "user_version", 99).unwrap();
    assert!(sitterlight_server::app(&path, &valid, "https://host.invalid").is_err());
}

#[tokio::test]
async fn corrupt_snapshots_and_failed_writes_never_replace_a_valid_revision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.db");
    let host = Host::start(&path).await;
    assert_eq!(
        host.rpc(A, "Publish", publish("", 0)).await.1["code"],
        "invalid_argument"
    );
    assert_eq!(host.rpc(A, "Publish", publish("ok", 0)).await.0, 200);
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("CREATE TRIGGER simulate_failure BEFORE INSERT ON receipts BEGIN SELECT RAISE(FAIL,'simulated storage error'); END;").unwrap();
    assert_eq!(
        host.rpc(A, "Publish", publish("retry", 1)).await.1["code"],
        "internal"
    );
    let read = || json!({"projectId":"rowan"});
    assert_eq!(host.rpc(A, "Read", read()).await.1["revision"], 1);
    db.execute_batch("DROP TRIGGER simulate_failure").unwrap();
    assert_eq!(
        host.rpc(A, "Publish", publish("retry", 1)).await.1["revision"],
        2
    );
    db.execute(
        "UPDATE revisions SET document = 'invalid' WHERE revision=2",
        [],
    )
    .unwrap();
    assert_eq!(host.rpc(A, "Read", read()).await.1["code"], "data_loss");
    assert_eq!(
        host.rpc(A, "Read", json!({"projectId":"rowan","revision":1}))
            .await
            .1["fingerprint"],
        HASH
    );
}
