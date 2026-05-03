use std::io::Write;
use std::thread::sleep;
use std::{io, time::Duration};

use crossterm::{
    QueueableCommand,
    terminal::{disable_raw_mode, enable_raw_mode, size},
};

use crate::tgp::Tgp;

mod tgp;

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    // `size()` is (columns, rows) in terminal cells — not pixel height/width.
    let (cols, rows) = size().unwrap();

    let mut t = Tgp::new();
    t.add_cdate('f', "24".to_string());
    t.add_cdate('a', "T".to_string());
    // s,v = source bitmap width/height in pixels (here one pixel sample per cell for payload size).
    t.add_cdate('s', format!("{cols}"));
    t.add_cdate('v', format!("{rows}"));
    // c,r = placement size in cells; Kitty scales the image to this rectangle (see graphics-protocol).
    t.add_cdate('c', format!("{cols}"));
    t.add_cdate('r', format!("{rows}"));

    let mut stdout = io::stdout();

    let frames = 1000.0;
    for i in 1..frames as i32 {
        t.payload =
            vec![(lerp(0.0, 255.0, i as f32 / frames)).ceil() as u8; (cols * rows * 3) as usize];
        stdout.queue(&t)?;
        stdout.flush()?;
        sleep(Duration::from_millis(16));
    }
    disable_raw_mode()?;
    Ok(())
}

fn lerp(v0: f32, v1: f32, t: f32) -> f32 {
    return (1.0 - t) * v0 + t * v1;
}
