use napi_derive::{napi, module_init};

#[module_init]
fn init() {
    println!("Module initialized");
}

#[napi]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
