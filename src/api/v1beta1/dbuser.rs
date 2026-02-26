use k8s_openapi::serde::{Deserialize, Serialize};
use kube::CustomResource;
use kube::{self};
use schemars::JsonSchema;

use super::common::{AccessType, Credentials};

fn default_true() -> bool {
    true
}

#[derive(CustomResource, Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[kube(
    kind = "DbUser",
    group = "kinda.rocks",
    version = "v1beta1",
    shortname = "dbu",
    doc = "test",
    status = "DbUserStatus",
    namespaced
)]
pub struct DbUserSpec {
    /// A name of the Database CR, to which this user should be assigned.
    /// Must be in the same namespace
    database_ref: String,
    access_type: AccessType,
    secret_name: String,
    /// A list of additional roles that should be added to the user
    /// Must be allowed on the instance level
    extra_privileges: Option<Vec<String>>,
    credentials: Option<Credentials>,
    #[serde(default = "default_true")]
    // Should the user be granted to the admin user
    // For example, it should be set to true on Azure instance,
    // because the admin given by them is not a super user,
    // but should be set to false on AWS, when rds_iam extra
    // privilege is added
    // Only applies to Postgres, doesn't have any effect on Mysql
    // TODO: Default should be false, but not to introduce breaking
    //       changes it's now set to true. It should be changed in
    //       in the next API version
    //
    grant_to_admin: bool,
    /// If specified, DB Operator will try to use an existing user to assign permissions
    /// User will not be removed, when a database is removed, but the permissions added by the
    /// operator will be cleaned up.
    existing_user: Option<String>,
}

/// The status object of `DbInstance`
#[derive(Deserialize, Serialize, Clone, Default, Debug, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DbUserStatus {
    #[serde(default)]
    status: bool,
    database_name: Option<String>,
    #[serde(default)]
    created: bool,
    /// A version of the operator during the last full reconciliation
    operator_version: Option<String>,
}
