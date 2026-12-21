use std::process::Command;
fn command() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_sitterlight-server"));
    cmd.env_clear();
    if let Some(path) = std::env::var_os("LLVM_PROFILE_FILE") {
        cmd.env("LLVM_PROFILE_FILE", path);
    }
    cmd
}
#[test]
fn token_generation_does_not_require_a_database() {
    let run = || {
        String::from_utf8(command().arg("--new-token").output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_owned()
    };
    let a = run();
    let b = run();
    assert_eq!(a.len(), 64);
    assert!(a.bytes().all(|v| v.is_ascii_hexdigit()));
    assert_ne!(a, b);
}
#[test]
fn invalid_configuration_never_starts_a_public_service() {
    assert!(command().arg("--help").status().unwrap().success());
    assert!(
        !command()
            .arg("--unknown")
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(!command().output().unwrap().status.success());
    assert!(
        !command()
            .env("SITTERLIGHT_LISTEN", "not-a-socket")
            .output()
            .unwrap()
            .status
            .success()
    );
    let weak = command()
        .env("SITTERLIGHT_CREDENTIALS", "alice:secret")
        .output()
        .unwrap();
    assert!(!weak.status.success());
    let public = command()
        .env("SITTERLIGHT_LISTEN", "0.0.0.0:8010")
        .env(
            "SITTERLIGHT_CREDENTIALS",
            format!("alice:{}", "1".repeat(64)),
        )
        .output()
        .unwrap();
    assert!(!public.status.success());
    assert!(String::from_utf8_lossy(&public.stderr).contains("loopback"));
}

#[tokio::test]
async fn binary_binds_a_loopback_listener() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    let dir = tempfile::tempdir().unwrap();
    let mut child = command()
        .env("SITTERLIGHT_LISTEN", "127.0.0.1:0")
        .env(
            "SITTERLIGHT_CREDENTIALS",
            format!("test:{}", "a".repeat(64)),
        )
        .env("SITTERLIGHT_DB", dir.path().join("vault.db"))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let url = format!("{}/healthz", line.split_whitespace().last().unwrap());
    let response = reqwest::Client::builder()
        .no_proxy()
        .build()
        .unwrap()
        .get(&url)
        .send()
        .await;
    #[cfg(unix)]
    {
        let stopped = Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .unwrap();
        assert!(stopped.success());
        assert!(child.wait().unwrap().success());
    }
    #[cfg(not(unix))]
    {
        child.kill().unwrap();
        child.wait().unwrap();
    }
    assert_eq!(response.unwrap().text().await.unwrap(), "ok");
}
