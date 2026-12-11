use std::collections::HashMap;
use std::{cmp::Ordering, error::Error};

const COLOR_CYCLE: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];
const COLOR_COUNT: usize = COLOR_CYCLE.len();

fn get_color_index(char: char) -> Result<usize, std::io::Error> {
    let mut waypoints: std::str::Chars<'_> = "roygbv".chars();

    waypoints.position(|c| c == char).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("unknown color: {char}"),
        )
    })
}

pub(crate) fn run_ex_2_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let instructions = lines[0].chars();
    let mut current_index = 0;
    let mut output = 0;

    for color in instructions {
        let index = get_color_index(color)?;

        match index.cmp(&current_index) {
            Ordering::Less => output += COLOR_COUNT - (current_index - index),
            Ordering::Greater => output += index - current_index,
            Ordering::Equal => output += COLOR_COUNT,
        }
        current_index = index;
    }

    Ok(output.to_string())
}

pub(crate) fn run_ex_2_2(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let priority = "rvbgyo".chars();
    let instructions_occurences = lines[0]
            .chars()
            .fold(HashMap::<char, usize>::new(), |mut hashmap, key| {
                *hashmap.entry(key).or_default() += 1;
                hashmap
            });
    let mut output: usize = 1;
    let mut remainer = 0;

    for char in priority {
        let occurences = instructions_occurences
            .get(&char)
            .copied()
            .unwrap_or_default();
        if occurences == 0 {
            remainer += 1;
            continue;
        }
        output += occurences * COLOR_COUNT - (remainer + 1);
        remainer = 0;
    }
    Ok(output.to_string())
}
