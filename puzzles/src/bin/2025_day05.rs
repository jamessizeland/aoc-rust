use std::ops::RangeInclusive;

use aoc::prelude::*;

fn parse_inclusive_range(input: &str) -> RangeInclusive<u64> {
    let numbers = extract_u64s(input);
    if numbers.len() != 2 {
        panic!("expected 2 numbers, found {}", numbers.len());
    }
    RangeInclusive::from(numbers[0]..=numbers[1])
}

fn parse_input(input: &Input) -> (Vec<RangeInclusive<u64>>, &str) {
    let groups = input.groups();
    let fresh_ranges = groups.get(0).unwrap();
    let ids = groups.get(1).unwrap();
    let mut ranges: Vec<RangeInclusive<_>> = Vec::new();
    for line in fresh_ranges.lines() {
        ranges.push(parse_inclusive_range(line));
    }
    (ranges, ids)
}

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    let mut output = 0;
    let (ranges, ids_string) = parse_input(input);
    println!("{ranges:?}");
    for line in ids_string.lines() {
        let id = line.parse().unwrap();
        for range in &ranges {
            if range.contains(&id) {
                // id is fresh
                println!("id {id} is fresh");
                output += 1;
                break;
            }
        }
    }
    Ok(output)
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    let mut output = 0;
    let (mut ranges, _) = parse_input(input);
    // too complex to brute force...
    // sort by start index, then take each range a pair at a time looking for overlaps
    // if fully enveloping the next range, claim the whole range
    ranges.sort_by_key(|r| *r.start());
    let (mut a, rest) = ranges.split_first().unwrap();
    let mut unaccounted = 0;
    for b in rest {
        if a.end() < b.start() {
            // range starts and ends before next neighbour
            // add the whole range (inclusive)
            // println!("range {a:?} started and ended before next neighbour {b:?}");
            output += (a.end() + 1 - a.start());
        } else if a.start() <= b.start() && a.end() <= b.end() {
            // range starts before and ends during next neighbour
            // add the non-overlapping part (exclusive)
            // println!("range {a:?} started before and ended during next neighbour {b:?}");
            output += (b.start() - a.start());
        } else if a.start() <= b.start() && a.end() >= b.end() {
            // range starts before (or equal to) and ends after (or equal to) next neighbour
            // add nothing
            // println!("range {a:?} fully encompasses next neighbour {b:?}");
            continue;
        } else {
            println!("unexpected scenario a: {a:?} b: {b:?}");
            unaccounted += 1;
        }
        a = b; // update the compare range
    }
    let last = rest.last().unwrap();
    output += (last.end() + 1 - last.start());
    println!("{unaccounted}");
    // println!("range {last:?} doesn't have a comparison so add its entire length to the output");
    Ok(output as usize)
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

    #[test]
    fn test_part_b_breakdown() {
        // B  |-----|
        // C    |---------|
        // A     |------|
        // D                |------|
        // E                   |-------|

        // B starts before C and ends before C ends, so add the first part of B to the output
        // C starts before A and ends after A ends, so don't add it in yet, continue with C
        // C starts before D and ends before D starts, so add all of its range to the output
        // D starts before E and ends before E ends, so add the first part of D to the output
        // E doesn't have a comparison so add its entire length to the output
        let input = Input::from_literal("3-10\n1-5\n2-12\n15-20\n18-25\n\n1");
        let result = part_b(&input).unwrap();
        assert_eq!(23, result);
    }

    const INPUT: &str = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32";
    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 3);
    }
    #[test]
    fn test_part_b() {
        let input = Input::from_literal(INPUT);
        let result = part_b(&input).unwrap();
        assert_eq!(result, 14);
    }
}
