use crate::point::Point;
use crate::gaussjordan::{GaussJordanEquation, Coefficient};

pub trait LocInst {
    //For each type of location instruction, we want to express it as
    // a linear equation.
    // For Gauss Jordan, we want it to be in the form of
    // every variable with their respective coefficient on the lhs,
    // and the relevant coordinate on the right hand side.
    fn equation(&self) -> GaussJordanEquation;

    fn deps(&self) -> Vec<String>;
    
    fn label(&self) -> String;
}

pub struct LocInstAt {
    label: String,
    point: Point
}


impl LocInstAt {
    pub fn new_boxed(label: String, point: Point) -> Box<dyn LocInst> {
        Box::new(Self{ label: label, point: point })
    }
}

impl LocInst for LocInstAt {
    fn equation(&self) -> GaussJordanEquation {
        // A = X
        GaussJordanEquation::new(
            vec!(Coefficient::new(self.label.clone(), 1.0)),
            (&self.point).into(),
        )
    }

    fn deps(&self) -> Vec<String> {
        return vec!()
    }

    fn label(&self) -> String { self.label.clone() }
}

pub struct LocInstFrom {
    label: String,
    vector: Point,
    ref_loc: String,
}

impl LocInstFrom {
    pub fn new_boxed(label: String, vector: Point, ref_loc: String) -> Box<dyn LocInst> {
        Box::new(Self{ label: label, vector: vector, ref_loc: ref_loc })
    }
}

impl LocInst for LocInstFrom {
    fn equation(&self) -> GaussJordanEquation {
        //    A = B + X
        // -> A - B = X
        GaussJordanEquation::new(
            vec!(
                Coefficient::new(self.label.clone(), 1.0),
                Coefficient::new(self.ref_loc.clone(), -1.0),
            ),
            (&self.vector).into(),
        )
    }

    fn deps(&self) -> Vec<String> {
        return vec!(self.ref_loc.clone())
    }

    fn label(&self) -> String { self.label.clone() }
}

pub struct LocInstBetween {
    label: String,
    ref_loc1: String,
    ref_loc2: String,
}

impl LocInstBetween {
    pub fn new_boxed(label: String, ref_loc1: String, ref_loc2: String) -> Box<dyn LocInst> {
        Box::new(Self{ label: label, ref_loc1: ref_loc1, ref_loc2: ref_loc2 })
    }
}

impl LocInst for LocInstBetween {
    fn equation(&self) -> GaussJordanEquation {
        //    A = (B + C) / 2
        // -> 2A = B + C
        // -> 2A - B = C
        // -> 2A - B - C = (0, 0)
        // -> A - 0.5B - 0.5C = (0, 0)
        GaussJordanEquation::new(
            vec!(
                Coefficient::new(self.label.clone(), 1.0),
                Coefficient::new(self.ref_loc1.clone(), -0.5),
                Coefficient::new(self.ref_loc2.clone(), -0.5),
            ),
            vec!(0.0, 0.0),
        )
    }

    fn deps(&self) -> Vec<String> {
        return vec!(self.ref_loc1.clone(), self.ref_loc2.clone())
    }

    fn label(&self) -> String { self.label.clone() }
}

