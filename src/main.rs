mod ex1_1;

use std::fs;

fn main() {
    let contents = fs::read_to_string("assets/1.txt")
        .expect("Should have been able to read the file");
    let lines: Vec<&str> = contents.split("\n").collect();

    println!("{}", ex1_1::run_ex_1_1(lines));
}
