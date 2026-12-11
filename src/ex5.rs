use std::collections::HashSet;
use std::error::Error;

#[derive(Clone, Copy)]
enum Instruction {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace,
}

type InstructionWithParams<'a> = (&'a str, Instruction, Vec<usize>);

impl Instruction {
    fn apply(self, cur: usize, params: &[usize]) -> Result<usize, Box<dyn Error>> {
        match self {
            Self::Append => {
                if cur == 0 {
                    return Ok(params[0]);
                }
                Ok(format!("{cur}{}", params[0]).parse::<usize>()?)
            }
            Self::Multiply => Ok(cur * params[0]),
            Self::Divide => Ok(cur / params[0]),
            Self::Replace => Ok(cur
                .to_string()
                .replace(&params[0].to_string(), &params[1].to_string())
                .parse::<usize>()?),
            Self::Octal => Ok(format!("{cur:o}").parse::<usize>()?),
            Self::Backspace => {
                let mut value = cur.to_string();
                value.pop();
                if value.is_empty() {
                    return Ok(0);
                }
                Ok(value.parse::<usize>()?)
            }
        }
    }
}

fn parse_instructions(line: &str) -> Vec<InstructionWithParams<'_>> {
    return line
        .split_whitespace()
        .map(|instruction| {
            let instruction_mapper: [(&str, Instruction); 5] = [
                ("*", Instruction::Multiply),
                ("/", Instruction::Divide),
                ("->", Instruction::Replace),
                ("oct", Instruction::Octal),
                ("bksp", Instruction::Backspace),
            ];
            let params: Vec<usize> = instruction
                .split(move |c: char| !c.is_ascii_digit())
                .filter_map(|s| s.parse::<usize>().ok())
                .collect();
            for (symbol, operation) in instruction_mapper {
                if instruction.contains(symbol) {
                    return (symbol, operation, params);
                }
            }
            return ("", Instruction::Append, params);
        })
        .collect::<Vec<InstructionWithParams>>();
}

fn loop_on_instructions(
    collection: &mut HashSet<usize>,
    instructions: &Vec<InstructionWithParams>,
    deepness: usize,
    cur_value: usize,
) -> Result<(), Box<dyn Error>> {
    if deepness == 0 {
        return Ok(());
    }
    for (_debug, instruction, params) in instructions {
        let output = instruction.apply(cur_value, params)?;

        if output == 0 {
            continue;
        }
        collection.insert(output);
        loop_on_instructions(collection, instructions, deepness - 1, output)?;
    }
    return Ok(());
}

pub(crate) fn run_ex_5_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let mut collection: HashSet<usize> = HashSet::new();
    let instructions = parse_instructions(lines[0]);

    loop_on_instructions(&mut collection, &instructions, 3, 0)?;
    Ok(collection.iter().sum::<usize>().to_string())
}

pub(crate) fn run_ex_5_2(_lines: &[&str]) -> Result<String, Box<dyn Error>> {
    Ok(0.to_string())
}
