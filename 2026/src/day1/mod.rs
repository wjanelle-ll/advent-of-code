use std::collections::HashMap;

#[allow(dead_code)]
pub fn part1(input: String) -> u32 {
    let ids: Vec<u32> = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .collect();

    let counts: HashMap<u32, u32> = ids.iter().fold(HashMap::new(), |mut map, &id| {
        *map.entry(id).or_default() += 1;
        map
    });

    let mut sorted: Vec<(&u32, &u32)> = counts.iter().collect();
    sorted.sort_by_key(|(_, count)| -count.cast_signed());

    // debug, printing sorted vec
    // for pair in sorted.iter() {
    //     let (id, count) = pair;
    //     println!("{id}: {count}");
    // }
    // println!("=======");

    let mut product: u32 = 1;
    for i in 0..3 {
        let id = sorted[i].0;
        let count = sorted[i].1;
        println!("{id}: {count}");
        product *= id;
    }
    println!("product: {product}");
    product
}

#[allow(dead_code)]
pub fn part2(input: String) -> u32 {
    let ids: Vec<u32> = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .collect();

    let counts: HashMap<u32, u32> = ids.iter().fold(HashMap::new(), |mut map, &id| {
        *map.entry(id).or_default() += 1;
        map
    });

    let mut sorted: Vec<(&u32, &u32)> = counts.iter().collect();
    sorted.sort_by_key(|(_, count)| count.cast_signed());

    // debug, printing sorted vec
    // for pair in sorted.iter() {
    //     let (id, count) = pair;
    //     println!("{id}: {count}");
    // }
    // println!("=======");

    let mut product: u32 = 1;
    for i in 0..3 {
        let id = sorted[i].0;
        let count = sorted[i].1;
        println!("{id}: {count}");
        product *= id;
    }
    println!("product: {product}");
    product
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_CASE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(TEST_CASE.to_string()), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(TEST_CASE.to_string()), 193050);
    }
}
