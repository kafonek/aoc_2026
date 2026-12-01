use std::error::Error;

fn parse(input: &str) -> Result<Vec<i64>, std::num::ParseIntError> {
    input.split_whitespace().map(str::parse).collect()
}

fn part1(numbers: &[i64]) -> i64 {
    let mut total = 0;
    for &number in numbers {
        total += number;
    }
    total
}

fn part2(numbers: &[i64]) -> usize {
    let mut positive_count = 0;
    for &number in numbers {
        if number > 0 {
            positive_count += 1;
        }
    }
    positive_count
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = aoc_2026::read_input("src/day_00/example.txt")?;
    let numbers = parse(&input)?;
    println!("Part 1: {}", part1(&numbers));
    println!("Part 2: {}", part2(&numbers));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_example() {
        let numbers = parse(include_str!("example.txt")).unwrap();
        assert_eq!(part1(&numbers), 6);
        assert_eq!(part2(&numbers), 2);
    }

    #[test]
    fn empty_input() {
        let numbers = parse("").unwrap();
        assert_eq!(part1(&numbers), 0);
        assert_eq!(part2(&numbers), 0);
    }

    #[test]
    fn invalid_number() {
        assert!(parse("1 potato 3").is_err());
    }
}
