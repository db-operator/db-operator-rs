use k8s_openapi::serde::{Deserialize, Serialize};
use kube::CustomResource;
use kube::{self};
use schemars::JsonSchema;
use std::collections::HashMap;

use super::common::NamespacedName;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug)]
pub enum Engine {
    #[serde(rename = "postgres")]
    Postgres,
    #[serde(rename = "mysql")]
    Mysql,
}

// yoyo
#[derive(CustomResource, Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[kube(
    kind = "DbInstance",
    group = "kinda.rocks",
    version = "v1beta1",
    shortname = "dbin",
    doc = "test",
    status = "DbInstanceStatus",
    printcolumn = r#"{"name":"Engine","type":"string","description":"Which engine is used by DbInstance","jsonPath":".spec.engine"}"#,
    printcolumn = r#"{"name":"Status","type":"bool","description":"Is the DbInstance ready","jsonPath":".status.status"}"#
)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSpec {
    // Which database engine is running on the server
    pub engine: Engine,
    pub admin_secret_ref: NamespacedName,
    pub ssl_connection: Option<SslConnection>,
    pub allowed_privileges: Option<Vec<String>>,
    pub allow_extra_grants: Option<bool>,
    #[serde(rename = "instanceVars")]
    pub instance_vars: Option<HashMap<String, String>>,
}

/// The status object of `DbInstance`
#[derive(Deserialize, Serialize, Clone, Default, Debug, JsonSchema)]
pub struct DbInstanceStatus {
    #[serde(default)]
    pub status: bool,
    pub info: HashMap<String, String>,
    pub checksums: HashMap<String, String>,
}

#[derive(Deserialize, Serialize, Clone, Default, Debug, JsonSchema)]
pub struct SslConnection {
    pub enabled: bool,
    #[serde(rename = "skip-verify")]
    pub skip_verify: bool,
}
