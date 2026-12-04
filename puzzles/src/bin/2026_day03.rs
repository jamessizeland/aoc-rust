use std::collections::HashSet;

use aoc::prelude::*;

const TREE: char = '#';
const EMPTY: char = '.';

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    /// list of found squares, key hash of all four corners.
    let mut squares: HashSet<[Point; 4]> = HashSet::new();
    let grid = input.to_grid();
    for (top_left, contents) in grid.iter() {
        if contents == EMPTY {
            continue; // only look for squares when we've found a tree
        }
        // we can just look right and down for squares.
        let mut count = 1;
        while let Some(bottom_left_contents) = grid.get(top_left.down_by(count)) {
            let top_right = top_left.right_by(count);
            let bottom_right = top_right.down_by(count);
            if bottom_left_contents == TREE
                && grid.get(top_right).is_some_and(|c| c == TREE)
                && grid.get(bottom_right).is_some_and(|c| c == TREE)
            {
                squares.insert([top_left, top_right, bottom_right, top_left.down_by(count)]);
            }
            count += 1;
        }
    }
    Ok(squares.iter().count())
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    /// list of found squares, key hash of all four corners.
    let mut squares: HashSet<[Point; 4]> = HashSet::new();
    let grid = input.to_grid();
    println!("{grid}");
    for (top_left, contents) in grid.iter() {
        if contents == EMPTY {
            continue; // only look for squares when we've found a tree
        }
        for (top_right, contents) in
            grid.iter_rect((top_left.x as usize + 1).., (top_left.y as usize)..)
        {
            let vector = top_right - top_left;
            let bottom_left = top_left.down_by(vector.x).right_by(-vector.y);
            let bottom_right = bottom_left + vector;
            if contents == TREE
                && grid.get(bottom_left).is_some_and(|c| c == TREE)
                && grid.get(bottom_right).is_some_and(|c| c == TREE)
            {
                squares.insert([top_left, top_right, bottom_right, bottom_left]);
            }
        }
    }
    Ok(squares.iter().count())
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
    const INPUT: &str = "#...#\n.....\n.....\n.....\n#...#";
    const FIVE: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
    const THIRTY: &str = "#####\n#####\n#####\n#####\n#####\n";

    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 1);
    }
    #[test]
    fn test_part_a2() {
        let input = Input::from_literal(FIVE);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 5);
    }
    #[test]
    fn test_part_a3() {
        let input = Input::from_literal(THIRTY);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 30);
    }
    const SIX_ROTATED: &str = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";
    #[test]
    fn test_part_b() {
        let input = Input::from_literal(SIX_ROTATED);
        let result = part_b(&input).unwrap();
        assert_eq!(result, 6);
    }
}
