use std::str::Chars;
use std::iter::Peekable;

pub trait Button {
    fn push(&self, input: u32) -> u32;
}

//=============
// AppendButton
//=============
pub struct AppendButton {
    to_append: u32
}

impl AppendButton {
    fn new(to_append: u32) -> AppendButton {
        Self{to_append: to_append}
    }
}

impl Button for AppendButton {
    fn push(&self, input: u32) -> u32 {
        input * 10 + self.to_append
    }
}

//===========
// MultButton
//===========
pub struct MultButton {
    mult_by: u32
}

impl MultButton {
    fn new(mult_by: u32) -> MultButton {
        Self{mult_by: mult_by}
    }
}

impl Button for MultButton {
    fn push(&self, input: u32) -> u32 {
        input * self.mult_by
    }
}

//==========
// DivButton
//==========
pub struct DivButton {
    div_by: u32
}

impl DivButton {
    fn new(div_by: u32) -> DivButton {
        Self{div_by: div_by}
    }
}

impl Button for DivButton {
    fn push(&self, input: u32) -> u32 {
        input / self.div_by
    }
}

//==============
// ReplaceButton
//==============
pub struct ReplaceButton {
    from: u32,
    to: u32
}

impl ReplaceButton {
    fn new(from: u32, to: u32) -> ReplaceButton {
        Self{from: from, to: to}
    }
}

impl Button for ReplaceButton {
    fn push(&self, input: u32) -> u32 {
        if self.from == 0 && input == 0 {
            return self.to
        }

        let mut input = input;
        let mut ret: u32 = 0;
        let mut place_mult: u32 = 1;
        while input > 0 {
            let mut digit = input % 10;
            if digit == self.from {
                digit = self.to;
            }
            ret += digit * place_mult;
            input /= 10;
            place_mult *= 10;
        }

        ret
    }
}

//============
// OctalButton
//============
pub struct OctalButton {}

impl OctalButton {
    fn new() -> OctalButton {
        Self{}
    }
}

impl Button for OctalButton {
    fn push(&self, input: u32) -> u32 {
        //https://en.wikipedia.org/wiki/Positional_notation#Base_conversion
        let mut input = input;
        let mut ret: u32 = 0;
        let mut place_mult: u32 = 1;
        while input > 0 {
            let digit = input % 8;
            input /= 8;
            ret += digit * place_mult;
            place_mult *= 10;
        }

        ret
    }
}

//================
// BackspaceButton
//================
struct BackspaceButton {}

impl BackspaceButton {
    fn new() -> BackspaceButton {
        Self{}
    }
}

impl Button for BackspaceButton {
    fn push(&self, input: u32) -> u32 {
        input / 10
    }
}

/*
 * It's 1AM and I am writing a state machine parser instead of using regexes.
 * Why?
 * I'm not really sure. I guess it sounds like more fun?
 */
pub fn parse_button(button_raw: &str) -> Option<Box<dyn Button>> {
    let mut iter = button_raw.chars().peekable();
    if !parse_single_char(&mut iter, '[') {
        return None;
    }

    let ret = parse_instruction(&mut iter);
    if !parse_single_char(&mut iter, ']') {
        return None;
    }

    ret
}

fn parse_instruction(chars: &mut Peekable<Chars>) -> Option<Box<dyn Button>> {
    let char = chars.peek();
    if char.is_none() {
        return None;
    }

    let c = char.unwrap();
    if *c >= '0' && *c <= '9' {
        return parse_numeric_instruction(chars);
    }

    match char.unwrap() {
        '*' => parse_mult_instruction(chars),
        '/' => parse_div_instruction(chars),
        'o' => parse_oct_instruction(chars),
        'b' => parse_bksp_instruction(chars),
        _   => None,
    }
}

fn parse_numeric_instruction(chars: &mut Peekable<Chars>) -> Option<Box<dyn Button>> {
    let digit = parse_digit(chars);

    let char = chars.peek();
    if char.is_none() {
        return None;
    }

    match char.unwrap() {
        ']' => Some(Box::new(AppendButton::new(digit))),
        '-' => parse_replace_instruction(chars, digit),
        _ => None,
    }
}

fn parse_digit(chars: &mut Peekable<Chars>) -> u32 {
    let char = chars.next();
    if char.is_none() {
        println!("no number");
        return 0;
    }

    let c = char.unwrap();
    if c < '0' || c > '9' {
        println!("invalid digit");
        return 0;
    }

    c as u32 - '0' as u32
}

fn parse_mult_instruction(chars: &mut Peekable<Chars>) -> Option<Box<dyn Button>> {
    if !parse_single_char(chars, '*') {
        return None;
    }

    let mult_by = parse_digit(chars);
    Some(Box::new(MultButton::new(mult_by)))
}

fn parse_div_instruction(chars: &mut Peekable<Chars>) -> Option<Box<dyn Button>> {
    if !parse_single_char(chars, '/') {
        return None;
    }

    let div_by = parse_digit(chars);
    Some(Box::new(DivButton::new(div_by)))
}

fn parse_oct_instruction(chars: &mut Peekable<Chars>) -> Option<Box<dyn Button>> {
    for char in "oct".chars() {
        if !parse_single_char(chars, char) {
            return None;
        }
    }

    Some(Box::new(OctalButton::new()))
}

fn parse_bksp_instruction(chars: &mut Peekable<Chars>) -> Option<Box<dyn Button>> {
    for char in "bksp".chars() {
        if !parse_single_char(chars, char) {
            return None;
        }
    }

    Some(Box::new(BackspaceButton::new()))
}

fn parse_replace_instruction(chars: &mut Peekable<Chars>, from: u32) -> Option<Box<dyn Button>> {
    for char in "->".chars() {
        if !parse_single_char(chars, char) {
            return None;
        }
    }

    let to = parse_digit(chars);
    Some(Box::new(ReplaceButton::new(from, to)))
}

fn parse_single_char(chars: &mut Peekable<Chars>, char: char) -> bool {
    let c = chars.next();
    if c.is_none() {
        return false;
    }
    
    c.unwrap() == char
}

