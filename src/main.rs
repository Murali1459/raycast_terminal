use std::io;
use std::io::Write;

use crossterm::QueueableCommand;

use crate::camera::Camera;
use crate::hittable::Point3;
use crate::hittable_list::HittableList;
use crate::hittables::sphere::Sphere;
use crate::render_modes::ppm::PPM;
mod camera;
mod hittable;
mod hittable_list;
mod hittables;
mod pixel;
mod ray;
mod render;
mod render_modes;
mod utility;

fn main() -> io::Result<()> {
    // `size()` is (columns, rows) in terminal cells — not pixel height/width.
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 1200;

    let mut camera: Camera<PPM, HittableList<Sphere>> =
        Camera::new(aspect_ratio, image_width, PPM::new());

    let mut stdout = io::stdout();

    let mut world: HittableList<Sphere> = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));
    camera.world = Some(world);

    camera.samples_per_pixel = 2;

    stdout.queue(camera)?;

    stdout.flush()?;

    Ok(())
}
