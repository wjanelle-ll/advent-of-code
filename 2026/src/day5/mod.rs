use std::collections::HashSet;

use itertools::Itertools;
use regex::Regex;

#[derive(Debug)]
enum Token {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace((i32, i32)),
    Oct,
    Bksp,
}

fn token_search<F: Fn(&str) -> Token>(
    pattern: &'static str,
    input: &String,
    ctor: F,
) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let re = Regex::new(pattern).unwrap();
    let captures = re.captures_iter(&input);
    for re_match in captures {
        let extracted = re_match.get(1).unwrap().as_str();
        tokens.push(ctor(extracted));
    }
    tokens
}

fn tokenize(input: String) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();

    tokens.append(&mut token_search(r"\[([0-9])\]", &input, |captured| {
        Token::Append(captured.parse().unwrap())
    }));

    tokens.append(&mut token_search(r"\[\*([0-9])\]", &input, |captured| {
        Token::Multiply(captured.parse().unwrap())
    }));

    tokens.append(&mut token_search(r"\[/([0-9])\]", &input, |captured| {
        Token::Divide(captured.parse().unwrap())
    }));

    tokens.append(&mut token_search(
        r"\[([0-9]->[0-9])\]",
        &input,
        |captured| {
            let a = captured.split("->").nth(0).unwrap();
            let b = captured.split("->").nth(1).unwrap();
            Token::Replace((a.parse().unwrap(), b.parse().unwrap()))
        },
    ));

    tokens.append(&mut token_search(r"\[(oct)\]", &input, |_| Token::Oct));

    tokens.append(&mut token_search(r"\[(bksp)\]", &input, |_| Token::Bksp));

    // for token in &tokens {
    //     match token {
    //         Token::Append(a) => println!("{a}"),
    //         Token::Multiply(a) => println!("{a}"),
    //         Token::Divide(a) => println!("{a}"),
    //         Token::Replace((a, b)) => println!("{a}, {b}"),
    //         Token::Oct => println!("oct"),
    //         Token::Bksp => println!("bksp"),
    //     }
    // }

    tokens
}

fn calculate(tokens: &Vec<&Token>) -> i32 {
    let mut display = 0;
    for token in tokens {
        match token {
            Token::Append(x) => {
                display *= 10;
                display += x;
            }
            Token::Multiply(x) => {
                display *= x;
            }
            Token::Divide(x) => {
                display /= x;
            }
            Token::Replace((a, b)) => {
                let mut display_str = display.to_string();
                display_str = display_str.replace(&a.to_string(), &b.to_string());
                display = display_str.parse().unwrap();
            }
            Token::Oct => {
                let octal = format!("{:o}", display);
                display = octal.parse().unwrap();
            }
            Token::Bksp => {
                display /= 10;
            }
        }
    }
    display
}

#[allow(dead_code)]
pub fn part1(input: String) -> i32 {
    let tokens = tokenize(input);

    let mut possible_displays: HashSet<i32> = HashSet::new();
    let mut seq_len = 0;
    while seq_len < 4 {
        for seq in std::iter::repeat_n(tokens.iter(), seq_len).multi_cartesian_product() {
            let display = calculate(&seq);
            possible_displays.insert(display);
            println!("{display} = {seq:?}");
        }
        seq_len += 1
    }

    let total = possible_displays.iter().fold(0, |acc, x| acc + x);
    println!("{total}");
    total
}

fn try_extending_seq(
    tokens: &Vec<Token>,
    seq: &Vec<&Token>,
    previous_displays: &mut HashSet<i32>,
) -> () {
    for token in tokens {
        let mut new_seq = seq.clone();
        new_seq.push(&token);
        let display = calculate(&new_seq);

        let looping = previous_displays.contains(&display);
        if display.to_string().len() < 5 {
            previous_displays.insert(display);
            if !looping {
                try_extending_seq(tokens, &new_seq, previous_displays);
            }
        }
    }
}

#[allow(dead_code)]
pub fn part2(input: String) -> i32 {
    let tokens = tokenize(input);

    let mut possible_displays: HashSet<i32> = HashSet::new();

    try_extending_seq(&tokens, &vec![], &mut possible_displays);

    let total = possible_displays.iter().fold(0, |acc, x| acc + x);
    println!("{total}");
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(crate::utils::read_input("./src/day5/sample.txt")),
            4268
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(crate::utils::read_input("./src/day5/sample.txt")),
            35332647
        );
    }
}
