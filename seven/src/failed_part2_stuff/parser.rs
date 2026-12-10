use crate::graph;
use crate::point::Point;
use std::str::Split;

pub fn parse_line(line: &String) -> Result<Vec<(String, Box<dyn graph::LocInst>)>, Box<dyn std::error::Error>> {
    let mut tokens = line.split(" ");
    let name = tokens.next().ok_or("no name found")?;
    parse_static_token(&mut tokens, "is")?;

    let next_token = tokens.next()
        .ok_or(format!("unexpected EOL after name `{}'", name))?;

    let loc_inst = match next_token {
        "at" => parse_inst_at(&mut tokens, name),
        "between" => parse_inst_between(&mut tokens, name),
        _ => parse_inst_from(&mut tokens, name, next_token),
    }?;

    Ok(loc_inst)
}

fn parse_static_token(tokens: &mut Split<'_, &str>, token: &str) -> Result<(), Box<dyn std::error::Error>>{
    let found_token = tokens.next().ok_or("unexpected EOL after name")?;
    if found_token != token {
        return Err(format!("expected `{}', got `{}'", token, found_token).into());
    }

    Ok(())
}

type LocInstResult = Result<Vec<(String, Box<dyn graph::LocInst>)>, Box<dyn std::error::Error>>;

fn parse_inst_at(tokens: &mut Split<'_, &str>, name: &str) -> LocInstResult {
    let point = parse_coord(tokens)?;
    Ok(vec!(
        (name.to_string(), graph::LocInstAt::new_boxed(point)),
    ))
}

fn parse_inst_from(tokens: &mut Split<'_, &str>, name: &str, coord_token: &str) -> LocInstResult {
    let point = parse_coord_token(coord_token)?;
    parse_static_token(tokens, "from")?;
    let ref_loc = tokens.next().ok_or("from missing name")?.to_string();
    Ok(vec!(
        (name.to_string(), graph::LocInstFrom::new_boxed(point, ref_loc.clone())),
    ))
}

fn parse_inst_between(tokens: &mut Split<'_, &str>, name: &str) -> LocInstResult {
    let ref_loc1 = tokens.next().ok_or("between missing first name")?.to_string();
    parse_static_token(tokens, "and")?;
    let ref_loc2 = tokens.next().ok_or("between missing second name")?.to_string();
    Ok(vec!(
        (name.to_string(), graph::LocInstBetween::new_boxed(ref_loc1.clone(), ref_loc2.clone())),
    ))
}

fn parse_coord(tokens: &mut Split<'_, &str>) -> Result<Point, Box<dyn std::error::Error>> {
    let coord_token = tokens.next().ok_or("missing coord")?;
    parse_coord_token(coord_token)
}

fn parse_coord_token(token: &str) -> Result<Point, Box<dyn std::error::Error>> {
    let (x_token, y_token) = token.split_once(",").ok_or("invalid coord format")?;
    let x = x_token.parse::<i32>()?;
    let y = y_token.parse::<i32>()?;

    Ok(Point::new(x, y))
}
