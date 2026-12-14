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
// use embedded_hal::digital::InputPin;
use embedded_hal::delay::DelayNs;
use panic_rtt_target as _;
use rtt_target::rtt_init_print;

const SCREEN_SIZE: usize = 5;
const FRAME_DELAY: u32 = 5;

#[entry]
fn main() -> ! {
    rtt_init_print!();

    let board = Board::take().unwrap();
    // let mut btn_a = board.buttons.button_a;
    let mut display = Display::new(board.display_pins);
    let mut timer = timer::Timer::new(board.TIMER0);

    let mut wall = Wall::new();
    let mut bird = Bird::new();
    let mut frame = Frame::new();

    bird.spawn(&mut frame);

    loop {
        bird.next_frame();
        wall.next_frame();
        frame.next_frame(&bird, &wall);

        display.show(&mut timer, frame.matrix, 10);
        timer.delay_ms(FRAME_DELAY);
    }
}   