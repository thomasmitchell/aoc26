//use std::ops;

#[derive(PartialEq,Clone,Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32
}

impl Point {
    pub fn new(x: i32, y: i32) -> Point {
        Point{x: x, y: y}
    }
}

impl From<&Vec<f32>> for Point {
    fn from(value: &Vec<f32>) -> Self {
        Self{x: (value[0].round() as i32).clone(), y: (value[1].round() as i32).clone()}
    }
}

impl From<&Point> for Vec<f32> {
    fn from(value: &Point) -> Self {
        vec!(value.x as f32, value.y as f32)
    }
}

/* This stuff was only relevant to my original attempts
impl ops::Add<Point> for Point {
    type Output = Self;
    fn add(self, _rhs: Point) -> Point {
        Point{
            x: self.x + _rhs.x,
            y: self.y + _rhs.y,
        }
    }
}

impl ops::Sub<Point> for Point {
    type Output = Self;
    fn sub(self, _rhs: Point) -> Point {
        Point{
            x: self.x - _rhs.x,
            y: self.y - _rhs.y,
        }
    }
}

impl ops::Div<i32> for Point {
    type Output = Self;
    fn div(self, _rhs: i32) -> Point {
        Point{
            x: self.x/_rhs,
            y: self.y/_rhs,
        }
    }
}

impl ops::Neg for Point {
    type Output = Self;
    fn neg(self) -> Self {
        Point{
            x: -self.x,
            y: -self.y,
        }
    }
}
*/

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}
