use std::io;
use std::process;
use std::collections::{HashMap, HashSet};
use crate::gaussjordan::GaussJordanMatrix;
use crate::adjacencylist::AdjacencyList;
use crate::location::LocInst;
use crate::point::Point;
use crate::parser::parse_line;

mod location;
mod parser;
mod point;
mod gaussjordan;
mod adjacencylist;

fn main() {
    let input_result = parse_input();
    let (insts, adjacency_list, aliases) = match input_result {
        Ok(result) => result,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    println!("{}", Point::from(solve_for("SHOVEL", &insts, &adjacency_list, &aliases)));
    println!("{}", Point::from(solve_for("X", &insts, &adjacency_list, &aliases)));
}

fn parse_input() -> Result<(HashMap<String, Vec<Box<dyn LocInst>>>, AdjacencyList, HashMap<String, Vec<String>>), Box<dyn std::error::Error>> {
    let mut locations = HashMap::<String, Vec<Box<dyn LocInst>>>::new();
    let mut adjacency_list = AdjacencyList::new();
    let mut aliases = HashMap::<String, Vec<String>>::new();
    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() { continue }
        let inst = parse_line(&line)?;
        let label = inst.label();
        aliases.insert(label.clone(), vec!(label.clone()));
        let deps = inst.deps();
        for dep in &deps {
            adjacency_list.add_edge(&label, &dep);
            aliases.entry(dep.clone())
                .and_modify(|aliases| aliases.push(label.clone()) )
                .or_insert(vec!(label.clone()));
        }

        if deps.len() == 2 {
            adjacency_list.add_edge(&deps[0], &deps[1]);
        }

        locations.entry(label).or_default().push(inst)
    }

    Ok((locations, adjacency_list, aliases))
}

fn solve_for(
    label: &str,
    locations: &HashMap<String, Vec<Box<dyn LocInst>>>,
    adjacency_list: &AdjacencyList,
    aliases: &HashMap<String, Vec<String>>,
) -> Point {
    let mut matrix = GaussJordanMatrix::new(2);
    let potentially_relevant_locations = adjacency_list.recurse_get_connections(&label.to_string()).unwrap();
    let mut seen = HashSet::<String>::new();

    for location in potentially_relevant_locations {
        let labels = aliases.get(&location).unwrap();
        for label in labels {
            if seen.contains(label) {
                continue;
            }

            seen.insert(label.clone());

            let insts = locations.get(label).unwrap();
            for inst in insts {
                matrix.add_equation(inst.equation());
            }
        }
    }

    let solution = matrix.solve();
    Point::from(solution.get(label).unwrap())
}

