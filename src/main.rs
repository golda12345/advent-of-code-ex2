use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn first(file_path: &str) -> Result<(), Box<dyn Error>> {
    let color_to_num = HashMap::from([("blue", 14), ("green", 13), ("red", 12)]);

    let reader = BufReader::new(File::open(file_path)?);
    let mut result = 0;

    for l in reader.lines() {
        let line = l?;
        let Some((game, throws)) = line.split_once(": ") else {
            return Err("invalid data".into());
        };

        let game_num = game.split(" ").last().unwrap().parse::<u32>()?;

        let vec_throw: Vec<&str> = throws.split("; ").collect();
        let mut valid = true;
        for t in vec_throw.iter() {
            for g in t.split(", ").collect::<Vec<&str>>().iter() {
                let (num, colors) = g.split_once(" ").unwrap();
                valid = valid && color_to_num[colors] >= num.parse::<u32>().unwrap();
            }
        }

        if valid {
            result += game_num;
        }
    }

    println!("result is {}", result);

    Ok(())
}

fn second(file_path: &str) -> Result<(), Box<dyn Error>> {
    let reader = BufReader::new(File::open(file_path)?);
    let mut result = 0;

    for l in reader.lines() {
        let line = l?;
        let Some((_, throws)) = line.split_once(": ") else {
            return Err("invalid data".into());
        };

        let vec_throw: Vec<&str> = throws.split("; ").collect();
        let mut minimum_colors = HashMap::from([("red", 0), ("blue", 0), ("green", 0)]);

        for t in vec_throw.iter() {
            for g in t.split(", ").collect::<Vec<&str>>().iter() {
                let (num, colors) = g.split_once(" ").unwrap();
                let mut n = num.parse::<i32>().unwrap();
                minimum_colors
                    .entry(colors)
                    .and_modify(|v| *v = *v.max(&mut n));
            }
        }

        result += minimum_colors.values().fold(1, |v, x| v * x);
    }

    println!("result is {}", result);

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    first("input.txt")?;
    second("input.txt")
}
