use std::{net::SocketAddr, sync::Arc};

use axum_login::{
    login_required,
    tower_sessions::{ExpiredDeletion, Expiry, SessionManagerLayer},
    AuthManagerLayerBuilder,
};
use axum_messages::MessagesManagerLayer;
use axum_server::{tls_rustls::RustlsConfig, Handle};
use serde::Deserialize;
use sqlx::sqlite::SqlitePool;
use time::Duration;
use tokio::{signal, task::AbortHandle, time::sleep};
use tower_http::services::ServeDir;
use tower_sessions::cookie::Key;
use tower_sessions_sqlx_store::SqliteStore;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::server::{
    auth,
    config::{ensure_db_exists, Config},
    protected,
    users::Backend,
};

// Define the request payload structure
#[derive(Deserialize, Debug)]
pub struct CreateTextTodo {
    pub title: String,
    pub content: String,
}

// Define the request payload structure
#[derive(Deserialize, Debug)]
pub struct CreateCheckboxesTodo {
    pub title: String,
    pub done: Vec<String>,
    pub todo: Vec<String>,
}

#[tokio::main]
pub async fn serve() {
    let server_config = Config::from_file().expect("Couldn't read the config file.");
    ensure_db_exists(&server_config.database_url);
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
    // Initialize SQLite connection pool
    let pool = SqlitePool::connect(&server_config.database_url)
        .await
        .unwrap_or_else(|error| {
            panic!(
                "sqlx coudln't open {ddb}: {error:?}",
                ddb = server_config.database_url
            )
        });
    let session_store = SqliteStore::new(pool.clone());
    // Migrate tables if necessary
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .unwrap_or_else(|error| {
            panic!(
                "sqlx coudln't migrate {ddb}: {error:?}",
                ddb = server_config.database_url
            )
        });
    let deletion_task = tokio::task::spawn(
        session_store
            .clone()
            .continuously_delete_expired(tokio::time::Duration::from_secs(60)),
    );
    // Wrap pool in an `Arc` for sharing across the app
    let shared_pool = Arc::new(pool.clone());
    // Session layer.
    //
    // This uses `tower-sessions` to establish a layer that will provide the session
    // as a request extension.
    let session_store = SqliteStore::new(pool);
    session_store
        .migrate()
        .await
        .expect("Couldn't migrate session");

    // Generate a cryptographic key to sign the session cookie.
    let key = Key::generate();

    let session_layer = SessionManagerLayer::new(session_store.clone())
        .with_secure(false)
        .with_expiry(Expiry::OnInactivity(Duration::days(1)))
        .with_signed(key);

    // Auth service.
    //
    // This combines the session layer with our backend to establish the auth
    // service which will provide the auth session as a request extension.
    let backend = Backend::new(shared_pool.clone());
    let auth_layer = AuthManagerLayerBuilder::new(backend, session_layer).build();

    // App
    //
    // Creates the app my merging protected & authentification routes with static files.
    // Add layer for messages and authentification.
    let app = protected::router(shared_pool)
        .route_layer(login_required!(Backend, login_url = "/login"))
        .merge(auth::router())
        .layer(MessagesManagerLayer)
        .layer(auth_layer)
        .nest_service("/static", ServeDir::new("static")) // Serve static files
    ;

    // tokio::spawn(shutdown_signal(deletion_task.abort_handle()));
    let tls_config = RustlsConfig::from_pem_file(&server_config.cert_path, &server_config.key_path)
        .await
        .unwrap();
    let addr = SocketAddr::from(([0, 0, 0, 0], server_config.port));
    axum_server::bind_rustls(addr, tls_config)
        .serve(app.into_make_service())
        .await
        .unwrap();

    println!("shuting down");
    deletion_task.await.unwrap().unwrap();
}

async fn graceful_shutdown(handle: Handle) {
    // Wait 10 seconds.
    sleep(std::time::Duration::from_secs(10)).await;

    println!("sending graceful shutdown signal");

    // Signal the server to shutdown using Handle.
    handle.graceful_shutdown(Some(std::time::Duration::from_secs(30)));

    // Print alive connection count every second.
    loop {
        sleep(std::time::Duration::from_secs(1)).await;

        println!("alive connections: {}", handle.connection_count());
    }
}

async fn shutdown_signal(deletion_task_abort_handle: AbortHandle) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => { deletion_task_abort_handle.abort() },
        _ = terminate => { deletion_task_abort_handle.abort() },
    }
}
