use std::io;
use std::io::Write;

use crossterm::QueueableCommand;

use crate::raycast::create_image;
use crate::render_modes::ppm::PPM;
use crate::renderer::Renderer;
mod hittable;
mod hittable_list;
mod hittables;
mod pixel;
mod ray;
mod raycast;
mod render;
mod render_modes;
mod renderer;
mod utility;

fn main() -> io::Result<()> {
    // `size()` is (columns, rows) in terminal cells — not pixel height/width.
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 1200;
    let image_height = i32::max((image_width as f32 / aspect_ratio) as i32, 1);

    let mut t = Renderer::new(PPM::new(image_width, image_height));

    let mut stdout = io::stdout();

    t.pixels = create_image(image_width, image_height);
    stdout.queue(&t)?;
    stdout.flush()?;

    Ok(())
}
