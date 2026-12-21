use std::{env, net::SocketAddr, path::PathBuf};

#[tokio::main]
async fn main() -> Result<(), String> {
    if let Some(flag) = env::args().nth(1) {
        match flag.as_str() {
            "--new-token" => {
                let mut bytes = [0u8; 32];
                getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
                for byte in bytes {
                    print!("{byte:02x}")
                }
                println!();
            }
            "--help" => println!(
                "Use --new-token to create a private bearer token. Set SITTERLIGHT_CREDENTIALS to owner:token, SITTERLIGHT_DB to a private SQLite path, SITTERLIGHT_LISTEN to a loopback address and SITTERLIGHT_ORIGIN to the editor origin. See docs/service.md."
            ),
            _ => return Err("Unknown argument. Use --help".into()),
        }
        return Ok(());
    }
    let addr: SocketAddr = env::var("SITTERLIGHT_LISTEN")
        .unwrap_or_else(|_| "127.0.0.1:8787".into())
        .parse()
        .map_err(|_| "Invalid listen address")?;
    if !addr.ip().is_loopback() {
        return Err("Use a loopback address behind an HTTPS gateway".into());
    }
    let credentials = env::var("SITTERLIGHT_CREDENTIALS")
        .map_err(|_| "Set SITTERLIGHT_CREDENTIALS. See --help")?;
    let origin = env::var("SITTERLIGHT_ORIGIN").unwrap_or_else(|_| "http://127.0.0.1:4321".into());
    let path = env::var_os("SITTERLIGHT_DB")
        .map(PathBuf::from)
        .unwrap_or_else(|| "sitterlight.sqlite3".into());
    let app = sitterlight_server::app(&path, &credentials, &origin)?;
    let socket = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| e.to_string())?;
    println!(
        "Sitterlight service listening at http://{}",
        socket.local_addr().map_err(|e| e.to_string())?
    );
    axum::serve(socket, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .map_err(|e| e.to_string())
}
