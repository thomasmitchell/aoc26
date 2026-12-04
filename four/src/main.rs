use std::io;
use std::process;

fn main() {
    let input_result = parse_input();
    let instructions = match input_result {
        Ok(instructions) => instructions,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    println!("{}", part1(&instructions));
    println!("{}", part2(&instructions));
}

fn parse_input() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut ret = Vec::<String>::new();
    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() { continue }
        ret.push(line);
    }

    Ok(ret)
}

fn part1(lines: &Vec<String>) -> usize {
    let mut total = 0;
    for line in lines {
       total += solve_line(line);
    }

    total
}

fn solve_line(instructions: &String) -> usize {
    let inst_bytes = instructions.as_bytes();
    for len in 1..instructions.len() {
        if try_repeat_len(inst_bytes, len) {
            return len;
        }
    }

    instructions.len()
}

fn part2(lines: &Vec<String>) -> usize {
    let instructions = lines.join("");
    solve_line(&instructions)
}

fn try_repeat_len(instructions: &[u8], len: usize) -> bool {
    let mut blueprint = instructions[0..len].to_vec();
    let mut idx = 0;

    for inst in instructions.into_iter().skip(len) {
        let this_idx = idx;
        idx = (idx + 1) % len;

        if *inst == '?' as u8 || *inst == blueprint[this_idx] {
            continue
        }

        if blueprint[this_idx] == '?' as u8 {
            blueprint[this_idx] = *inst;
            continue
        }

        return false;
    }

    true
}
