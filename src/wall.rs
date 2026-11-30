use crate::SCREEN_SIZE;

pub struct Wall {
    pub wall_col: usize,
    pub hole_row: usize,
}

impl Wall {
    pub fn new() -> Wall {
        Wall {
            wall_col : SCREEN_SIZE - 1,
            hole_row : SCREEN_SIZE/2,
        }
    }
}