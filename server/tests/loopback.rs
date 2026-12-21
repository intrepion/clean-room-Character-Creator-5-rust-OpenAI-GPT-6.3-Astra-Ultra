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
