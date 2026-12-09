use std::collections::HashMap;

use itertools::Itertools;
use regex::Regex;

fn build_graph(input: String) -> HashMap<i32, Vec<i32>> {
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();

    for line in input.lines() {
        let re = Regex::new("[0-9]+").unwrap();
        let mut captures = re.captures_iter(&line);
        let light: i32 = captures
            .next()
            .unwrap()
            .get(0)
            .unwrap()
            .as_str()
            .parse()
            .unwrap();
        for re_match in captures {
            let id: i32 = re_match.get(0).unwrap().as_str().parse().unwrap();
            graph.entry(light).or_default().push(id);
            graph.entry(id).or_default().push(light);
        }
    }

    graph
}

#[allow(dead_code)]
pub fn part1(input: String) -> i32 {
    let graph: HashMap<i32, Vec<i32>> = build_graph(input);

    let corners: Vec<&i32> = graph
        .iter()
        .filter_map(|x| match x.1.len() == 2 {
            true => Some(x.0),
            false => None,
        })
        .collect();
    let mut diagonal: Vec<&i32> = Vec::new();
    let mut diagonal_adjacent: Vec<&i32> = Vec::new();
    diagonal.push(corners.iter().last().unwrap());
    loop {
        let last = *diagonal.iter().last().unwrap();
        let connections = graph.get(last).unwrap();
        let adjacent = connections
            .iter()
            .filter(|x| !diagonal_adjacent.contains(x))
            .collect_vec();
        println!("{last} {connections:?} {adjacent:?}");
        if adjacent.len() != 2 {
            break;
        }
        for a in graph.get(adjacent.iter().nth(0).unwrap()).unwrap() {
            if a != last
                && graph
                    .get(adjacent.iter().nth(1).unwrap())
                    .unwrap()
                    .contains(a)
            {
                diagonal.push(a);
                diagonal_adjacent.push(adjacent.iter().nth(0).unwrap());
                diagonal_adjacent.push(adjacent.iter().nth(1).unwrap());
                println!("{a} diagonal adjacent {diagonal_adjacent:?}");
                break;
            }
        }
    }

    let midpoint_idx = diagonal.len() / 2;
    let midpoint = **diagonal.iter().nth(midpoint_idx).unwrap();
    println!("{diagonal:?} {midpoint_idx} {midpoint}");

    midpoint
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(String::from(
                "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
            )),
            6
        );
    }
}
