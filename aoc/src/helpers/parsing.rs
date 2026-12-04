use anyhow::{Context, Result, anyhow, bail};
use colored::*;
use regex::Regex;
use std::{
    ops::{Range, RangeInclusive},
    sync::OnceLock,
};

/// Extracts all signed integers from a string (isize).
/// Example: "x=10, y=-5" -> [10, -5]
pub fn extract_ints(input: &str) -> Vec<isize> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"-?\d+").unwrap());

    re.find_iter(input)
        .filter_map(|m| m.as_str().parse().ok())
        .collect()
}

/// Extract all unsigned integers from a string (usize).
pub fn extract_uints(input: &str) -> Vec<usize> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\d+").unwrap());

    re.find_iter(input)
        .filter_map(|m| m.as_str().parse().ok())
        .collect()
}

fn parse_bounds(input: &str) -> Result<(usize, usize)> {
    let (start, end) = input
        .trim()
        .split_once('-')
        .with_context(|| format!("expected start-end range, found: {input}"))?;
    let start = start
        .trim()
        .parse()
        .with_context(|| format!("invalid range start: {start}"))?;
    let end = end
        .trim()
        .parse()
        .with_context(|| format!("invalid range end: {end}"))?;
    if start > end {
        return Err(anyhow!(
            "range start cannot be after range end, found {input}"
        ));
    }
    Ok((start, end))
}

pub trait ParseOps {
    /// Parsing to a list of numbers
    /// Usage: `"10, -5".nums() -> vec![10,-5]`
    fn nums(&self) -> Vec<isize>;

    /// Split into individual characters
    /// Usage: `"12345".digits() -> vec![1,2,3,4,5]`
    fn digits(&self) -> Vec<u32>;

    /// Paint the specified indexes RED.
    fn colour_by_index(&self, indexes: &[usize]) -> String;

    /// Parse to an exclusive Range.
    /// Usage: `"12-200".to_range() -> 12..200`
    fn to_range(&self) -> Result<Range<usize>>;

    /// Parse to an inclusive Range.
    /// Usage: `"12-200".to_inclusive_range() -> 12..=200`
    fn to_inclusive_range(&self) -> Result<RangeInclusive<usize>>;
}

impl ParseOps for str {
    fn nums(&self) -> Vec<isize> {
        extract_ints(self)
    }

    fn digits(&self) -> Vec<u32> {
        self.chars().map(|c| c.to_digit(10).unwrap()).collect()
    }

    fn colour_by_index(&self, indexes: &[usize]) -> String {
        let mut output = String::new();

        for (idx, ch) in self.chars().enumerate() {
            let s = ch.to_string();
            if indexes.contains(&idx) {
                output.push_str(&format!("{}", s.red()));
            } else {
                output.push_str(&format!("{}", s.green()));
            }
        }

        output
    }

    fn to_range(&self) -> Result<Range<usize>> {
        let (start, end) = parse_bounds(self)?;
        Ok(start..end)
    }

    fn to_inclusive_range(&self) -> Result<RangeInclusive<usize>> {
        let (start, end) = parse_bounds(self)?;
        Ok(start..=end)
    }
}

pub trait CombineOps {
    /// Combine two numbers into a single number
    fn combine(&self) -> Result<usize>;
}

impl CombineOps for (u32, u32) {
    fn combine(&self) -> Result<usize> {
        Ok(format!("{}{}", self.0, self.1).parse()?)
    }
}

impl CombineOps for &Vec<usize> {
    fn combine(&self) -> Result<usize> {
        Ok(self.into_iter().fold(0usize, |acc, d| acc * 10 + d))
    }
}

pub trait TransformOps {
    /// Transpose a 2D array
    fn transpose(self) -> Result<Self>
    where
        Self: Sized;
}

impl<T> TransformOps for Vec<Vec<T>> {
    fn transpose(self) -> Result<Self> {
        let Some(first_row) = self.first() else {
            return Err(anyhow!("Cannot transpose a zero dimension grid"));
        };
        let no_columns = first_row.len();
        if self.iter().any(|row| row.len() != no_columns) {
            bail!("cannot transpose grid with inconsistent row lengths");
        }

        let mut transposed: Vec<Vec<T>> = (0..no_columns)
            .map(|_| Vec::with_capacity(self.len()))
            .collect();

        for row in self {
            for (col_idx, item) in row.into_iter().enumerate() {
                transposed[col_idx].push(item);
            }
        }
        Ok(transposed)
    }
}

#[cfg(test)]
mod test {
    use crate::prelude::*;
    #[test]
    fn transpose_grid() {
        let input = vec![vec![1, 2, 3], vec![4, 5, 6]];
        let result = input.transpose().unwrap();
        assert_eq!(vec![vec![1, 4], vec![2, 5], vec![3, 6]], result);
    }
}
