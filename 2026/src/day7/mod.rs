use std::collections::HashMap;

use regex::Regex;

#[derive(Debug)]
enum Point {
    Given((i32, i32)),
    Relative((i32, i32), String),
    Between(String, String),
}

fn parse_points(input: String) -> HashMap<String, Point> {
    let mut points: HashMap<String, Point> = HashMap::new();
    for line in input.lines() {
        let given_re = Regex::new("^(.*) is at ([\\+\\-0-9]+),([\\+\\-0-9]+)$").unwrap();
        match given_re.captures(line) {
            Some(captures) => {
                let id = captures.get(1).unwrap().as_str().to_string();
                let x: i32 = captures.get(2).unwrap().as_str().parse().unwrap();
                let y: i32 = captures.get(3).unwrap().as_str().parse().unwrap();
                points.insert(id, Point::Given((x, y)));
            }
            None => (),
        }
        let relative_re = Regex::new("^(.*) is ([\\+\\-0-9]+),([\\+\\-0-9]+) from (.*)$").unwrap();
        match relative_re.captures(line) {
            Some(captures) => {
                let id = captures.get(1).unwrap().as_str().to_string();
                let x: i32 = captures.get(2).unwrap().as_str().parse().unwrap();
                let y: i32 = captures.get(3).unwrap().as_str().parse().unwrap();
                let other: String = captures.get(4).unwrap().as_str().to_string();
                points.insert(id, Point::Relative((x, y), other));
            }
            None => (),
        }
        let between_re = Regex::new("^(.*) is between (.*) and (.*)$").unwrap();
        match between_re.captures(line) {
            Some(captures) => {
                let id = captures.get(1).unwrap().as_str().to_string();
                let a: String = captures.get(2).unwrap().as_str().to_string();
                let b: String = captures.get(3).unwrap().as_str().to_string();
                points.insert(id, Point::Between(a, b));
            }
            None => (),
        }
    }
    points
}

fn get_location(id: &String, points: &HashMap<String, Point>) -> (i32, i32) {
    println!("{id}");
    let point = points.get(id).unwrap();
    match point {
        Point::Given(x) => *x,
        Point::Relative((x, y), other) => {
            let (o_x, o_y) = get_location(other, points);
            (x + o_x, y + o_y)
        }
        Point::Between(a, b) => {
            let (a_x, a_y) = get_location(a, points);
            let (b_x, b_y) = get_location(b, points);
            ((a_x + b_x) / 2, (a_y + b_y) / 2)
        }
    }
}

#[allow(dead_code)]
pub fn part1(input: String) -> (i32, i32) {
    let points: HashMap<String, Point> = parse_points(input);
    let location = get_location(&String::from("SHOVEL"), &points);
    println!("{location:?}");
    location
}

#[allow(dead_code)]
pub fn part2(input: String) -> (i32, i32) {
    let points: HashMap<String, Point> = parse_points(input);
    let location = get_location(&String::from("X"), &points);
    println!("{location:?}");
    location
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(String::from(
                "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
            )),
            (10185, 13797)
        );
    }
}
