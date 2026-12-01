use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut occurencies: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().unwrap();
        *occurencies.entry(id).or_default() += 1;
    }
    let mut entries: Vec<(u64, u64)> = occurencies.into_iter().collect();
    entries.sort_by_key(|(_id, count)| *count);
    Some(
        entries
            .iter()
            .rev()
            .take(3)
            .map(|(id, _count)| id)
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut occurencies: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().unwrap();
        *occurencies.entry(id).or_default() += 1;
    }
    let mut entries: Vec<(u64, u64)> = occurencies.into_iter().collect();
    entries.sort_by_key(|(_id, count)| *count);
    Some(entries.iter().take(3).map(|(id, _count)| id).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
