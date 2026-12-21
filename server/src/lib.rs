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
use proto::sitterlight::sync::v1::*;

struct VaultServer {
    auth: auth::Credentials,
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
        let owner = self.auth.owner(ctx)?;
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
pub fn app(path: &Path, credentials: &str, _origin: &str) -> Result<axum::Router, String> {
    let auth = auth::Credentials::parse(credentials)?;
    let db = store::open(path).map_err(|e| e.to_string())?;
    let service = VaultServer {
        auth,
        connection: Arc::new(Mutex::new(db)),
    };
    let rpc = connectrpc::Router::new()
        .add_service(Arc::new(service))
        .into_axum_service();
    Ok(axum::Router::new().fallback_service(rpc))
}
