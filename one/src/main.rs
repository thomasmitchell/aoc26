use anyhow::Result;
use std::io;
use std::process;

struct NumCount {
    num: u32,
    count: u32,
}

impl NumCount {
    pub fn new(num: u32) -> Self {
        Self{num: num, count: 0}
    }

    pub fn inc_count(&mut self) {
        self.count += 1;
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

    let answer = part2(input);
    println!("{:?}", answer);
}

fn parse_input() -> Result<Vec<u32>> {
    let mut ret = Vec::new();
    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }

        ret.push(line.parse::<u32>()?);
    }

    Ok(ret)
}

fn count_occurrences(input: Vec<u32>) -> [NumCount; 1000] {
    //Max number in input is three digits
    let mut counts: [NumCount; 1000] = core::array::from_fn(|i| NumCount::new(i as u32));
    for num in input {
        counts[num as usize].inc_count();
    }

    //sort ascending
    counts.sort_by(|a, b|
        a.count.cmp(&b.count)
            .then(a.num.cmp(&b.num))
    );
    counts
}

fn part1(input: Vec<u32>) -> u32 {
    let counts = count_occurrences(input);
    counts[counts.len()-3..counts.len()].iter()
        .fold(1 as u32, |acc, x| acc * x.num )
}

fn part2(input: Vec<u32>) -> u32 {
    let counts = count_occurrences(input);

    //find first non-zero
    let first_found = counts.partition_point(|x| x.count == 0);
    counts[first_found..first_found+3].iter()
        .fold(1 as u32, |acc, x| acc * x.num )
}
