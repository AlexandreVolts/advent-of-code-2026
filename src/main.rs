mod ex1;
mod ex2;
mod ex3;
mod ex4;
mod ex5;
mod ex6;
mod ex7;
mod ex8;

use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let functions: [Box<fn(&[&str]) -> Result<String, Box<dyn Error + 'static>>>; 16] = [
        Box::new(ex1::run_ex_1_1),
        Box::new(ex1::run_ex_1_2),
        Box::new(ex2::run_ex_2_1),
        Box::new(ex2::run_ex_2_2),
        Box::new(ex3::run_ex_3_1),
        Box::new(ex3::run_ex_3_2),
        Box::new(ex4::run_ex_4_1),
        Box::new(ex4::run_ex_4_2),
        Box::new(ex5::run_ex_5_1),
        Box::new(ex5::run_ex_5_2),
        Box::new(ex6::run_ex_6_1),
        Box::new(ex6::run_ex_6_2),
        Box::new(ex7::run_ex_7_1),
        Box::new(ex7::run_ex_7_2),
        Box::new(ex8::run_ex_8_1),
        Box::new(ex8::run_ex_8_2),
    ];

    for (index, f) in functions.into_iter().enumerate() {
        let file_index = index / 2 + 1;
        let contents = fs::read_to_string(format!("assets/{file_index}.txt"))?;
        let lines: Vec<&str> = contents.lines().collect();

        println!("Exercise {}-{}: {}", file_index, index % 2, f(&lines)?);
    }
    Ok(())
}
