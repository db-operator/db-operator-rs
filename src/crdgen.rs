use api::api::v1beta1::database::Database;
use api::api::v1beta1::dbinstance::DbInstance;
use api::api::v1beta1::dbuser::DbUser;
use kube::CustomResourceExt;
fn main() {
    println!(
        "---\n{}",
        serde_yaml::to_string(&DbInstance::crd()).unwrap()
    );
    println!("---\n{}", serde_yaml::to_string(&DbUser::crd()).unwrap());
    println!("---\n{}", serde_yaml::to_string(&Database::crd()).unwrap());
}
