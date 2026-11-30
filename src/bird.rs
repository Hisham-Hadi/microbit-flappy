use crate::frame::Frame;
use crate::{FRAME_DELAY, SCREEN_SIZE};

const BIRD_MAX_FLOAT_TIME: u32 = 100;

pub struct Bird {
    pub bird_row: usize,
    time_to_fall: u32,
}

impl Bird {
    pub fn new() -> Bird {
        Bird { 
            bird_row: SCREEN_SIZE/2,
            time_to_fall: BIRD_MAX_FLOAT_TIME,
        }
    }

    pub fn spawn(&self, frame: &mut Frame) {
        frame.matrix[self.bird_row][1] = 1;
    }

    pub fn next_frame(&mut self) {
        if self.time_to_fall < FRAME_DELAY {
            if self.bird_row < SCREEN_SIZE-1 {
                self.bird_row += 1;
                self.time_to_fall = BIRD_MAX_FLOAT_TIME;
            } else {
                // game over
            }
        } else {
            self.time_to_fall -= FRAME_DELAY;
        } 
    }
}