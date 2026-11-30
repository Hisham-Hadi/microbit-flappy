#![no_main]
#![no_std]

mod bird;
mod frame;
mod wall;

use bird::Bird;
use frame::Frame;
use wall::Wall;

use cortex_m_rt::entry;
use microbit::{board::Board, display::blocking::Display};
use microbit::hal::timer;
use embedded_hal::digital::InputPin;
use embedded_hal::delay::DelayNs;
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

const SCREEN_SIZE: usize = 5;
const BIRD_MAX_FLOAT_TIME: u32 = 100;
const FRAME_DELAY: u32 = 10;

struct Wall {
    wall_col: usize,
    hole_row: usize,
}

impl Wall {
    fn new() -> Wall {
        Wall {
            wall_col : SCREEN_SIZE - 1,
            hole_row : SCREEN_SIZE/2,
        }
    }
}

struct Frame {
    matrix: [[u8; SCREEN_SIZE]; SCREEN_SIZE]
}

impl Frame {
    fn new() -> Frame {
        Frame { matrix: [[0; SCREEN_SIZE]; SCREEN_SIZE] }
    }

    fn next_frame(&mut self, bird: &Bird, wall: &Wall) {
        let mut new_frame = [[0; SCREEN_SIZE]; SCREEN_SIZE];
        for i in 0..SCREEN_SIZE {
            new_frame[i][wall.wall_col] = 1;
        }
        new_frame[wall.hole_row][wall.wall_col] = 0;
        new_frame[bird.bird_row][1] = 1;
        self.matrix = new_frame;
    }
}

struct Bird {
    bird_row: usize,
    time_to_fall: u32,
}

impl Bird {
    fn new() -> Bird {
        Bird { 
            bird_row: SCREEN_SIZE/2,
            time_to_fall: BIRD_MAX_FLOAT_TIME,
        }
    }

    fn spawn(&self, frame: &mut Frame) {
        frame.matrix[self.bird_row][1] = 1;
    }

    fn next_frame(&mut self) {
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

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let board = Board::take().unwrap();
    let mut btn_a = board.buttons.button_a;
    let mut display = Display::new(board.display_pins);
    let mut timer = timer::Timer::new(board.TIMER0);

    let wall = Wall::new();
    let mut bird = Bird::new();
    let mut frame = Frame::new();

    bird.spawn(&mut frame);

    loop {
        bird.next_frame();
        frame.next_frame(&bird, &wall);

        display.show(&mut timer, frame.matrix, 100);
        timer.delay_ms(FRAME_DELAY);
    }
}   