use std::collections::HashMap;
use std::{cmp::Ordering, error::Error};

fn get_distance(char: char) -> usize {
    let mut waypoints = "roygbv".chars();

    waypoints.position(|c| c == char).unwrap()
}

pub(crate) fn run_ex_2_1(lines: &[&str]) -> Result<usize, Box<dyn Error>> {
    let instructions = lines[0].chars();
    let mut cur = 0;
    let mut output = 0;

    for i in instructions {
        let dist = get_distance(i);

        match dist.cmp(&cur) {
            Ordering::Less => output += 6 - (cur - dist),
            Ordering::Greater => output += dist - cur,
            Ordering::Equal => output += 6
        }
        cur = get_distance(i);
    }

    Ok(output)
}

pub(crate) fn run_ex_2_2(lines: &[&str]) -> Result<usize, Box<dyn Error>> {
    let priority = "rvbgyo".chars();
    let instructions_occurences = lines[0].chars()
        .fold(HashMap::<char, usize>::new(), |mut hashmap, key| {
            *hashmap.entry(key).or_default() += 1;
            hashmap
        });
    let mut output: usize = 1;
    let mut remainer = 0;

    for char in priority {
        let occurences = instructions_occurences.get(&char).unwrap_or_else(||{&0});
        if *occurences == 0 {
            remainer += 1;
            continue;
        }
        output += occurences * 6 - (remainer + 1);
        remainer = 0;
    }
    Ok(output)
}