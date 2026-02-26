use std::collections::HashMap;

use k8s_openapi::serde::{Deserialize, Serialize};
use schemars::JsonSchema;

#[derive(Deserialize, Serialize, Clone, Debug, JsonSchema)]
pub struct NamespacedName {
    #[serde(rename = "Namespace")]
    pub namespace: String,
    #[serde(rename = "Name")]
    pub name: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, JsonSchema)]
pub struct Credentials {
    templates: Option<Vec<Template>>,
    /// Metadata defines additional metadata that should be applied to
    /// k8s resources created from credentials configuration.
    /// For Database and DbUser, this metadata is applied to the Secret
    /// that stores generated credentials.
    metadata: Option<CredentialsMetadata>,
}

#[derive(Deserialize, Serialize, Clone, Debug, JsonSchema)]
pub struct Template {
    name: String,
    template: String,
    secret: bool,
}

#[derive(Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[serde(rename_all = "camelCase")]
/// At the moment, this is used for Secret resources created for Database
/// and DbUser credentials.
pub struct CredentialsMetadata {
    /// ExtraLabels will be merged into the labels of the Secret created
    /// for the credentials. Existing labels are preserved, and keys from
    /// this map will overwrite labels with the same key on the Secret.
    extra_labels: Option<HashMap<String, String>>,
    /// ExtraAnnotations will be merged into the annotations of the Secret
    /// created for the credentials. Existing annotations are preserved, and
    /// keys from this map will overwrite annotations with the same key on
    /// the Secret.
    extra_annotations: Option<HashMap<String, String>>,
}

#[derive(Deserialize, Serialize, Clone, Debug, JsonSchema)]
pub enum AccessType {
    #[serde(rename = "readOnly")]
    ReadOnly,
    #[serde(rename = "readWrite")]
    ReadWrite,
}
