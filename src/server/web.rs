use std::{net::SocketAddr, sync::Arc};

use axum::Router;
use axum_login::{
    login_required,
    tower_sessions::{ExpiredDeletion, Expiry, SessionManagerLayer},
    AuthManagerLayer, AuthManagerLayerBuilder,
};
use axum_messages::MessagesManagerLayer;
use axum_server::tls_rustls::RustlsConfig;
use sqlx::sqlite::SqlitePool;
use time::Duration;
use tokio::task::JoinHandle;
use tower_http::services::ServeDir;
use tower_sessions::{cookie::Key, service::SignedCookie, session_store};
use tower_sessions_sqlx_store::SqliteStore;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::server::{
    auth,
    config::{ensure_db_exists, Config},
    early_exit, protected,
    users::Backend,
    Arguments,
};

pub static UPLOAD_DIR: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub mod server_builder {
    use super::*;

    /// Build the server. Doesn't run it.
    ///
    /// Parse the command line arguments and leave eary if necessary,
    /// Read and parse the config file for database_url, port, tls cert and tls key,
    /// creates and migrate the database,
    /// setup the tracing subscriber for logging,
    /// Creates the database pool for sharing between threads,
    /// Creates the session deletion task,
    /// Creates and migrate the session store,
    /// Creates the session layer for https
    /// Creates a backend for authentification
    /// Creates the web application itself
    /// Creates the tls configuration
    /// Binds an address [0.0.0.0] with port from configuration
    /// Returns a server, ready to serve the routes.
    #[tokio::main]
    pub async fn build() -> Server {
        setup_tracing_subscriber();
        let args = parse_args_and_leave_early();
        let server_config = Config::from_file(args).expect("Couldn't read the config file.");
        tracing::info!(
            "Starting qnote server on port {port}",
            port = server_config.port
        );
        let pool = setup_sql_pool(&server_config.database_url).await;
        let session_store = setup_session_store(pool.clone()).await;
        let deletion_task = setup_deletion_task(session_store.clone());
        let session_layer = setup_session_layer(session_store);
        let shared_pool = Arc::new(pool);
        let auth_layer = setup_auth_layer(shared_pool.clone(), session_layer);
        let app = setup_app(shared_pool, auth_layer);
        let tls_config = setup_tls_config(&server_config).await;
        let addr = SocketAddr::from(([0, 0, 0, 0], server_config.port));
        UPLOAD_DIR
            .set(server_config.upload_url)
            .expect("UPLOAD_DIR shouldn't be set");
        Server {
            deletion_task,
            app,
            tls_config,
            addr,
        }
    }

    fn parse_args_and_leave_early() -> Arguments {
        let args = Arguments::parse();
        early_exit(&args);
        args
    }

    fn setup_tracing_subscriber() {
        tracing_subscriber::registry()
            .with(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
            )
            .with(tracing_subscriber::fmt::layer())
            .init();
    }

    async fn setup_sql_pool(database_url: &str) -> SqlitePool {
        ensure_db_exists(database_url);
        let pool = SqlitePool::connect(database_url)
            .await
            .unwrap_or_else(|error| {
                panic!("sqlx coudln't open {ddb}: {error:?}", ddb = database_url)
            });
        migrate_database(&pool, database_url).await;
        pool
    }

    async fn migrate_database(pool: &SqlitePool, database_url: &str) {
        sqlx::migrate!("./migrations")
            .run(pool)
            .await
            .unwrap_or_else(|error| {
                panic!("sqlx coudln't migrate {ddb}: {error:?}", ddb = database_url)
            });
    }

    fn setup_deletion_task(
        session_store: SqliteStore,
    ) -> tokio::task::JoinHandle<Result<(), tower_sessions::session_store::Error>> {
        tokio::task::spawn(
            session_store
                .clone()
                .continuously_delete_expired(tokio::time::Duration::from_secs(60)),
        )
    }

    async fn migrate_sessions(session_store: &SqliteStore) {
        session_store
            .migrate()
            .await
            .expect("Couldn't migrate session");
    }

    async fn setup_session_store(pool: SqlitePool) -> SqliteStore {
        let session_store = SqliteStore::new(pool);
        migrate_sessions(&session_store).await;
        session_store
    }

    fn setup_session_layer(
        session_store: SqliteStore,
    ) -> SessionManagerLayer<SqliteStore, SignedCookie> {
        SessionManagerLayer::new(session_store)
            .with_secure(false)
            .with_expiry(Expiry::OnInactivity(Duration::days(1)))
            .with_signed(Key::generate())
    }

    fn setup_auth_layer(
        shared_pool: Arc<SqlitePool>,
        session_layer: SessionManagerLayer<SqliteStore, SignedCookie>,
    ) -> AuthManagerLayer<Backend, SqliteStore, SignedCookie> {
        let backend = Backend::new(shared_pool.clone());
        AuthManagerLayerBuilder::new(backend, session_layer).build()
    }

    fn setup_app(
        shared_pool: Arc<SqlitePool>,
        auth_layer: AuthManagerLayer<Backend, SqliteStore, SignedCookie>,
    ) -> Router {
        protected::router(shared_pool)
            .route_layer(login_required!(Backend, login_url = "/login"))
            .merge(auth::router())
            .layer(MessagesManagerLayer)
            .layer(auth_layer)
            .nest_service("/static", ServeDir::new("static"))
    }

    async fn setup_tls_config(server_config: &Config) -> RustlsConfig {
        RustlsConfig::from_pem_file(&server_config.cert_path, &server_config.key_path)
            .await
            .expect("Couldn't build TLS configuration from cert & key")
    }
}

pub struct Server {
    deletion_task: JoinHandle<Result<(), session_store::Error>>,
    app: Router,
    tls_config: RustlsConfig,
    addr: SocketAddr,
}

impl Server {
    #[tokio::main]
    pub async fn serve(self) {
        axum_server::bind_rustls(self.addr, self.tls_config)
            .serve(self.app.into_make_service())
            .await
            .expect("Error running the server");

        tracing::info!("shuting down");
        self.deletion_task.await.unwrap().unwrap();
    }
}
