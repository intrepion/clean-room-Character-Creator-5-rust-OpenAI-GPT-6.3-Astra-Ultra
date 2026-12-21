//! Sitterlight project synchronization, mounted as Connect RPCs behind an Axum router.
use connectrpc::{ConnectError, RequestContext, Response, ServiceRequest, ServiceResult};
use rusqlite::Connection;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
mod store;
use store::internal;
mod auth;
pub mod proto {
    connectrpc::include_generated!();
}

use axum::http::{HeaderName, HeaderValue, Method, StatusCode, Uri, header};
use proto::sitterlight::sync::v1::*;
use std::time::Duration;
use tower_http::{cors::CorsLayer, limit::RequestBodyLimitLayer, timeout::TimeoutLayer};

const MAX_BODY: usize = 4 * 1024 * 1024;

struct VaultServer {
    auth: auth::Credentials,
    limits: auth::Limits,
    connection: Arc<Mutex<Connection>>,
}

impl VaultServer {
    async fn with_db<T: Send + 'static>(
        &self,
        op: impl FnOnce(&mut Connection) -> Result<T, ConnectError> + Send + 'static,
    ) -> ServiceResult<T> {
        let db = self.connection.clone();
        let result = tokio::task::spawn_blocking(move || {
            let mut conn = db.lock().map_err(internal)?;
            op(&mut conn)
        })
        .await
        .map_err(internal)??;
        Response::ok(result)
    }
}
impl VaultServer {
    fn authorize(&self, ctx: &RequestContext, id: &str) -> Result<String, ConnectError> {
        let authenticated = self.auth.owner(ctx);
        self.limits.admit(authenticated.as_deref().unwrap_or(""))?;
        let owner = authenticated?;
        if !auth::valid_key(id) {
            return Err(ConnectError::invalid_argument("Invalid project ID"));
        }
        Ok(owner)
    }
}

impl Vault for VaultServer {
    async fn publish<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, PublishRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<Revision> + Send + use<'a>> {
        let owner = self.authorize(&ctx, request.project_id)?;
        let data = request.to_owned_message();
        self.with_db(move |db| store::publish(db, owner, data))
            .await
    }
    async fn read<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, ReadRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<Snapshot> + Send + use<'a>> {
        let owner = self.authorize(&ctx, request.project_id)?;
        let data = request.to_owned_message();
        self.with_db(move |db| store::read(db, owner, data)).await
    }
    async fn history<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, HistoryRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<HistoryPage> + Send + use<'a>> {
        let owner = self.authorize(&ctx, request.project_id)?;
        let data = request.to_owned_message();
        self.with_db(move |db| store::history(db, owner, data))
            .await
    }
}
pub fn app(path: &Path, credentials: &str, origin: &str) -> Result<axum::Router, String> {
    let auth = auth::Credentials::parse(credentials)?;
    let uri: Uri = origin.parse().map_err(|_| "Expected an HTTP origin")?;
    let local = matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if (uri.scheme_str() != Some("https") && !(local && uri.scheme_str() == Some("http")))
        || uri.authority().is_none()
        || uri.path() != "/"
        || uri.query().is_some()
        || origin.contains(['@', '*'])
        || origin.ends_with('/')
    {
        return Err(
            "Provide one HTTPS or local HTTP editor origin without a trailing slash".into(),
        );
    }
    let cors = CorsLayer::new()
        .allow_origin(HeaderValue::from_str(origin).map_err(|_| "Invalid origin")?)
        .allow_methods([Method::POST])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("connect-protocol-version"),
        ]);
    let db = store::open(path).map_err(|e| e.to_string())?;
    let service = VaultServer {
        auth,
        limits: auth::Limits::default(),
        connection: Arc::new(Mutex::new(db)),
    };
    let rpc = connectrpc::Router::new()
        .add_service(Arc::new(service))
        .into_axum_service()
        .with_limits(
            connectrpc::Limits::default()
                .with_max_request_body_size(MAX_BODY)
                .with_max_message_size(MAX_BODY),
        );
    Ok(axum::Router::new()
        .route("/healthz", axum::routing::get(|| async { "ok" }))
        .fallback_service(rpc)
        .layer(RequestBodyLimitLayer::new(MAX_BODY))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(12),
        ))
        .layer(cors))
}
