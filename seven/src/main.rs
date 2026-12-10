use std::io;
use std::process;
use crate::gaussjordan::GaussJordanMatrix;
use crate::point::Point;
use crate::parser::parse_line;

mod location;
mod parser;
mod point;
mod gaussjordan;

fn main() {
    let input_result = parse_input();
    let mut gauss_jordan_matrix = match input_result {
        Ok(matrix) => matrix,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    let solution = gauss_jordan_matrix.solve();
    println!("{}", Point::from(&solution["SHOVEL"]));
    println!("{}", Point::from(&solution["X"]));
}

fn parse_input() -> Result<GaussJordanMatrix, Box<dyn std::error::Error>> {
    let mut matrix = GaussJordanMatrix::new(2);
    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() { continue }
        let inst = parse_line(&line)?;
        matrix.add_equation(inst.equation());
    }

    Ok(matrix)
}

