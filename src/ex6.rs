use std::collections::HashMap;
use std::collections::VecDeque;
use std::error::Error;

type Link = (usize, usize);
type Graph = HashMap<usize, Vec<usize>>;

fn parse_links_from_line(links: &mut Vec<Link>, line: &str) -> Result<(), Box<dyn Error>> {
    let mut parts = line.split("-");
    let left = parts
        .nth(0)
        .ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing source light")
        })?
        .parse::<usize>()?;
    let right_parts = parts
        .nth(0)
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "missing destination lights",
            )
        })?
        .split(",");

    for n in right_parts {
        let destination = n.parse::<usize>()?;
        links.push((left, destination));
    }
    return Ok(());
}

fn parse_all_links(lines: &[&str]) -> Result<Vec<Link>, Box<dyn Error>> {
    let mut links: Vec<Link> = Vec::new();

    for line in lines {
        parse_links_from_line(&mut links, line)?;
    }
    return Ok(links);
}

fn build_graph(links: Vec<Link>) -> Graph {
    links.iter().fold(
        HashMap::<usize, Vec<usize>>::new(),
        |mut hashmap, (left, right)| {
            hashmap.entry(*left).or_default().push(*right);
            hashmap.entry(*right).or_default().push(*left);

            hashmap
        },
    )
}

fn get_distances_from(start_light: &usize, graph: Graph) -> (&usize, usize) {
    let mut visited = HashMap::new();
    let mut to_be_visited = VecDeque::new();

    visited.insert(start_light, 0);
    to_be_visited.push_back(start_light);
    while !to_be_visited.is_empty() {
        let current_light = to_be_visited.pop_front().unwrap();

        for neighbor in graph.get(&current_light).unwrap() {
            if !visited.contains_key(neighbor) {
                visited.insert(neighbor, visited[&current_light] + 1);
                to_be_visited.push_back(neighbor);
            }
        }
    }
    return (start_light, visited.values().sum());
}

pub(crate) fn run_ex_6_1(lines: &[&str]) -> Result<String, Box<dyn Error>> {
    let graph = build_graph(parse_all_links(lines)?);
    let mut distances = graph
        .keys()
        .map(|light| get_distances_from(light, graph.clone()))
        .collect::<Vec<(&usize, usize)>>();

    distances.sort_by(|(_l1, d1), (_l2, d2)| d1.cmp(d2));
    Ok(distances[0].0.to_string())
}

pub(crate) fn run_ex_6_2(_lines: &[&str]) -> Result<String, Box<dyn Error>> {
    Ok(0.to_string())
}
