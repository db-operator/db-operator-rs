use k8s_openapi::serde::{Deserialize, Serialize};
use kube::CustomResource;
use kube::{self};
use schemars::JsonSchema;

use super::common::{AccessType, Credentials};
use super::dbinstance::Engine;

#[derive(CustomResource, Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[kube(
    kind = "Database",
    group = "kinda.rocks",
    version = "v1beta1",
    shortname = "db",
    doc = "test",
    status = "DatabaseStatus",
    namespaced,
    printcolumn = r#"{"name":"Engine","type":"string","description":"Which engine is used by DbInstance","jsonPath":".spec.engine"}"#,
    printcolumn = r#"{"name":"Status","type":"bool","description":"Is the DbInstance ready","jsonPath":".status.status"}"#
)]
pub struct DatabaseSpec {
    /// A name of the secret that will be used by the operator
    /// to get database credentials from.
    /// If doesn't exist, operator will create a new one with
    /// a generated data.
    secret_name: String,
    /// A name of th DbInstance on which this database
    /// should be created.
    instance: String,
    #[serde(default)]
    /// If set to true, operator will not set any finalizers
    /// to the Database resource, and hence the database
    /// and a user will not be removed from the server when
    /// the object is removed from Kubernetes.
    deletion_protected: bool,
    /// Config applicable to postgres databases only.
    postgres: Option<DatabasePostgres>,
    /// If set to true, operator will add ownerReferences to all the resources
    /// that were created during the reconciliation. When database is removed,
    /// all the children objects will be also removed by the gargbage collector.
    cleanup: Option<bool>,
    /// TODO(@allanger): Write a proper comment
    credentials: Option<Credentials>,
    /// Grant access to this database to additional users.
    /// Extra grants must be allowed on the DbInstance level
    extra_grants: Option<Vec<ExtraGrant>>,
    /// If specified, DB Operator will try to use an existing user to assign permissions
    /// User will not be removed, when a database is removed, but the permissions added by the
    /// operator will be cleaned up.
    existing_user: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExtraGrant {
    user: String,
    access_type: AccessType,
}

#[derive(Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DatabasePostgres {
    // Which extensions whould be installed to the database.
    extensions: Option<Vec<String>>,
    // If set to true, operator will try to drop the public
    // schema after the database creation.
    drop_public_schema: Option<bool>,
    // Create additional schemas in the database.
    schemas: Option<Vec<String>>,
    // Create the database from a template.
    template: Option<String>,
}

/// The status object of `DbInstance`
#[derive(Deserialize, Serialize, Clone, Default, Debug, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseStatus {
    #[serde(default)]
    /// Is the database ready
    status: bool,
    /// A name of the database on the server
    database_name: Option<String>,
    /// A username to connect to the database
    username: Option<String>,
    /// An engine that is set on the DbInstance
    engine: Option<Engine>,
    /// A version of the operator during the last full reconciliation
    operator_version: Option<String>,
    /// A list of currently applied extra grants
    extra_grants: Option<Vec<ExtraGrant>>,
}
