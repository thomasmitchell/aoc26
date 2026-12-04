use std::io;
use std::process;
use std::cmp;

struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize
}

impl<T> Grid<T> where {
    pub fn new() -> Grid<T> {
        Grid{cells: Vec::new(), width: 0, height: 0}
    }

    pub fn append_row(&mut self, row: &mut Vec<T>) {
        if self.width > 0 && row.len() != self.width {
            panic!("Unmatched row lengths")
        }

        self.width = row.len();
        self.height += 1;
        self.cells.append(row)
    }

    pub fn get(&self, point: &Point) -> &T {
        &(self.cells[point.y*self.width+point.x])
    }

    pub fn in_bounds(&self, point: &Point) -> bool {
        return point.x < self.width &&
            point.y < self.height
    }
}

struct Point {
    x: usize,
    y: usize
}

impl Point {
    pub fn new(x: usize, y: usize) -> Point {
        Point{x: x, y: y}
    }
}

fn main() {
    let input_result = parse_input();
    let grid = match input_result {
        Ok(grid) => grid,
        Err(error) => {
            println!("{}", error);
            process::exit(1);
        }
    };

    println!("{:?}", part1(&grid));
    println!("{:?}", part2(&grid));
}

    
fn parse_input() -> Result<Grid<bool>, Box<dyn std::error::Error>> {
    let mut grid = Grid::<bool>::new();
    for line in io::stdin().lines() {
        let line = line?;
        if line.is_empty() { continue }

        let mut row = text_row_to_bools(line);
        grid.append_row(&mut row);
    }

    Ok(grid)
}

fn text_row_to_bools(row: String) -> Vec<bool> {
    row.chars().map(|x| x == '#').collect()
}

fn part1(grid: &Grid<bool>) -> u32 {
    let mut count_squares: u32 = 0;
    for row in 0..grid.height {
        for col in 0..grid.width - 1 {
            let point1 = Point::new(col, row);
            if !*grid.get(&point1) {
                continue
            }

            for col2 in col+1..cmp::min(grid.width, col+grid.height-row) {
                let point2 = Point::new(col2, row);
                if !*grid.get(&point2) { continue }

                if check_square(grid, &point1, &point2) {
                    count_squares += 1;
                }
            }
        }
    }

    count_squares
}

fn part2(grid: &Grid<bool>) -> u32 {
    let mut count_squares: u32 = 0;
    for row in 0..grid.height {
        for col in 0..grid.width - 1 {
            let point1 = Point::new(col, row);
            if !*grid.get(&point1) { continue }

            count_squares += find_squares_from_pivot(grid, &point1)
        }
    }

    count_squares
}

fn find_squares_from_pivot(grid: &Grid<bool>, pivot: &Point) -> u32 {
    let mut count_squares: u32 = 0;

    //Because we're only considering clockwise rotations less than 90 degrees for squares...
    //...we only need to look down as far as we can look left
    for y2 in pivot.y..cmp::min(grid.height, pivot.y+pivot.x+1) {
        //...and we only need to look right as far as we can look down
        for x2 in pivot.x+1..cmp::min(grid.width, pivot.x+grid.height-pivot.y) {
            let point2 = Point::new(x2, y2);
            if !*grid.get(&point2) { continue }

            if check_square(grid, &pivot, &point2) {
                count_squares += 1;
            }
        }
    }
    count_squares
}

//point2.x must not be less (west-er) than point1.x
//point2.y must not be less (north-er) than point1.y
fn check_square(grid: &Grid<bool>, point1: &Point, point2: &Point) -> bool {
    let x_diff = point2.x-point1.x;
    let y_diff = point2.y-point1.y;

    //Make sure clockwise rotation won't put our target x coord below 0
    if y_diff>point1.x {
        return false;
    }

    let point3 = Point{
        x: point1.x - y_diff,
        y: point1.y + x_diff,
    };
    let point4 = Point{
        x: point2.x - y_diff,
        y: point2.y + x_diff,
    };
    
    grid.in_bounds(&point3) && grid.in_bounds(&point4) &&
        *(grid.get(&point3)) && *(grid.get(&point4))
}

