//! Konfiguration ausschließlich über Umgebungsvariablen; keine API-Schlüssel
//! in EXE/WASM. SQLite bekommt auf Synology ein eigenes persistentes Volume.
use bombdamoon_server::{Database, router};
use std::{env, path::PathBuf};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    if env::args().any(|arg| arg == "--health-check") {
        return health_check(&bind);
    }
    let public = PathBuf::from(env::var("PUBLIC_DIR").unwrap_or_else(|_| "public".into()));
    let database = PathBuf::from(
        env::var("DATABASE_PATH").unwrap_or_else(|_| "data/leaderboard.sqlite3".into()),
    );
    if let Some(parent) = database.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let db = Database::open(database)?;
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    eprintln!("Bomb da moon Server: http://{bind}");
    axum::serve(listener, router(db, public))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}
async fn shutdown() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM registrieren");
        tokio::select! { _=tokio::signal::ctrl_c()=>{},_=term.recv()=>{} }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// Eigenes Healthcheck-Unterkommando spart curl/wget im schlanken NAS-Image.
fn health_check(bind: &str) -> Result<(), Box<dyn std::error::Error>> {
    use std::{
        io::{Read, Write},
        net::{SocketAddr, TcpStream},
        time::Duration,
    };
    let address: SocketAddr = bind.parse()?;
    let mut stream = TcpStream::connect_timeout(
        &SocketAddr::from(([127, 0, 0, 1], address.port())),
        Duration::from_secs(2),
    )?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    if !response.starts_with("HTTP/1.1 200") {
        return Err("Server nicht bereit".into());
    }
    Ok(())
}
