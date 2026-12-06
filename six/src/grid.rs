pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize
}

impl<T> Grid<T> {
    pub fn new() -> Grid<T> {
        Grid{cells: Vec::new(), width: 0, height: 0}
    }

    pub fn append_row(&mut self, mut row: Vec<T>) {
        if self.width > 0 && row.len() != self.width {
            panic!("Unmatched row lengths")
        }

        self.width = row.len();
        self.height += 1;
        self.cells.append(&mut row);
    }

    pub fn get(&self, point: &Point) -> &T {
        if !self.in_bounds(point) {
            panic!("point not in bounds");
        }
        &(self.cells[(point.y as usize)*self.width+(point.x as usize)])
    }

    pub fn in_bounds(&self, point: &Point) -> bool {
        point.x >= 0 &&
            point.y >= 0 &&
            (point.x as usize) < self.width &&
            (point.y as usize) < self.height
    }

    #[allow(dead_code)]
    pub fn cells(&self) -> &Vec<T> {
        &self.cells
    }

    pub fn last_row(&self) -> &[T] {
        &self.cells[self.cells.len()-self.width..]
    }

    #[allow(dead_code)]
    pub fn width(&self) -> usize {
        self.width
    }

    #[allow(dead_code)]
    pub fn height(&self) -> usize {
        self.height
    }

    pub fn center_point(&self) -> Point {
        Point::new(self.width as i32/2, self.height as i32/2)
    }

}

impl<T> Grid<T>
where T: PartialEq {
    pub fn find_coord(&self, target: &T) -> Option<Point> {
        for (pos, item) in self.cells.iter().enumerate() {
            if *item != *target {
                continue
            }

            return Some(
                Point::new(
                    (pos%self.width) as i32,
                    (pos/self.width) as i32,
                )
            )
        }
        None
    }
}

#[derive(PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32
}

impl Point {
    pub fn new(x: i32, y: i32) -> Point {
        Point{x: x, y: y}
    }

    pub fn translate(&mut self, x: i32, y: i32) {
        self.x += x;
        self.y += y;
    }

    pub fn rotate_90(&mut self) {
        let tmp_x = self.x;
        self.x = self.y;
        self.y = -tmp_x;
    }

    pub fn mirror_x(&mut self, over_x: i32) {
        self.x -= over_x;
        self.x = -self.x;
        self.x += over_x;
    }
}

