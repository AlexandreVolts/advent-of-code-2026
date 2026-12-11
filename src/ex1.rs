use std::collections::HashMap;
use std::error::Error;

type NumberOccurrence = (String, i32);

fn convert_to_occurences_map(lines: &[&str]) -> Vec<NumberOccurrence> {
    lines
        .iter()
        .fold(HashMap::<String, i32>::new(), |mut hashmap, key| {
            *hashmap.entry(String::from(*key)).or_default() += 1;
            hashmap
        })
        .into_iter()
        .collect::<Vec<NumberOccurrence>>()
}

fn multiply_numbers_from_occurence_map(
    lines: &[NumberOccurrence],
) -> Result<usize, Box<dyn Error>> {
    let numbers = lines[0..3]
        .iter()
        .map(|(key, _value)| key.trim().parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;

    Ok(numbers.into_iter().product())
}

pub(crate) fn run_ex_1_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let mut entries = convert_to_occurences_map(lines);

    entries.sort_by(|(_keya, a), (_keyb, b)| b.cmp(a));
    Ok(multiply_numbers_from_occurence_map(&entries)?.to_string())
}

pub(crate) fn run_ex_1_2(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let mut entries = convert_to_occurences_map(lines);

    entries.sort_by(|(_keya, a), (_keyb, b)| a.cmp(b));
    Ok(multiply_numbers_from_occurence_map(&entries)?.to_string())
}
