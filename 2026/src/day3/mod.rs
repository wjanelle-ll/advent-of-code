fn collect_trees(input: String) -> Vec<(isize, isize)> {
    let height: usize = input.lines().count();
    let width: usize = input.lines().next().unwrap().len();
    println!("{height} x {width}");

    // collect trees
    let chars: Vec<char> = input.chars().collect();
    let mut trees: Vec<(isize, isize)> = Vec::new();
    for y in 0..(height) {
        for x in 0..(width) {
            match chars.get(y * (width + 1) + x) {
                Some('#') => trees.push((x.cast_signed(), y.cast_signed())),
                Some('.') => (),
                _ => panic!("Invalid character in forest"),
            }
        }
    }
    // println!("{trees:?}");
    trees
}

#[allow(dead_code)]
pub fn part1(input: String) -> i32 {
    let trees = collect_trees(input);
    // find squares
    let mut square_count = 0;
    for top_left_idx in 0..trees.len() {
        let top_left = trees.get(top_left_idx).unwrap();
        for bottom_right_idx in (top_left_idx + 1)..trees.len() {
            let bottom_right = trees.get(bottom_right_idx).unwrap();

            // ensure corners form square
            if bottom_right.0 - top_left.0 != bottom_right.1 - top_left.1 {
                continue;
            }

            // check that all corners exist
            let top_right = (bottom_right.0, top_left.1);
            let bottom_left = (top_left.0, bottom_right.1);
            if trees[top_left_idx..].contains(&top_right)
                && trees[top_left_idx..].contains(&bottom_left)
            {
                // println!(
                //     "Square found! {top_left:?}, {top_right:?}, {bottom_left:?}, {bottom_right:?}"
                // );
                square_count += 1;
            }
        }
    }

    println!("Total: {square_count}");
    square_count
}

#[allow(dead_code)]
pub fn part2(input: String) -> i32 {
    let trees = collect_trees(input);

    // find squares
    let mut square_count = 0;
    for top_left_idx in 0..trees.len() {
        let top_left = trees.get(top_left_idx).unwrap();
        for bottom_right_idx in (top_left_idx + 1)..trees.len() {
            let top_right = trees.get(bottom_right_idx).unwrap();
            let delta_x = top_right.0 - top_left.0;
            let delta_y = top_right.1 - top_left.1;

            let bottom_right = (top_right.0 - delta_y, top_right.1 + delta_x);
            let bottom_left = (bottom_right.0 - delta_x, bottom_right.1 - delta_y);

            // check that all corners exist
            if trees[top_left_idx..].contains(&bottom_right)
                && trees[top_left_idx..].contains(&bottom_left)
            {
                // println!(
                //     "Square found! {top_left:?}, {top_right:?}, {bottom_left:?}, {bottom_right:?}"
                // );
                square_count += 1;
            }
        }
    }

    println!("Total: {square_count}");
    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-1.txt")),
            1
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-2.txt")),
            1
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-3.txt")),
            1
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-4.txt")),
            1
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-5.txt")),
            2
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-6.txt")),
            2
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-7.txt")),
            2
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-8.txt")),
            2
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-9.txt")),
            5
        );
        assert_eq!(
            part1(crate::utils::read_input("./src/day3/samples/part1-10.txt")),
            30
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-1.txt")),
            1
        );
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-2.txt")),
            1
        );
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-3.txt")),
            1
        );
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-4.txt")),
            1
        );
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-5.txt")),
            6
        );
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-6.txt")),
            6
        );
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-7.txt")),
            5
        );
        assert_eq!(
            part2(crate::utils::read_input("./src/day3/samples/part2-8.txt")),
            196
        );
    }
}
