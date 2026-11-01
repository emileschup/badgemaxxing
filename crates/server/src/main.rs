use std::{env, net::SocketAddr, path::Path};

use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8787);
    let static_dir = env::var("STATIC_DIR").unwrap_or_else(|_| "dist".into());
    // where links in /llms.txt and the .json form of badges point
    let public_url = env::var("PUBLIC_URL")
        .ok()
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| badgemaxxing_server::DEFAULT_PUBLIC_URL.into());

    if !Path::new(&static_dir).is_dir() {
        eprintln!(
            "warning: STATIC_DIR '{static_dir}' not found; live badges still work, but the gallery won't be served. Run `cargo xtask web` first."
        );
    }

    let addr: SocketAddr = format!("{host}:{port}").parse().unwrap_or_else(|_| {
        eprintln!("error: invalid HOST/PORT: {host}:{port}");
        std::process::exit(2);
    });
    let listener = TcpListener::bind(addr).await.unwrap_or_else(|err| {
        eprintln!("error: cannot bind {addr}: {err}");
        std::process::exit(1);
    });
    println!("badgemaxxing listening on http://{addr} (static: {static_dir})");

    axum::serve(
        listener,
        badgemaxxing_server::app_with_url(&static_dir, &public_url),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("server error");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
