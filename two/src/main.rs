use std::io;
use std::process;

fn color_to_num(color: char) -> i32{
    //Having red be the highest value helps represent that moving to the next red is
    //initially the furthest away
    match color {
        'r' => 5,
        'o' => 0,
        'y' => 1,
        'g' => 2,
        'b' => 3,
        'v' => 4,
        _ => panic!("unknown color"),
    }
}

fn main() {
    let input_result = parse_input();
    let input = match input_result {
        Ok(input) => input,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        },
    };

    println!("{:?}", part1(&input));
    println!("{:?}", part2(&input));
}

fn parse_input() -> Result<Vec<i32>, Box<dyn std::error::Error>> {
    let mut instructions: Option<String> = None;
    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }

        instructions = Some(line);
        break;
    }

    Ok(
        instructions.ok_or("no instructions found")?
            .chars()
            .map(|c| color_to_num(c)).collect()
    )
}


fn calc_distance(instructions: &Vec<i32>) -> i32 {
    let mut position: i32 = color_to_num('r');
    let mut distance: i32 = 0;
    for instruction in instructions {
        distance += instruction - position;
        if *instruction <= position {
            distance += 6;
        }

        position = *instruction;
    }

    distance
}

fn part1(instructions: &Vec<i32>) -> i32 {
    calc_distance(instructions)
}

fn part2(instructions: &Vec<i32>) -> i32 {
    let mut instructions = instructions.to_vec();
    instructions.sort_by(|a, b| b.cmp(a));
    calc_distance(&instructions)
}
