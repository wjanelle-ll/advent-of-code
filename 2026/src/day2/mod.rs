use std::collections::HashMap;

#[allow(dead_code)]
pub fn part1(input: String) -> i32 {
    let mut ring_map: HashMap<char, i32> = HashMap::new();
    ring_map.insert('r', 0);
    ring_map.insert('o', 1);
    ring_map.insert('y', 2);
    ring_map.insert('g', 3);
    ring_map.insert('b', 4);
    ring_map.insert('v', 5);

    let mut total_distance: i32 = 0;
    let mut current_offset: i32 = 0;
    for char in input.chars() {
        // println!("{char}: {total_distance}");
        let mut delta = (ring_map.get(&char).unwrap() - current_offset).rem_euclid(6);
        if delta == 0 {
            delta = 6;
        }
        // println!("{delta}");
        total_distance += delta;
        current_offset = *ring_map.get(&char).unwrap();
    }

    println!("{total_distance}");
    total_distance
}

#[allow(dead_code)]
pub fn part2(input: String) -> i32 {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for char in input.chars() {
        *counts.entry(char).or_default() += 1;
    }

    let mut reordered_sequence: String = String::new();
    for char in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let n: usize = match counts.get(&char) {
            Some(count) => *count,
            None => 0,
        };
        reordered_sequence += &char.to_string().repeat(n);
    }

    part1(reordered_sequence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("roygbv".to_string()), 11);
        assert_eq!(part1("vbgyor".to_string()), 30);
        assert_eq!(part1("vvvvvv".to_string()), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("vrvbvg".to_string()), 33);
        assert_eq!(part2("groovyyoyo".to_string()), 55);
        assert_eq!(part2("roygbvroygbvroygbv".to_string()), 103);
    }
}
