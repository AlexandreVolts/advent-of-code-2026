use std::collections::HashMap;

pub(crate) fn run_ex_1_1(lines: Vec<&str>) -> i128 {
    let mut entries: Vec<(String, i32)> = lines.into_iter()
        .fold(HashMap::<String, i32>::new(), |mut hashmap, key| {
            *hashmap.entry(String::from(key)).or_default() += 1;
            hashmap
        })
        .into_iter()
        .collect::<Vec<(String, i32)>>();

    entries.sort_by(|(_keya, a), (_keyb, b )| b.cmp(a));

    return entries[0..3].iter()
        .map(|(key, _value)| key.trim().parse::<i128>().expect("must be a valid integer"))
        .reduce(|a, b| a * b)
        .expect("could not parse and multiply integers");
}