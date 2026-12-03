use std::fs;

pub fn remove_temp(path: &str) {
    let _ = fs::remove_file(path);
}
