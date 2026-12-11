use std::collections::HashSet;
use std::error::Error;

const UNKNOWN_COLOR_CODE: char = '?';

fn is_char_jump_valid(line: &str, char: char, step: usize) -> bool {
    let characters = line.chars().collect::<Vec<_>>();
    let mut index = characters
        .iter()
        .position(|&current| current == char)
        .unwrap_or(characters.len());

    while index < characters.len() {
        let cur_char = characters[index];
        if cur_char != UNKNOWN_COLOR_CODE && cur_char != char {
            return false;
        }
        index += step;
    }
    return true;
}

fn get_min_pattern_size(line: &str) -> usize {
    let uniq_chars = line
        .chars()
        .filter(|&char| char != UNKNOWN_COLOR_CODE)
        .collect::<HashSet<_>>();
    let mut output = uniq_chars.len();
    let mut is_invalid = true;

    if uniq_chars.is_empty() {
        return 1;
    }
    while is_invalid {
        is_invalid = false;
        for (index, char) in line.char_indices() {
            if char != UNKNOWN_COLOR_CODE && !is_char_jump_valid(&line[index..], char, output) {
                output += 1;
                is_invalid = true;
                break;
            }
        }
    }
    return output;
}

pub(crate) fn run_ex_4_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = lines
        .iter()
        .fold(0, |acc, cur| acc + get_min_pattern_size(cur));

    Ok(output.to_string())
}

pub(crate) fn run_ex_4_2(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    Ok(get_min_pattern_size(&lines.join("")).to_string())
}
