use aoc::prelude::*;

const SEQUENCE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_distance(current_waypoint: char, next_waypoint: char) -> Result<usize> {
    let Some((next, _)) = SEQUENCE.iter().find_position(|&x| x == &next_waypoint) else {
        bail!("found unexpected instruction");
    };
    let Some((current, _)) = SEQUENCE.iter().find_position(|&x| x == &current_waypoint) else {
        bail!("found unexpected instruction");
    };
    let distance = next as isize - current as isize;
    Ok(if distance <= 0 {
        distance + 6
    } else {
        distance
    } as usize)
}

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    let mut output = 0;
    let Some(instructions) = input.lines().next() else {
        bail!("didn't find instructions");
    };
    let mut current_waypoint: char = 'r';
    for next_waypoint in instructions.chars() {
        let dist = get_distance(current_waypoint, next_waypoint)?;
        output += dist;
        current_waypoint = next_waypoint;
    }
    Ok(output)
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    let mut output = 0;
    let Some(instructions) = input.lines().next() else {
        bail!("didn't find instructions");
    };
    let mut current_waypoint: char = 'r';
    let mut instruction_stack = instructions.chars().collect_vec();
    while !instruction_stack.is_empty() {
        let mut furthest = (0, None);
        for (index, &option) in instruction_stack.iter().enumerate() {
            let dist = get_distance(current_waypoint, option)?;
            if dist > furthest.0 {
                furthest = (dist, Some(index));
            }
        }
        current_waypoint = instruction_stack.remove(furthest.1.unwrap());
        output += furthest.0;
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
    const INPUT: &str = "obbvb";
    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 16);
    }
    #[test]
    fn test_part_a2() {
        let input = Input::from_literal("roygbv");
        assert_eq!(11, part_a(&input).unwrap());
    }
    #[test]
    fn test_part_a3() {
        let input = Input::from_literal("vbgyor");
        assert_eq!(30, part_a(&input).unwrap());
    }
    #[test]
    fn test_part_a4() {
        let input = Input::from_literal("vvvvvv");
        assert_eq!(35, part_a(&input).unwrap());
    }
    #[test]
    fn test_part_b1() {
        let input = Input::from_literal("rybryb");
        assert_eq!(32, part_b(&input).unwrap());
    }
    #[test]
    fn test_part_b() {
        let input = Input::from_literal("roygbvroygbvroygbv");
        let result = part_b(&input).unwrap();
        assert_eq!(result, 103);
    }
    #[test]
    fn test_get_distance() {
        assert_eq!(6, get_distance('r', 'r').unwrap());
        assert_eq!(1, get_distance('r', 'o').unwrap());
        assert_eq!(4, get_distance('b', 'y').unwrap());
        assert_eq!(3, get_distance('r', 'b').unwrap());
    }
}
