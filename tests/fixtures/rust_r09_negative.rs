use std::fs;
use std::io;

pub fn remove_temp(path: &str) -> io::Result<()> {
    fs::remove_file(path)
}
