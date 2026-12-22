/*
Solutions to the [Advent of Code](https://adventofcode.com) puzzles
*/

use std::collections::HashMap;
use std::fs;

fn day_one(input: String) -> (u64, u64) {
    // Given a series of "IDs," find the product of the three most common (part one) and the three least common (part two).
    let mut ids: HashMap<&str, u32> = HashMap::new();
    for id in input.split_whitespace() {
        *ids.entry(id).or_insert(0) += 1;
    }
    // That built a hash of `id: count` pairs, which we will now flip into a vector of `(count, id)` elements...
    let mut entries: Vec<(u32, u64)> = ids
        .into_iter()
        .map(|(id, count)| (count, id.parse().expect("Numbers, fool.")))
        .collect();
    // ...sort them in ascending order for the answer to part two
    entries.sort_unstable();
    let part_two_answer = entries.iter().take(3).map(|&(_, id)| id).product();
    // ...and then reverse them into descending order for the answer to part one
    entries.sort_unstable_by(|a, b| b.cmp(a));
    let part_one_answer = entries.iter().take(3).map(|&(_, id)| id).product();

    (part_one_answer, part_two_answer)
}

#[cfg(test)]
mod tests {
    // Import names from the outer scope so we don't need duplicate `use` statements.
    use super::*;

    #[test]
    fn test_day_one() {
        if let Ok(contents) = fs::read_to_string("inputs/input_1_sample.txt") {
            assert_eq!(day_one(contents), (186276, 193050));
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("inputs/input_1.txt")?;
    let (first, second) = day_one(contents);
    println!("Day 1, Part 1: {first}");
    println!("Day 1, Part 2: {second}");

    Ok(())
}
