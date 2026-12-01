mod ex1;

use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string("assets/1.txt")?;
    let lines: Vec<&str> = contents.lines().collect();

    println!("{}", ex1::run_ex_1_1(&lines)?);
    println!("{}", ex1::run_ex_1_2(&lines)?);

    Ok(())
}
