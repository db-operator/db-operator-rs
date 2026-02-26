mod controllers;
use std::sync::Arc;

use self::controllers::dbinstance::{State, error_policy, reconcile, run};
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get, middleware};
use actix_web::web::Data;
use api::api::v1beta1::dbinstance::DbInstance;
use clap::Parser;
use futures::StreamExt;
use kube::api::ListParams;
use kube::runtime::Controller;
use kube::runtime::events::{Recorder, Reporter};
use kube::runtime::watcher::Config;
use kube::{Api, Client};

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

#[get("/health")]
async fn health(_: HttpRequest) -> impl Responder {
    HttpResponse::Ok().json("healthy")
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    //
    // Initiatilize Kubernetes controller state
    //
    let state = State::default();
    let client = Client::try_default()
        .await
        .expect("failed to create kube Client");
    let dbin_controller = run(client, state);
    // Start web server
    let server = HttpServer::new(move || {
        App::new()
            .wrap(middleware::Logger::default().exclude("/health"))
            .service(health)
    })
    .bind("0.0.0.0:8080")?
    .shutdown_timeout(5);

    // Both runtimes implements graceful shutdown, so poll until both are done
    tokio::join!(dbin_controller, server.run()).1?;
    Ok(())
}
