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

#[tracing::instrument(skip(ids), fields(records = ids.len()))]
fn part1(ids: &[u32]) -> Result<u128, &'static str> {
    let mut ranked_ids: Vec<(u32, usize)> = count_ids(ids).into_iter().collect();
    // Most frequent first; smaller ID first if counts tie.
    ranked_ids.sort_by_key(|&(id, count)| (Reverse(count), id));
    multiply_first_three(&ranked_ids)
}

#[tracing::instrument(skip(ids), fields(records = ids.len()))]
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
    aoc_2026::run("src/day_01/sample_data.txt", parse, |ids| {
        Ok((part1(ids)?, part2(ids)?))
    })
}
