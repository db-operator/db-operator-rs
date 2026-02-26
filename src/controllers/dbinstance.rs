use api::api::v1beta1::dbinstance::DbInstance;
use kube::runtime::events::Recorder;
use kube::Client;
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tracing::*;
use kube::runtime::controller::Action;

pub(crate) struct DbInstanceReconciler {}
impl DbInstanceReconciler {
    #[instrument(skip(ctx, dbin), fields(trace_id))]
    pub(crate) async fn reconcile(dbin: Arc<DbInstance>, ctx: Arc<Context>) -> DbInstanceResult<Action> {
        println!("YOYO,YOYO");
        Ok(Action::await_change())
    }

    pub(crate) fn error_policy(_: Arc<DbInstanceReconciler>, _: &DbInstanceError, _: Arc<Context>) -> Action {
        Action::requeue(Duration::from_secs(5 * 60))
    }
}

// Context for our reconciler
#[derive(Clone)]
pub struct Context {
    /// Kubernetes client
    pub client: Client,
    /// Event recorder
    pub recorder: Recorder,
}

#[derive(Error, Debug)]
pub enum DbInstanceError {
    #[error("SerializationError: {0}")]
    SerializationError(#[source] serde_json::Error),

    #[error("Kube Error: {0}")]
    KubeError(#[source] kube::Error),

    #[error("Finalizer Error: {0}")]
    // NB: awkward type because finalizer::Error embeds the reconciler error (which is this)
    // so boxing this error to break cycles
    FinalizerError(#[source] Box<kube::runtime::finalizer::Error<DbInstanceError>>),

    #[error("IllegalDocument")]
    IllegalDocument,
}

pub type DbInstanceResult<T, E = DbInstanceError> = std::result::Result<T, E>;

