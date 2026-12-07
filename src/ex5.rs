use std::collections::HashSet;
use std::error::Error;

type Instruction = Box<dyn Fn(usize, &Vec<usize>) -> Result<usize, Box<dyn Error + 'static>>>;
type InstructionWithParams<'a> = (&'a str, Instruction, Vec<usize>);

fn append(cur: usize, param: &Vec<usize>) -> Result<usize, Box<dyn Error>> {
    if cur == 0 {
        return Ok(param[0]);
    }
    Ok(format!("{cur}{}", param[0]).parse::<usize>()?)
}

fn mult(cur: usize, param: &Vec<usize>) -> Result<usize, Box<dyn Error>> {
    Ok(cur * param[0])
}

fn div(cur: usize, param: &Vec<usize>) -> Result<usize, Box<dyn Error>> {
    Ok(cur / param[0])
}

fn replace(cur: usize, param: &Vec<usize>) -> Result<usize, Box<dyn Error>> {
    Ok(cur.to_string().replace(&param[0].to_string(), &param[1].to_string()).parse::<usize>()?)
}

fn oct(cur: usize, _param: &Vec<usize>) -> Result<usize, Box<dyn Error>> {
    Ok(format!("{cur:o}").parse::<usize>()?)
}

fn bksp(cur: usize, _param: &Vec<usize>) -> Result<usize, Box<dyn Error>> {
    let mut str: String = format!("{cur}");

    str.pop();
    if str.len() == 0 {
        return Ok(0)
    }
    Ok(str.parse::<usize>()?)
}

fn parse_instructions(line: &str) -> Vec<InstructionWithParams<'_>> {
    return line.split(" ").map(|instruction|{
        let instruction_mapper:[(&str, Instruction); 5] = [
            ("*", Box::new(mult)),
            ("/", Box::new(div)),
            ("->", Box::new(replace)),
            ("oct", Box::new(oct)),
            ("bksp", Box::new(bksp))
        ];
        let params: Vec<usize> = instruction.split(move |c: char| !c.is_ascii_digit())
            .filter_map(|s| s.parse::<usize>().ok())
            .collect();
        for (symbol, instruction_callback) in instruction_mapper {
            if instruction.contains(symbol) {
                return (symbol, instruction_callback, params);
            }
        }
        return ("", Box::new(append), params);
    }).collect::<Vec<InstructionWithParams>>();
}

fn loop_on_instructions(collection: &mut HashSet<usize>, instructions: &Vec<InstructionWithParams>, deepness: usize, cur_value: usize) -> Result<(), Box<dyn Error>>{  
    if deepness == 0 {
        return Ok(());
    }
    println!("Run at deepness {deepness} with {cur_value}");
    for (_debug, instruction, params) in instructions {
        let output = instruction(cur_value, params)?;
        
        collection.insert(output);
        if output == 0 {
            continue;
        }
        loop_on_instructions(collection, instructions, deepness - 1, output)?;
    }
    return Ok(());
}

pub(crate) fn run_ex_5_1(lines: &[&str]) -> Result<usize, Box<dyn Error>> {
    let mut collection: HashSet<usize> = HashSet::new();
    let instructions = parse_instructions(lines[0]);

    loop_on_instructions(&mut collection, &instructions, 3, 0)?;
    Ok(collection.iter().sum())
}