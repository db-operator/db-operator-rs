mod controllers;
use api::api::v1beta1::dbinstance::DbInstance;
use clap::Parser;
use kube::api::ListParams;
use kube::runtime::Controller;
use kube::runtime::watcher::Config;
use kube::{Api, Client};
use tokio::{sync::RwLock, time::Duration};
use self::controllers::dbinstance::DbInstanceReconciler;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, default_value_t = 60000)]
    /// The address the metric endpoint binds to.
    metrics_port: u16,
    #[arg(long, default_value_t = 8081)]
    /// The address the probe endpoint binds to.
    health_probe_port: u16,
    #[arg(long, default_value_t = true)]
    /// Enabling this will ensure there is only one active controller manager.
    // DB Operator feature flags
    #[arg(long, default_value_t = false)]
    /// If enabled, DB Operator will run full reconciliation only
    /// when changes are detected
    is_change_check_nabled: bool,
}


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    //
    // Initiatilize Kubernetes controller state
    //
    let client = Client::try_default().await.expect("failed to create kube Client");
    let dbinstances = Api::<DbInstance>::all(client.clone());
    if let Err(e) = dbinstances.list(&ListParams::default().limit(1)).await {
        std::process::exit(1);
    }
    let dbinstance_controller = DbInstanceReconciler{};
    dbinstance_controller.reconcile();
    Controller::new(dbinstances, Config::default().any_semantic())
        .shutdown_on_signal()
        .run(dbinstance_controller.reconcile, dbinstance_controller.error_policy, state.to_context(client).await)
        .filter_map(|x| async move { std::result::Result::ok(x) })
        .for_each(|_| futures::future::ready(()))
        .await;
    let state = State::default();
    let controller = controller::run(state.clone());

    // Start web server
    let server = HttpServer::new(move || {
        App::new()
            .app_data(Data::new(state.clone()))
            .app_data(Data::new(reload_handle.clone()))
            .wrap(middleware::Logger::default().exclude("/health"))
            .service(index)
            .service(health)
            .service(metrics)
            .service(log_level)
    })
    .bind("0.0.0.0:8080")?
    .shutdown_timeout(5);

    // Both runtimes implements graceful shutdown, so poll until both are done
    tokio::join!(controller, server.run()).1?;
    Ok(())
}
