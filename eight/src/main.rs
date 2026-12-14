use std::io;
use std::process;

fn main() {
    let input_result = parse_input();
    let input = match input_result {
        Ok(input) => input,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    let (seed, start, length) = input;
    println!("{}", solve(&seed, start, length));
    println!("{}", solve(&seed, start + 100000000000000, length));
}

fn parse_input() -> Result<(String, usize, usize), Box<dyn std::error::Error>> {
    let mut tokens = Vec::new();

    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() { continue }
        let parts = line.split(": ");
        if let Some(token) = parts.into_iter().nth(1) {
            tokens.push(token.to_string());
        }
    }

    if tokens.len() < 3 {
        return Err("not enough tokens found".into());
    }

    let seed = tokens[0].clone();
    let start = tokens[1].parse::<usize>()?;
    let length = tokens[2].parse::<usize>()?;

    Ok((seed, start, length))
}

/*
fn solve_brute(seed: &String, start: usize, length: usize) -> String {
    let start = start - 1; //convert to 0-indexed
    let mut buf = seed.clone();
    let mut i = 0;
    loop {
        let to_append = (&buf[i..2*i+1]).chars().rev().collect::<String>();
        buf.push_str(&to_append);

        if buf.len() >= start + length {
            break
        }

        i += 1;
    }

    (&buf[start..start+length]).to_string()
}
*/

fn solve(seed: &String, start: usize, length: usize) -> String {
    let start = start - 1; //convert to 0-indexed
    let mut ret = String::new();
    for idx in start..start+length {
        ret.push(solve_password_char(&seed, idx));
    }

    ret
}

fn solve_password_char(seed: &String, idx: usize) -> char {
    if idx < seed.len() {
        //all ascii, so just index into bytes
        return seed.as_bytes()[idx] as char;
    }

    let iteration = iterations_needed(idx+1, seed.len());

    let len_at_iteration = ((iteration * (iteration + 1)) / 2) + seed.len();
    let reversed_idx = len_at_iteration - 1 - idx;
    let source_idx = (iteration - 1) + reversed_idx;

    solve_password_char(seed, source_idx)
}

fn iterations_needed(idx: usize, seed_len: usize) -> usize {
    //quadratic formula, from (n(n+1))/2 + 2(seed_len) = output_len
    // a = 1. b = 1. c = 2(seed_len-idx).
    // because we know the inputs, we don't have to solve for the lower value of the
    // quadratic formula for our use case. We also know that the input leads to a real
    // solution, so we don't need to verify.

    let c = 2.0 * (seed_len as f64 - idx as f64);
    let discriminant = 1.0 - 4.0 * c;
    let numerator = -1.0 + discriminant.sqrt();
    let quadratic_solution = numerator/2.0;
    quadratic_solution.ceil() as usize
}

