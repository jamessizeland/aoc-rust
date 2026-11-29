#![allow(unused)]
use aoc::prelude::*;

enum Calculation {
    Multiply(Vec<usize>),
    Sum(Vec<usize>),
}

fn parse_input(input: &Input) -> Result<Vec<Calculation>> {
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
        panic!("expected to find signs");
    };
    Ok(grid
        .transpose()?
        .into_iter()
        .zip(signs)
        .map(|(line, sign)| match sign {
            "*" => Calculation::Multiply(line),
            "+" => Calculation::Sum(line),
            other => panic!("found {other}"),
        })
        .collect())
}

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    let mut output = 0;
    let calcs = parse_input(input)?;
    for calc in calcs {
        output += match calc {
            Calculation::Multiply(items) => {
                let (&init, rest) = items.split_first().unwrap();
                rest.iter().fold(init, |acc, x| acc * x)
            }
            Calculation::Sum(items) => items.into_iter().sum(),
        };
    }

    Ok(output)
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    let mut output = 0;
    for line in input.lines() {
        println!("{}", line);
    }
    Ok(output)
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
    const INPUT: &str = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +  ";
    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 4277556);
    }
    #[test]
    fn test_part_b() {
        let input = Input::from_literal(INPUT);
        let result = part_b(&input).unwrap();
        assert_eq!(result, 0);
        todo!("set up test");
    }
}
