use std::collections::HashSet;

use aoc::prelude::*;

const EMPTY: char = '.';
const SPLITTER: char = '^';
const BEAM: char = '|';
const START: char = 'S';

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    // let frame = Frame::new(None)?;
    let mut output = 0;
    let mut grid = input.to_grid();
    let start = grid.find(START).expect("couldn't find start");
    let mut beams = HashSet::new();
    beams.insert(start);
    'outer: while !beams.is_empty() {
        let beam_list = beams.drain().collect_vec();
        for beam in beam_list {
            let point = beam.down();
            match grid.get(point) {
                None => break 'outer, // hit the edge, stop
                Some(EMPTY) => {
                    grid.set(point, BEAM);
                    grid.mark(point);
                    beams.insert(point);
                }
                Some(SPLITTER) => {
                    output += 1;
                    for point in [point.left(), point.right()] {
                        grid.set(point, BEAM);
                        grid.mark(point);
                        beams.insert(point);
                    }
                }
                Some(BEAM) => (), // ignore
                Some(other) => panic!("unexpected '{other}'"),
            }
        }
        // if !frame.draw(&grid)? {
        //     break;
        // };
    }
    Ok(output)
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    let mut output = 1;
    let grid = input.to_grid();
    let start = grid.find(START).expect("couldn't find start");
    // this method is too brute force.  What other options do we have?
    let mut timelines = Vec::with_capacity(100_000_000);
    let mut y = start.y;
    timelines.push(start.x);
    'outer: for y in 1..grid.height() as _ {
        let beam_list = timelines.drain(..).collect_vec();
        for x in beam_list {
            let point = Point { x, y };
            match grid.get(point) {
                None => break 'outer, // hit the edge, stop
                Some(EMPTY) => timelines.push(point.x),
                Some(SPLITTER) => {
                    output += 1;
                    for point in [point.left(), point.right()] {
                        timelines.push(point.x);
                    }
                }
                Some(other) => panic!("unexpected '{other}'"),
            }
        }
        // println!("no. timelines: {}", timelines.len());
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
    const INPUT: &str = ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............";
    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 21);
    }
    #[test]
    fn test_part_b() {
        let input = Input::from_literal(INPUT);
        let result = part_b(&input).unwrap();
        assert_eq!(result, 40);
    }
}
