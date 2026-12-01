use std::collections::HashMap;

use aoc::prelude::*;

fn count_ids(input: &Input) -> Result<Vec<(usize, usize)>> {
    let mut ids = HashMap::new();
    for line in input.lines() {
        let id: usize = line.trim().parse()?;
        ids.entry(id).and_modify(|v| *v += 1).or_insert(1usize);
    }
    let ids = ids
        .into_iter()
        .sorted_by_key(|&(_id, count)| count)
        .collect_vec();
    Ok(ids)
}

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    let mut output = 1;
    let mut ids = count_ids(input)?;
    ids.reverse();

    for (id, _count) in &ids[0..3] {
        output *= id;
    }
    Ok(output)
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    let mut output = 1;
    let mut ids = count_ids(input)?;

    for (id, _count) in &ids[0..3] {
        output *= id;
    }
    Ok(output)
}
fn main() {
    let input = &Input::from_puzzle();
    #[cfg(feature = "a")]
    println!("part a: {}", part_a(input).unwrap());
    #[cfg(feature = "b")]
    println!("part b: {}", part_b(input).unwrap());
}
#[cfg(test)]
mod test {
    use super::*;
    use pretty_assertions::assert_eq;
    const INPUT: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 186276);
    }
    #[test]
    fn test_part_b() {
        let input = Input::from_literal(INPUT);
        let result = part_b(&input).unwrap();
        assert_eq!(result, 193050);
    }
}
