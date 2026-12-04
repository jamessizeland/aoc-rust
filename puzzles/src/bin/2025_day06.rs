#![allow(unused)]
use std::collections::BTreeMap;

use aoc::prelude::*;

#[derive(Debug)]
enum Calculation {
    Multiply(Vec<usize>),
    Sum(Vec<usize>),
}

fn parse_input(input: &Input) -> Result<(Vec<Vec<usize>>, Vec<&str>)> {
    let mut grid: Vec<Vec<usize>> = Vec::new();
    let mut signs: Option<Vec<&str>> = None;
    for line in input.lines() {
        let numbers = extract_uints(line);
        if numbers.is_empty() {
            assert!(signs.is_none(), "found signs row more than once");
            signs = Some(line.split_whitespace().collect_vec());
        } else {
            grid.push(numbers);
        }
    }
    let Some(signs) = signs else {
        bail!("expected to find signs")
    };
    Ok((grid.transpose()?, signs))
}

fn convert_calcs(grid: Vec<Vec<usize>>, signs: &[&str]) -> Result<Vec<Calculation>> {
    Ok(grid
        .into_iter()
        .zip(signs)
        .map(|(line, &sign)| match sign {
            "*" => Calculation::Multiply(line),
            "+" => Calculation::Sum(line),
            other => panic!("found {other}"),
        })
        .collect())
}

fn consume_calcs(calcs: &[Calculation]) -> usize {
    let mut output = 0;
    for calc in calcs {
        output += match calc {
            Calculation::Multiply(items) => items.iter().fold(1, |acc, x| acc * x),
            Calculation::Sum(items) => items.into_iter().sum(),
        };
    }
    output
}

fn build_calcs(input: &[usize]) -> Vec<usize> {
    let mut output: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &el in input {
        for (index, &digit) in el.to_string().digits().iter().enumerate() {
            output.entry(index).or_default().push(digit as usize);
        }
    }
    output
        .values()
        .rev()
        .map(|item| item.combine().unwrap())
        .collect_vec()
}

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    let (grid, signs) = parse_input(input)?;
    let calcs = convert_calcs(grid, &signs)?;
    Ok(consume_calcs(&calcs))
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    let (grid, signs) = parse_input(input)?;
    let grid = grid.iter().map(|input| build_calcs(input)).collect_vec();
    let calcs = convert_calcs(grid, &signs)?;
    println!("{calcs:?}");
    Ok(consume_calcs(&calcs))
}
fn main() {
    let input = Input::from_puzzle();
    #[cfg(feature = "a")]
    println!("part a: {}", part_a(&input).unwrap());
    #[cfg(feature = "b")]
    println!("part b: {}", part_b(&input).unwrap());
}
#[cfg(test)]
mod test {
    use super::*;
    use pretty_assertions::assert_eq;
    const INPUT: &str = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +  ";
    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 4277556);
    }
    #[test]
    fn test_build_calcs() {
        let input = vec![64, 23, 314];
        assert_eq!(vec![4, 431, 623], build_calcs(&input));
    }
    #[test]
    fn test_part_b() {
        let input = Input::from_literal(INPUT);
        let result = part_b(&input).unwrap();
        assert_eq!(result, 3263827);
    }
}
