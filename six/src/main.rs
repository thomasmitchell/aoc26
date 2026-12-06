use std::io;
use std::process;
use std::collections::{HashMap, HashSet};
use crate::grid::{Grid, Point};

mod grid;

fn main() {
    let input_result = parse_input();
    let g = match input_result {
        Ok(g) => g,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    println!("{}", part1(&g));
    let p2_point = part2(&g);
    println!("{},{}", p2_point.x, p2_point.y);
}

fn parse_input() -> Result<Grid<u32>, Box<dyn std::error::Error>> {
    let mut graph = HashMap::new();
    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() { continue }
        let (light_id, instructions) = parse_line(line)?;
        graph_connections(&mut graph, light_id, instructions);
    }

    Ok(build_grid(&graph))
}

fn graph_connections(graph: &mut HashMap<u32, HashSet<u32>>, light_id: u32, instructions: HashSet<u32>) {
    //insert mirrored connections
    for inst in instructions.iter().clone() {
        if !graph.contains_key(&inst) {
            let mut new_hashset = HashSet::new();
            new_hashset.insert(light_id);
            graph.insert(*inst, new_hashset);
        } else {
            graph.get_mut(inst).unwrap().insert(light_id);
        }
    }

    //insert given connections
    if !graph.contains_key(&light_id) {
        graph.insert(light_id, instructions);
    } else {
        let existing_instructions = graph.get_mut(&light_id).unwrap();
        for inst in instructions.iter().clone() {
            existing_instructions.insert(*inst);
        }
    }
}

fn build_grid(graph: &HashMap<u32, HashSet<u32>>) -> Grid<u32> {
    let mut ret = Grid::<u32>::new();
    let mut cursor: u32 = 0;
    let mut seen_lights = HashSet::<u32>::new();

    //get a first row by picking any corner and then following along the side
    //direction doesn't matter, because we don't have any directional info
    for (light, connections) in graph {
        if connections.len() == 2 {
            cursor = *light;
            break;
        }
    }
    ret.append_row(build_first_grid_line(&graph, &mut seen_lights, cursor));

    //get each subsequent row by using the previous row and for each item in it, get the
    //connected item that hasn't gone into the grid yet
    for _ in 1..graph.len().isqrt() {
        ret.append_row(
            build_grid_line(&graph, &mut seen_lights, ret.last_row())
        );
    }

    ret
}

fn build_first_grid_line(
    graph: &HashMap<u32, HashSet<u32>>,
    seen_lights: &mut HashSet<u32>,
    first_light: u32,
) -> Vec<u32> {
    let mut ret = Vec::<u32>::new();
    let mut cursor = first_light;
    ret.push(cursor);
    seen_lights.insert(cursor);

    'outer: loop {
        let connections = graph.get(&cursor).unwrap();
        for connection in connections {
            if seen_lights.contains(connection) {
                continue
            }

            let unseen_by = graph.get(connection).unwrap().iter()
                .filter(|x| !seen_lights.contains(*x) )
                .count();

            if unseen_by > 2 {
                continue
            }

            cursor = *connection;
            seen_lights.insert(cursor);
            ret.push(cursor);

            //we have reached the opposite edge
            if unseen_by <= 1 {
                break 'outer
            }
            
            break
        }

    }

    ret
}

fn build_grid_line(
    graph: &HashMap<u32, HashSet<u32>>,
    seen_lights: &mut HashSet<u32>,
    last_line: &[u32],
) -> Vec<u32> {
    let mut ret = Vec::new();
    for light in last_line {
        for connection in graph.get(light).unwrap() {
            if seen_lights.contains(connection) {
                continue
            }

            ret.push(*connection);
            seen_lights.insert(*connection);
            break
        }
    }

    ret
}

fn parse_line(line: String) -> Result<(u32, HashSet<u32>), Box<dyn std::error::Error>> {
    let mut connections = HashSet::new();
    let (light_id, connections_spec) =
        line.split_once("-")
        .ok_or("No `-' in instruction")?;

    for connection in connections_spec.split(",") {
        connections.insert(connection.parse::<u32>()?);
    }

    if connections.is_empty() {
        return Err("no `,' in instruction".into());
    }

    Ok((light_id.parse::<u32>()?, connections))
}

fn part1(g: &Grid<u32>) -> u32 {
    *g.get(&g.center_point())
}

/*
 * original day 6 part 1 solution - didn't construct the grid, so didn't
 * extend to part 2
fn part1(graph: &HashMap<u32, HashSet<u32>>) -> u32 {
    let side_length = graph.len().isqrt();
    assert!(side_length % 2 == 1, "side length of square must be odd");
    if graph.len() == 1 {
        return *graph.keys().next().unwrap();
    }

    let mut cursor: u32 = 0;
    let mut seen_lights = HashSet::<u32>::new();

    //find a corner and bootstrap the algorithm
    for (light, connections) in graph {
        if connections.len() == 2 {
            cursor = *light;
            seen_lights.insert(*light);
            break;
        }
    }

    //whenever you leave a light, mark the lights it was connected to as seen.
    //only go to a light that hasn't been seen before, and has been seen by two
    //of its connected lights.
    //
    //would normally do this an amount of times equal to the side length to get to the
    //center, but we visited the corner as part of the bootstrap, so -1.
    for _ in 0..side_length-1 {
        let connections = graph.get(&cursor).unwrap();
        for connection in connections {
            if seen_lights.contains(connection) {
                continue
            }

            let unseen_by = graph.get(connection).unwrap().iter()
                .filter(|x| !seen_lights.contains(*x) )
                .count();

            if unseen_by != 2 {
                continue;
            }

            cursor = *connection;
            break;
        }

        connections.iter().for_each(|x| { seen_lights.insert(*x); });
    }
    
    cursor
}
*/

fn part2(g: &Grid<u32>) -> Point {
    //should make the target num and coord args to the program, but I don't want to
    //write another parser for that. so hard coded and recompile lol.
    let desired_point1 = Point::new(47, 30);
    let target_num = 2026;
    //The points outline a triangle. If the grid orientation is correct,
    // '1' should be northmost; '2' should be westmost and southmost
    let mut point1 = g.find_coord(&1).unwrap();
    let mut point2 = g.find_coord(&2).unwrap();
    let mut point3 = g.find_coord(&3).unwrap();
    let mut target = g.find_coord(&target_num).unwrap();

    //rotate until point 1 is northmost and point 2 is southmost
    loop {
        if point1.y <= point2.y && point1.y <= point3.y &&
            point2.y >= point1.y && point2.y >= point3.y {
            break
        }

        for point in [
            &mut point1,
            &mut point2,
            &mut point3,
            &mut target,
        ] {
            point.rotate_90();
        }
    }

    //flip horizontally if our grid has ended up backwards
    // in the general case, we'd have to calc cross product to determine
    // triangle winding order. But because of the specific triangle,
    // we can simply check if point 2 and 3 are east and west respectively.
    if point2.x > point3.x {
        for point in [&mut point1, &mut target] {
            point.mirror_x(g.center_point().x);
        }
    }

    //translate to desired coordinate system
    target.translate(desired_point1.x-point1.x, desired_point1.y-point1.y);
    target
}
