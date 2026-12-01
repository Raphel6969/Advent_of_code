use std::collections::HashSet;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let range = fs::read_to_string("range.txt")?;
    let input = fs::read_to_string("input.txt")?;
    let answer: u64 = solve_p2(&range);
    println!("{}", answer);
    Ok(())
}

fn solve_p1(range: &str, input: &str) -> u64 {
    let mut answer: u64 = 0;
    let mut num: Vec<&str> = input.trim().lines().collect();

    for i in (0..num.len()).rev() {
        for line in range.trim().lines().filter(|l| !l.is_empty()) {
            let (r1, r2) = line.split_once('-').unwrap();
            let n1: u64 = r1.trim().parse().unwrap();
            let n2: u64 = r2.trim().parse().unwrap();
            let n: u64 = num[i].trim().parse().unwrap();
            if n >= n1 && n <= n2 {
                answer += 1;
                num.remove(i);
                break;
            }
        }
    }
    return answer;
}

fn solve_p2(range: &str) -> u64 {
    let mut answer = 0;

    return answer;
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE_RANGE: &str = "\
    3-5
    10-14
    16-20
    12-18
    ";

    const EXAMPLE_INPUT: &str = "\
   1
    5
    8
    11
    17
    32
    ";

    #[test]
    fn solve_p1_test() {
        assert_eq!(solve_p1(&EXAMPLE_RANGE, &EXAMPLE_INPUT), 3)
    }

    #[test]
    fn solve_p2_test() {
        assert_eq!(solve_p2(&EXAMPLE_RANGE), 14)
    }
}
