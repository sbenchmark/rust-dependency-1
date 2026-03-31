pub fn get_version() -> String {
    "1.1.0".to_string()
}

pub fn get_name() -> String {
    "rust-dependency-1".to_string()
}

#[unsafe(no_mangle)]
pub extern "C" fn print_full_name() {
    println!("{}:{}", get_name(), get_version());
}