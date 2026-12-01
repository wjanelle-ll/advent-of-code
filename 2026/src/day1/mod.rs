use std::collections::HashMap;

pub fn part1(input: String) {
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
}

pub fn part2(input: String) {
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
}
