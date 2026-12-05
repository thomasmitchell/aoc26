use std::io;
use std::process;
use std::collections::HashSet;
use crate::button::{Button, parse_button};

mod button;

fn main() {
    let input_result = parse_input();
    let buttons = match input_result {
        Ok(buttons) => buttons,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    println!("{}", part1(&buttons));
    println!("{}", part2(&buttons));
}

fn parse_input() -> Result<Vec<Box<dyn Button>>, Box<dyn std::error::Error>> {
    let mut buttons_raw = "".to_string();
    for line in io::stdin().lines() {
        let line = line?;
        if !line.is_empty() {
            buttons_raw = line;
            break;
        }
    }

    let mut ret = Vec::new();
    for inst_raw in buttons_raw.split(' ') {
        match parse_button(inst_raw) {
            Some(button) => ret.push(button),
            None => {},
        }
    }

    Ok(ret)
}

fn part1(buttons: &Vec<Box<dyn Button>>) -> u32 {
    let mut possible_numbers = HashSet::<u32>::new();
    
    calc_button_perms_limited_presses(
        buttons,
        &mut possible_numbers,
        0,
        0,
        3,
    );

    possible_numbers.into_iter().fold(0, |acc, x| acc + x)
}

fn calc_button_perms_limited_presses(
    buttons: &Vec<Box<dyn Button>>,
    final_acc: &mut HashSet<u32>,
    acc: u32,
    depth: u32,
    max_depth: u32,
) {
    final_acc.insert(acc);
    if depth == max_depth {
        return
    }

    for button in buttons {
        calc_button_perms_limited_presses(
            buttons,
            final_acc,
            button.push(acc),
            depth + 1,
            max_depth,
        );
    }
}

fn part2(buttons: &Vec<Box<dyn Button>>) -> u32 {
    let mut possible_numbers = HashSet::<u32>::new();
    
    calc_button_perms_limited_value(
        buttons,
        &mut possible_numbers,
        0,
        9999,
    );

    possible_numbers.into_iter().fold(0, |acc, x| acc + x)
}

fn calc_button_perms_limited_value(
    buttons: &Vec<Box<dyn Button>>,
    final_acc: &mut HashSet<u32>,
    acc: u32,
    max_value: u32,
) {
    if acc > max_value || final_acc.get(&acc).is_some() {
        return;
    }

    final_acc.insert(acc);

    for button in buttons {
        calc_button_perms_limited_value(
            buttons,
            final_acc,
            button.push(acc),
            max_value,
        );
    }
}
