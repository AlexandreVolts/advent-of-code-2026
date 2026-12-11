use std::error::Error;
use std::io::ErrorKind;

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
        .next()
        .ok_or_else(|| std::io::Error::new(ErrorKind::InvalidInput, "missing x coord"))?
        .parse::<i64>()?;

    let y = parts
        .next()
        .ok_or_else(|| std::io::Error::new(ErrorKind::InvalidInput, "missing y coord"))?
        .parse::<i64>()?;

    return Ok((x, y));
}

fn get_end_coords(params: std::str::SplitWhitespace) -> Result<Point, Box<dyn Error>> {
    let str_coords = params.last().ok_or_else(|| {
        std::io::Error::new(
            ErrorKind::InvalidInput,
            "missing point coordinates",
        )
    })?;
    parse_coords(str_coords)
}

fn get_one_way_coords(
    lines: &[&str],
    mut params: std::str::SplitWhitespace,
) -> Result<Point, Box<dyn Error>> {
    let str_coords = params.nth(2).ok_or_else(|| {
        std::io::Error::new(
            ErrorKind::InvalidInput,
            "missing point coordinates",
        )
    })?;
    let next_point = params.last().ok_or_else(|| {
        std::io::Error::new(ErrorKind::InvalidInput, "a next point is required")
    })?;
    let coords = parse_coords(str_coords)?;
    let future_coords = get_point_coords(lines, next_point)?;

    Ok((future_coords.0 + coords.0, future_coords.1 + coords.1))
}

fn get_two_way_coords(
    lines: &[&str],
    mut params: std::str::SplitWhitespace,
) -> Result<Point, Box<dyn Error>> {
    let first_point = params.nth(3).ok_or_else(|| {
        std::io::Error::new(ErrorKind::InvalidInput, "missing inbetween point")
    })?;
    let second_point = params.last().ok_or_else(|| {
        std::io::Error::new(ErrorKind::InvalidInput, "missing inbetween point")
    })?;
    let (x1, y1) = get_point_coords(lines, first_point)?;
    let (x2, y2) = get_point_coords(lines, second_point)?;

    Ok(((x1 + x2) / 2, (y1 + y2) / 2))
}

fn get_point_coords(lines: &[&str], cur: &str) -> Result<Point, Box<dyn Error>> {
    let next_line = lines
        .iter()
        .find(|line| line.starts_with(format!("{cur} ").as_str()))
        .ok_or_else(|| {
            std::io::Error::new(
                ErrorKind::InvalidInput,
                format!("cannot find any point with given name {cur}"),
            )
        })?;
    let params = next_line.split_whitespace();

    let coords = match next_line {
        line if line.contains(CoordsWording::End.as_str()) => get_end_coords(params)?,
        line if line.contains(CoordsWording::OneWay.as_str()) => get_one_way_coords(lines, params)?,
        line if line.contains(CoordsWording::TwoWay.as_str()) => get_two_way_coords(lines, params)?,
        _ => {
            return Err(Box::new(std::io::Error::new(
                ErrorKind::InvalidInput,
                "string pattern is not recognized",
            )));
        }
    };

    Ok(coords)
}

pub(crate) fn run_ex_7_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let (x, y) = get_point_coords(lines, START_POINT)?;

    Ok(format!("{x},{y}"))
}

pub(crate) fn run_ex_7_2(_lines: &[&str]) -> Result<String, Box<dyn Error>> {
    Ok(0.to_string())
}
