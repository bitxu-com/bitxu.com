use bitxu_paird::VirtualBleBroker;
use std::env;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let mode = env::var("BITXU_PAIR_MODE").unwrap_or_else(|_| "broker".into());
    if mode != "broker" {
        tracing::warn!(%mode, "Només el mode 'broker' està actiu a l'entorn local; arrencant broker igualment");
    }

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8095);
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("No s'ha pogut obrir el port del broker VirtualBLE");
    tracing::info!("bitxu-paird VirtualBLE broker escoltant a {addr}");
    axum::serve(listener, VirtualBleBroker::default().router())
        .await
        .expect("Error servint VirtualBLE broker");
}
