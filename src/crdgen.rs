use api::v1beta1::dbinstance::DbInstance;
use kube::CustomResourceExt;
fn main() {
    println!("{}", serde_yaml::to_string(&DbInstance::crd()).unwrap());
}
