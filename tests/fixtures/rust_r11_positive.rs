#[derive(Debug)]
pub enum AppError {
    ParseFailed,
}

pub fn parse_num(input: &str) -> Result<i32, AppError> {
    input.parse::<i32>().map_err(|_| AppError::ParseFailed)
}
