use std::num::ParseIntError;

#[derive(Debug)]
pub enum AppError {
    ParseFailed(ParseIntError),
}

pub fn parse_num(input: &str) -> Result<i32, AppError> {
    input.parse::<i32>().map_err(AppError::ParseFailed)
}
