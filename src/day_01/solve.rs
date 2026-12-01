use std::{cmp::Reverse, collections::HashMap, error::Error};

fn parse(input: &str) -> Result<Vec<u32>, std::num::ParseIntError> {
    input.split_whitespace().map(str::parse).collect()
}

fn count_ids(ids: &[u32]) -> HashMap<u32, usize> {
    let mut counts = HashMap::new();
    for &id in ids {
        let count = counts.entry(id).or_insert(0_usize);
        *count += 1;
    }

    counts
}

fn part1(ids: &[u32]) -> Result<u128, &'static str> {
    let mut ranked_ids: Vec<(u32, usize)> = count_ids(ids).into_iter().collect();
    // Most frequent first; smaller ID first if counts tie.
    ranked_ids.sort_by_key(|&(id, count)| (Reverse(count), id));
    multiply_first_three(&ranked_ids)
}

fn part2(ids: &[u32]) -> Result<u128, &'static str> {
    let mut ranked_ids: Vec<(u32, usize)> = count_ids(ids).into_iter().collect();
    // Least frequent first; smaller ID first if counts tie.
    ranked_ids.sort_by_key(|&(id, count)| (count, id));
    multiply_first_three(&ranked_ids)
}

fn multiply_first_three(ranked_ids: &[(u32, usize)]) -> Result<u128, &'static str> {
    if ranked_ids.len() < 3 {
        return Err("expected at least three distinct IDs");
    }

    let mut product = 1_u128;
    for &(id, _) in ranked_ids.iter().take(3) {
        product *= u128::from(id);
    }
    Ok(product)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = aoc_2026::read_input("src/day_01/sample_data.txt")?;
    let ids = parse(&input)?;
    println!("Part 1: {}", part1(&ids)?);
    println!("Part 2: {}", part2(&ids)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplied_sample() {
        let ids = parse(include_str!("sample_data.txt")).unwrap();
        assert_eq!(part1(&ids), Ok(186276));
        assert_eq!(part2(&ids), Ok(193050));
    }

    #[test]
    fn ranks_by_frequency_not_id_size() {
        assert_eq!(part1(&[2, 2, 2, 3, 3, 5, 5, 99]), Ok(30));
        assert_eq!(part2(&[2, 2, 2, 3, 3, 5, 5, 99]), Ok(1485));
    }

    #[test]
    fn ties_use_smaller_ids_first() {
        assert_eq!(part1(&[7, 5, 3, 2]), Ok(30));
        assert_eq!(part2(&[7, 5, 3, 2]), Ok(30));
    }

    #[test]
    fn needs_three_distinct_ids() {
        assert!(part1(&[]).is_err());
        assert!(part1(&[2, 2, 3]).is_err());
        assert!(part2(&[]).is_err());
        assert!(part2(&[2, 2, 3]).is_err());
    }

    #[test]
    fn parses_whitespace_and_rejects_invalid_ids() {
        assert_eq!(parse(" 2\n3\r\n\n5 ").unwrap(), vec![2, 3, 5]);
        assert!(parse("2 potato 5").is_err());
        assert!(parse("-1").is_err());
    }
}
