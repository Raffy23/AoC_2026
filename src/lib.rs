use std::fs::read_to_string;
use std::io::Result;

mod days;
pub use days::*;

pub const INPUT_FOLDER: &'static str = "./input";

pub fn read_input(day: u8) -> Result<String> {
    read_to_string(format!("{}/day{:0>2}.txt", INPUT_FOLDER, day))
}
