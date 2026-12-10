use std::collections::{HashMap};
use crate::point::Point;

pub type LocGraph = HashMap<String, Vec<Box<dyn LocInst>>>;

pub struct LocGraphResolver<'a> {
    g: &'a LocGraph,
    visited: Vec<String>,
}

impl<'a> LocGraphResolver<'a> {
    pub fn new(g: &'a LocGraph) -> Self {
        Self{g: g, visited: Vec::new()}
    }

    pub fn resolve(&mut self, loc: &String) -> Option<Point>{
        print!("{}: ", loc);
        if self.visited.contains(loc) {
            return None
        }

        self.visited.push(loc.clone());
        'outer: for inst in self.g.get(loc)? {
            for rf in inst.refs() {
                if self.visited.contains(&rf) {
                    continue 'outer
                }
            }

            let res = inst.resolve(self);
            if res.is_some() {
                return res;
            }
        }

        println!("rollback");
        self.visited.pop();
        None
    }
}


pub trait LocInst {
    fn resolve(&self, r: &mut LocGraphResolver) -> Option<Point>;
    fn refs(&self) -> Vec<String>;
}

pub struct LocInstAt {
    point: Point
}


impl LocInstAt {
    pub fn new_boxed(point: Point) -> Box<dyn LocInst> {
        Box::new(Self{ point: point })
    }
}

impl LocInst for LocInstAt {
    fn resolve(&self, _: &mut LocGraphResolver) -> Option<Point> {
        println!("at {}", self.point);
        Some(self.point.clone())
    }

    fn refs(&self) -> Vec<String> { vec!() }
}

pub struct LocInstFrom {
    vector: Point,
    ref_loc: String,
}

impl LocInstFrom {
    pub fn new_boxed(vector: Point, ref_loc: String) -> Box<dyn LocInst> {
        Box::new(Self{ vector: vector, ref_loc: ref_loc })
    }
}

impl LocInst for LocInstFrom {
    fn resolve(&self, r: &mut LocGraphResolver) -> Option<Point> {
        println!("{} from {}", self.vector, self.ref_loc);
        Some(r.resolve(&self.ref_loc)? + self.vector)
    }

    fn refs(&self) -> Vec<String> {
        vec!(self.ref_loc.clone())
    }
}

pub struct LocInstBetween {
    ref_loc1: String,
    ref_loc2: String,
}

impl LocInstBetween {
    pub fn new_boxed(ref_loc1: String, ref_loc2: String) -> Box<dyn LocInst> {
        Box::new(Self{ ref_loc1: ref_loc1, ref_loc2: ref_loc2 })
    }
}

impl LocInst for LocInstBetween {
    fn resolve(&self, r: &mut LocGraphResolver) -> Option<Point> {
        println!("between {} and {}", self.ref_loc1, self.ref_loc2);
        let ref_point1 = r.resolve(&self.ref_loc1)?;
        let ref_point2 = r.resolve(&self.ref_loc2)?;
        Some((ref_point1 + ref_point2) / 2)
    }

    fn refs(&self) -> Vec<String> {
        vec!(self.ref_loc1.clone(), self.ref_loc2.clone())
    }
}

