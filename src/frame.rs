use crate::bird::Bird;
use crate::wall::Wall;
use crate::SCREEN_SIZE;

pub struct Frame {
    pub matrix: [[u8; SCREEN_SIZE]; SCREEN_SIZE]
}

impl Frame {
    pub fn new() -> Frame {
        Frame { matrix: [[0; SCREEN_SIZE]; SCREEN_SIZE] }
    }

    pub fn next_frame(&mut self, bird: &Bird, wall: &Wall) {
        let mut new_frame = [[0; SCREEN_SIZE]; SCREEN_SIZE];
        for i in 0..SCREEN_SIZE {
            new_frame[i][wall.wall_col] = 1;
        }
        new_frame[wall.hole_row][wall.wall_col] = 0;
        new_frame[bird.bird_row][1] = 1;
        self.matrix = new_frame;
    }
}