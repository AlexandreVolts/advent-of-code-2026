use std::error::Error;
use std::io::ErrorKind;

fn get_value_on_line<'a>(lines: &'a [&'a str], index: usize) -> Result<&'a str, Box<dyn Error>> {
    let output = lines[index]
        .split_whitespace()
        .last()
        .ok_or_else(|| {
            std::io::Error::new(
                ErrorKind::InvalidInput,
                format!("No value on line {index}"),
            )
        });
    
    Ok(output?)
}

fn extends_seed_until(seed: &str, size: usize) -> String {
    let mut step = 0;
    let mut output = seed.to_owned();

    while output.len() < size {
        output += &output[step..(step * 2 + 1)].chars().rev().collect::<String>();
        step += 1;
    }
    return output;
}

pub(crate) fn run_ex_8_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let seed = get_value_on_line(lines, 0)?;
    let pwd_start = get_value_on_line(lines, 1)?
        .parse::<usize>()?;
    let pwd_len = get_value_on_line(lines, 2)?
        .parse::<usize>()?;
    let extended_seed = extends_seed_until(seed, pwd_start + pwd_len);

    Ok(extended_seed[pwd_start - 1..pwd_start + pwd_len - 1].to_string())
}

pub(crate) fn run_ex_8_2(_lines: &[&str]) -> Result<String, Box<dyn Error>> {
    Ok(0.to_string())
}
