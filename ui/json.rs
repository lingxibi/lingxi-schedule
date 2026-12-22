use::std::fs;
use app_error::{AppError};


pub fn read_val() -> Result<String, AppError> {
    fs::read_to_string("src/json/valorant.json")
}