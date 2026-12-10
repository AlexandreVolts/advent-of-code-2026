use std::error::Error;

const START_POINT: &str = "SHOVEL";

#[derive(Debug, PartialEq)]
enum CoordsWording {
    End,
    OneWay,
    TwoWay,
}
impl CoordsWording {
    fn as_str(&self) -> &'static str {
        match self {
            CoordsWording::End => "is at",
            CoordsWording::OneWay => "from",
            CoordsWording::TwoWay => "between",
        }
    }
}

type Point = (i64, i64);

fn parse_coords(str: &str) -> Result<Point, Box<dyn Error>> {
    let binding = str.replace("+", "");
    let mut parts = binding.split(",");

    let x = parts
        .nth(0)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing x coord"))?
        .parse::<i64>()?;

    let y = parts
        .nth(0)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing y coord"))?
        .parse::<i64>()?;

    return Ok((x, y));
}

fn get_point_coords(lines: &[&str], cur: &str) -> Result<Point, Box<dyn Error>> {
    let next_line = lines
        .iter()
        .find(|line| line.starts_with(format!("{cur} ").as_str()))
        .ok_or_else(
        || std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("cannot find any point with given name {cur}"))
        )?;
    let mut params = next_line.split_whitespace();

    match next_line {
        line if line.contains(CoordsWording::End.as_str()) => {
            let str_coords = params
                .last()
                .ok_or_else(
                    || std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing point coordinates")
                )?;
            return parse_coords(str_coords)
        },
        line if line.contains(CoordsWording::OneWay.as_str()) => {
            let str_coords = params
                .nth(2)
                .ok_or_else(
                    || std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing point coordinates")
                )?;
            let next_point = params
                .last()
                .ok_or_else(
                    || std::io::Error::new(std::io::ErrorKind::InvalidInput, "a next point is required")
                )?;
            let coords = parse_coords(str_coords)?;
            let future_coords = get_point_coords(lines, next_point)?;

            return Ok((future_coords.0 + coords.0, future_coords.1 + coords.1));
        },
        line if line.contains(CoordsWording::TwoWay.as_str()) => {
            let first_point = params
                .nth(3)
                .ok_or_else(
                    || std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing inbetween point")
                )?;
            let second_point = params
                .last()
                .ok_or_else(
                    || std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing inbetween point")
                )?;
            let (x1, y1) = get_point_coords(lines, first_point)?;
            let (x2, y2) = get_point_coords(lines, second_point)?;

            return Ok(((x1 + x2) / 2, (y1 + y2) / 2));
        },
        _ => {
            Err(Box::new(std::io::Error::new(std::io::ErrorKind::InvalidInput, "string pattern is not recognized")))
        }
    }
}

pub(crate) fn run_ex_7_1(lines: &[&str]) -> Result<usize, Box<dyn Error>> {
    let (x, y) = get_point_coords(lines, START_POINT)?;

    println!("{x},{y}");
    Ok(0)
}