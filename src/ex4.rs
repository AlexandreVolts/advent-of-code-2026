use std::collections::HashSet;
use std::error::Error;

const UNKNOWN_COLOR_CODE: u8 = b'?';

fn is_char_jump_valid(line: &str, char: char, step: usize) -> bool {
    let line_as_bytes = line.as_bytes();
    let mut index = line.find(char).unwrap_or(usize::MAX);

    while index < line.len() {
        let cur_char = line_as_bytes[index];
        if cur_char != UNKNOWN_COLOR_CODE && cur_char != char as u8 {
            return false;
        }
        index += step;
    }
    return true;
}

fn get_min_pattern_size(line: &str) -> usize {
    let is_unknown_in_line = line.as_bytes().contains(&UNKNOWN_COLOR_CODE);
    let mut uniq_chars = line.chars().collect::<HashSet<_>>();
    let nb_uniq_chars = uniq_chars.len() - if is_unknown_in_line {1} else {0};
    let mut output = nb_uniq_chars;
    let mut is_invalid = true;

    uniq_chars.remove(&'?');

    if uniq_chars.iter().len() == 0 {
        return 1;
    }
    while is_invalid {
        is_invalid = false;
        for (index, char) in line.char_indices() {
            if char != UNKNOWN_COLOR_CODE as char && !is_char_jump_valid(&line[index..], char, output) {
                output += 1;
                is_invalid = true;
                break;
            }
        }
    }
    return output;
}

pub(crate) fn run_ex_4_1(lines: &[&str]) -> Result<usize, Box<dyn Error>> {
    let output = lines.iter().fold(0, |acc, cur|{acc + get_min_pattern_size(cur)});
    
    Ok(output)
}

pub(crate) fn run_ex_4_2(lines: &[&str]) -> Result<usize, Box<dyn Error>> {    
    Ok(get_min_pattern_size(&lines.join(""))) 
}