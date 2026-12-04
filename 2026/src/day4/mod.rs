fn count_instr(line: &str) -> usize {
    // build pattern bytes
    // ? on ends are trimmed
    // ? in middle mapped to 0xFF
    let pattern_vec: Vec<u8> = line
        .trim_start_matches("?")
        .trim_end_matches("?")
        .to_string()
        .into_bytes()
        .iter()
        .map(|b| match *b {
            63 => 0xFF,
            b => b,
        })
        .collect();
    let pattern: &[u8] = pattern_vec.as_slice();
    println!("{pattern:?}");

    // try substr lens
    let mut substr_len = 1;
    while substr_len < pattern.len() {
        // fold chunks by AND'ing aligned bytes
        let chunks = pattern.chunks(substr_len);
        let folded: Vec<u8> = chunks.fold(vec![0xFF; substr_len], |mut acc, chunk| {
            for idx in 0..chunk.len() {
                match chunk.get(idx) {
                    Some(&byte) => *(acc.get_mut(idx).unwrap()) &= byte,
                    None => (),
                }
            }
            acc
        });
        println!("{folded:?}");

        // XOR check that no bytes were changed by AND
        // Unless pattern was 0xFF
        let mut iter_cycle_pattern = folded.iter().cycle();
        let mut bit_delta = 0;
        for byte in pattern {
            let next = iter_cycle_pattern.next().unwrap();
            let res = byte ^ next;
            if *byte == 0xFF {
                // folded 1 bits are allowed to be subset of pattern 1 bits
                continue;
            }
            bit_delta |= res;
        }
        if bit_delta == 0 {
            // if no change from pattern, this substr length works!
            break;
        }
        substr_len += 1;
    }
    substr_len
}

#[allow(dead_code)]
pub fn part1(input: String) -> usize {
    let mut total_instr = 0;
    for line in input.lines() {
        total_instr += count_instr(line);
    }
    println!("{total_instr}");
    total_instr
}

#[allow(dead_code)]
pub fn part2(input: String) -> usize {
    let barcode = input.replace("\n", "");
    let instr = count_instr(barcode.as_str());
    println!("{instr}");
    instr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("rgbrgbrgbr".to_string()), 3);
        assert_eq!(part1("?rv".to_string()), 2);
        assert_eq!(part1("o??v???y".to_string()), 5);
        assert_eq!(part1("??bg?v??".to_string()), 4);
        assert_eq!(part1("??b?????".to_string()), 1);
        assert_eq!(part1("???".to_string()), 1);
        assert_eq!(
            part1(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
                .to_string()
            ),
            16
        );
    }
    #[test]
    fn test_part2() {
        assert_eq!(
            part2(
                "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
                    .to_string()
            ),
            16
        );
    }
}
