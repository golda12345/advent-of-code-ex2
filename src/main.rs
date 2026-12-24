use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
enum DataError {
    #[error("parsed data is invalid")]
    InvalidData,
    #[error("cant read the file")]
    Io(#[from] std::io::Error),
    #[error("parse error")]
    ParseInt(#[from] ParseIntError),
}

fn first(file_path: &str) -> Result<(), DataError> {
    let color_to_num = HashMap::from([("blue", 14), ("green", 13), ("red", 12)]);

    let reader = BufReader::new(File::open(file_path)?);
    let mut result = 0;

    for l in reader.lines() {
        let line = l?;
        let Some((game, one_game_throws_str)) = line.split_once(": ") else {
            return Err(DataError::InvalidData);
        };

        let game_num = game
            .split(" ")
            .last()
            .ok_or(DataError::InvalidData)?
            .parse::<u32>()?;

        let one_game_throws: Vec<&str> = one_game_throws_str.split("; ").collect();
        let mut valid_game = true;
        for current_throw in one_game_throws.iter() {
            for color_and_num in current_throw.split(", ").collect::<Vec<&str>>().iter() {
                let Some((num, color)) = color_and_num.split_once(" ") else {
                    return Err(DataError::InvalidData);
                };
                valid_game = valid_game && color_to_num[color] >= num.parse::<u32>()?;
            }
        }

        if valid_game {
            result += game_num;
        }
    }

    println!("result is {}", result);

    Ok(())
}

fn second(file_path: &str) -> Result<(), DataError> {
    let reader = BufReader::new(File::open(file_path)?);
    let mut result = 0;

    for l in reader.lines() {
        let line = l?;
        let Some((_, one_game_throws_str)) = line.split_once(": ") else {
            return Err(DataError::InvalidData);
        };

        let one_game_throws: Vec<&str> = one_game_throws_str.split("; ").collect();
        let mut minimum_colors = HashMap::from([("red", 0), ("blue", 0), ("green", 0)]);

        for current_throw in one_game_throws.iter() {
            for color_and_num in current_throw.split(", ").collect::<Vec<&str>>() {
                let Some((num, color)) = color_and_num.split_once(" ") else {
                    return Err(DataError::InvalidData);
                };

                let mut parsed_num = num.parse::<u32>()?;
                minimum_colors
                    .entry(color)
                    .and_modify(|v| *v = *v.max(&mut parsed_num));
            }
        }

        result += minimum_colors.values().product::<u32>();
    }

    println!("result is {}", result);

    Ok(())
}

fn main() -> anyhow::Result<()> {
    first("input.txt")?;
    second("input.txt")?;

    Ok(())
}
