use crate::{SCREEN_SIZE, FRAME_DELAY};

const WALL_MAX_DWELL_TIME: u32 = 200;

pub struct Wall {
    pub wall_col: usize,
    pub hole_row: usize,
    time_to_move: u32,
}

impl Wall {
    pub fn new() -> Wall {
        Wall {
            wall_col : SCREEN_SIZE - 1,
            hole_row : SCREEN_SIZE/2,
            time_to_move : WALL_MAX_DWELL_TIME,
        }
    }

    pub fn next_frame(&mut self) {
        if self.time_to_move < FRAME_DELAY {
            if self.wall_col > 0 {
                self.wall_col -= 1;
            } else {
                self.wall_col = SCREEN_SIZE-1;
            }
            self.time_to_move = WALL_MAX_DWELL_TIME;
        } else {
            self.time_to_move -= FRAME_DELAY;
        }
    }
}