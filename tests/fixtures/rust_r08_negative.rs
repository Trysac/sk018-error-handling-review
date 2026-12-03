#[derive(Debug)]
pub enum LibError {
    Invalid,
}

pub fn f() -> Result<(), LibError> {
    Ok(())
}
