use regex::Regex;

#[derive(Debug)]
enum Cond {
    LT(i64),
    GT(i64),
}

#[derive(Debug)]
enum Instr {
    Add(i64, Option<Cond>),
    Sub(i64, Option<Cond>),
}

fn parse_input(input: String) -> Vec<Instr> {
    let mut out: Vec<Instr> = Vec::new();

    for line in input.lines() {
        let mut cond: Option<Cond> = None;
        let lt_re = Regex::new("if acc < ([-0-9]+)$").unwrap();
        match lt_re.captures(line) {
            Some(captures) => {
                cond = Some(Cond::LT(captures.get(1).unwrap().as_str().parse().unwrap()));
            }
            None => (),
        }
        let gt_re = Regex::new("if acc > ([-0-9]+)$").unwrap();
        match gt_re.captures(line) {
            Some(captures) => {
                cond = Some(Cond::GT(captures.get(1).unwrap().as_str().parse().unwrap()));
            }
            None => (),
        }

        let add_re = Regex::new("^acc = acc \\+ ([-0-9]+)").unwrap();
        match add_re.captures(line) {
            Some(captures) => {
                let operand = captures.get(1).unwrap().as_str().parse().unwrap();
                out.push(Instr::Add(operand, cond));
                continue;
            }
            None => (),
        }
        let sub_re = Regex::new("^acc = ([-0-9]+) - acc").unwrap();
        match sub_re.captures(line) {
            Some(captures) => {
                let operand = captures.get(1).unwrap().as_str().parse().unwrap();
                out.push(Instr::Sub(operand, cond));
                continue;
            }
            None => (),
        }
    }

    out
}

#[allow(dead_code)]
pub fn part1(input: String) -> i64 {
    let instr = parse_input(input);
    let acc_init = 2026;
    let answer = instr.iter().fold(acc_init, |acc, x| match x {
        Instr::Add(a, c) => match c {
            Some(c) => match c {
                Cond::LT(l) => {
                    if acc < *l {
                        acc + a
                    } else {
                        acc
                    }
                }
                Cond::GT(g) => {
                    if acc > *g {
                        acc + a
                    } else {
                        acc
                    }
                }
            },
            None => acc + a,
        },
        Instr::Sub(s, c) => match c {
            Some(c) => match c {
                Cond::LT(l) => {
                    if acc < *l {
                        s - acc
                    } else {
                        acc
                    }
                }
                Cond::GT(g) => {
                    if acc > *g {
                        s - acc
                    } else {
                        acc
                    }
                }
            },
            None => s - acc,
        },
    });
    println!("{answer}");
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(String::from(
                "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"
            )),
            3545
        );
    }
}
