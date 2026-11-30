use aoc::prelude::*;

fn is_removeable(grid: &GridInput, point: Point) -> bool {
    let mut num_rolls = 0;
    for (_, value) in grid.neighbours_extended(point) {
        if value == '@' {
            num_rolls += 1;
        }
        if num_rolls >= 4 {
            break; // too many rolls
        }
    }
    num_rolls < 4
}

#[allow(unused)]
fn part_a(input: &Input) -> Result<usize> {
    let mut output = 0;
    let grid = input.to_grid();
    for (point, value) in grid.iter() {
        if value != '@' {
            continue; // only count if this is a roll space
        }
        if is_removeable(&grid, point) {
            grid.mark(point);
            output += 1;
        }
    }
    println!("{grid}");
    Ok(output)
}
#[allow(unused)]
fn part_b(input: &Input) -> Result<usize> {
    let frame = Frame::new(Some(2))?;
    let mut output = 0;
    let mut grid = input.to_grid();
    loop {
        let mut removeable = 0;
        for (point, value) in grid.iter() {
            if value != '@' {
                continue; // only count if this is a roll space
            }
            if is_removeable(&grid, point) {
                grid.mark(point);
                removeable += 1;
            }
        }
        println!("removeable: {removeable}");
        if !frame.draw(&grid)? {
            break;
        }
        if removeable == 0 {
            break;
        }
        output += removeable;
        for point in grid.consume_marks() {
            grid.set(point, '.'); // update the grid to go again.
        }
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
    use pretty_assertions::assert_eq;
    const INPUT: &str = "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.";
    #[test]
    fn test_part_a() {
        let input = Input::from_literal(INPUT);
        let result = part_a(&input).unwrap();
        assert_eq!(result, 13);
    }
    #[test]
    fn test_part_b() {
        let input = Input::from_literal(INPUT);
        let result = part_b(&input).unwrap();
        assert_eq!(result, 43);
    }
}
