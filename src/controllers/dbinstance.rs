use api::api::v1beta1::dbinstance::DbInstance;
use futures::StreamExt;
use kube::runtime::Controller;
use kube::runtime::watcher::Config;
use kube::{Api, Client};
use kube::api::ListParams;
use kube::runtime::controller::Action;
use kube::runtime::events::Recorder;
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tracing::*;

#[instrument(skip(ctx, dbin), fields(trace_id))]
pub(crate) async fn reconcile(
    dbin: Arc<DbInstance>,
    ctx: Arc<Context>,
) -> DbInstanceResult<Action> {
    Ok(Action::await_change())
}

pub(crate) fn error_policy(_: Arc<DbInstance>, _: &DbInstanceError, _: Arc<Context>) -> Action {
    Action::requeue(Duration::from_secs(5 * 60))
}

pub async fn run(client: Client, state: State) {
    let dbinstances = Api::<DbInstance>::all(client.clone());
    if let Err(e) = dbinstances.list(&ListParams::default().limit(1)).await {
        std::process::exit(1);
    }
    Controller::new(dbinstances, Config::default().any_semantic())
        .shutdown_on_signal()
        .run(reconcile, error_policy, state.to_context(client).await)
        .filter_map(|x| async move { std::result::Result::ok(x) })
        .for_each(|_| futures::future::ready(()))
        .await;
}
/// State shared between the controller and the web server
#[derive(Clone, Default)]
pub(crate) struct State {}

impl State {
    pub async fn to_context(&self, client: Client) -> Arc<Context> {
        Arc::new(Context {
            client: client.clone(),
            recorder: Recorder::new(client, "dbinstance-controller".into()),
        })
    }
}
// Context for our reconciler
#[derive(Clone)]
pub(crate) struct Context {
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

    #[error("IllegalDbInstance")]
    IllegalDbInstance,
}

pub type DbInstanceResult<T, E = DbInstanceError> = std::result::Result<T, E>;
