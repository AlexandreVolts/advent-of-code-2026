use std::error::Error;

type Pos = (usize, usize);

const TREE_SYMBOL: char = '#';

fn is_position_out_of_forest(x: usize, y: usize, width: usize, height: usize) -> bool {
    x >= width || y >= height
}

fn has_tree_on(forest: &[&str], x: usize, y: usize) -> bool {
    forest[y].chars().nth(x).unwrap_or_default() == TREE_SYMBOL
}

fn has_tree_pattern_on_radius(
    forest: &[&str],
    top_left_x: usize,
    top_left_y: usize,
    radius: usize,
) -> bool {
    has_tree_on(forest, top_left_x, top_left_y + radius)
        && has_tree_on(forest, top_left_x + radius, top_left_y)
        && has_tree_on(forest, top_left_x + radius, top_left_y + radius)
}

fn fetch_tree_pattern_on(forest: &[&str], top_left_x: usize, top_left_y: usize) -> usize {
    let width = forest[0].len();
    let height = forest.len();
    let mut radius = 1;
    let mut output = 0;

    while !is_position_out_of_forest(top_left_x + radius, top_left_y + radius, width, height) {
        if has_tree_pattern_on_radius(forest, top_left_x, top_left_y, radius) {
            output += 1;
        }
        radius += 1;
    }
    output
}

fn get_tree_positions(forest: &[&str]) -> Vec<Pos> {
    let mut output: Vec<Pos> = Vec::new();

    for (y, line) in forest.iter().enumerate() {
        for (x, tile) in line.char_indices() {
            if tile == TREE_SYMBOL {
                output.push((x, y));
            }
        }
    }
    output
}

pub(crate) fn run_ex_3_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let trees = get_tree_positions(lines);
    let output = trees
        .iter()
        .fold(0, |acc, (x, y)| acc + fetch_tree_pattern_on(lines, *x, *y));

    Ok(output.to_string())
}

pub(crate) fn run_ex_3_2(_lines: &[&str]) -> Result<String, Box<dyn Error>> {
    Ok(0.to_string())
}
