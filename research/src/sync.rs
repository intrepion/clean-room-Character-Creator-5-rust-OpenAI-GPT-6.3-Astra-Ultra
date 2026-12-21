//! A fixed Connect/JSON exercise against a private local process. No external URL.
use super::{Fallible, STUDY, Sample};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

const LIMIT: Duration = Duration::from_secs(10);

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn server(binary: &Path, dir: &Path) -> Fallible<(Server, SocketAddr, String)> {
    let key = Command::new(binary)
        .arg("--new-token")
        .output()
        .map_err(|e| e.to_string())?;
    let token = String::from_utf8(key.stdout)
        .map_err(|_| "Token generation failed")?
        .trim()
        .to_owned();
    if !key.status.success() || token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Service could not issue an ephemeral credential".into());
    }
    let mut child = Server(
        Command::new(binary)
            .env("SITTERLIGHT_CREDENTIALS", format!("benchmark:{token}"))
            .env("SITTERLIGHT_LISTEN", "127.0.0.1:0")
            .env("SITTERLIGHT_ORIGIN", "http://127.0.0.1:4321")
            .env("SITTERLIGHT_DB", dir.join("ephemeral.sqlite3"))
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?,
    );
    let pipe = child.0.stdout.take().ok_or("Missing readiness pipe")?;
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut line = String::new();
        if BufReader::new(pipe.take(512)).read_line(&mut line).is_ok() {
            let _ = tx.send(line);
        }
    });
    let message = rx
        .recv_timeout(LIMIT)
        .map_err(|_| "Service did not start")?;
    let addr = message
        .trim()
        .strip_prefix("Sitterlight service listening at http://")
        .and_then(|s| s.parse::<SocketAddr>().ok())
        .filter(|addr| addr.ip().is_loopback())
        .ok_or("Expected a loopback listener")?;
    Ok((child, addr, token))
}

// The service's unary JSON replies are small, connection-delimited HTTP/1.0 messages.
// Reject redirects, encoding changes and oversized responses.
fn rpc(addr: SocketAddr, key: &str, method: &str, body: Value) -> Fallible<(Value, u64)> {
    let body = body.to_string();
    let request = format!(
        "POST /sitterlight.sync.v1.Vault/{method} HTTP/1.0\r\nHost: {addr}\r\nContent-Type: application/json\r\nConnect-Protocol-Version: 1\r\nAuthorization: Bearer {key}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut reply = String::new();
    let mut tcp = TcpStream::connect_timeout(&addr, LIMIT).map_err(|e| e.to_string())?;
    tcp.set_read_timeout(Some(LIMIT))
        .and_then(|()| tcp.set_write_timeout(Some(LIMIT)))
        .and_then(|()| tcp.write_all(request.as_bytes()))
        .and_then(|()| tcp.take(65537).read_to_string(&mut reply))
        .map_err(|e| e.to_string())?;
    if reply.len() > 65536 || !reply.starts_with("HTTP/1.0 200 ") {
        return Err("Unexpected service response".into());
    }
    let (_, content) = reply.split_once("\r\n\r\n").ok_or("Missing JSON payload")?;
    let parsed = serde_json::from_str(content).map_err(|e| e.to_string())?;
    Ok((parsed, (request.len() + reply.len()) as u64))
}

fn session(addr: SocketAddr, token: &str, id: u8, expected: &str) -> Fallible<u64> {
    let name = format!("rowan-{id}");
    let text = std::str::from_utf8(STUDY).map_err(|e| e.to_string())?;
    let (receipt, sent) = rpc(
        addr,
        token,
        "Publish",
        json!({"projectId":name,"requestId":name,"expectedRevision":0,"document":text}),
    )?;
    let (snapshot, read) = rpc(addr, token, "Read", json!({"projectId":name}))?;
    if receipt["revision"] != 1
        || snapshot["revision"] != 1
        || receipt["fingerprint"] != expected
        || snapshot["fingerprint"] != expected
        || snapshot["document"] != text
    {
        return Err("Service result differs from local replay".into());
    }
    Ok(sent + read)
}

pub fn measure(binary: &Path, dir: &Path, round: usize, expected: &str) -> Fallible<Sample> {
    let (_server, addr, token) = server(binary, dir)?;
    let token = token.as_str();
    let mut row = Sample::new("sync", round);
    let bytes = row.time(|| {
        thread::scope(|scope| {
            let requests: Vec<_> = (0..4)
                .map(|id| scope.spawn(move || session(addr, token, id, expected)))
                .collect();
            requests
                .into_iter()
                .map(|r| r.join().map_err(|_| "Client terminated")?)
                .sum::<Fallible<u64>>()
        })
    })?;
    row.state = expected.to_owned();
    row.bytes = Some(bytes);
    Ok(row)
}
