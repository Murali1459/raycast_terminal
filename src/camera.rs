use std::ops::Range;

use crossterm::Command;
use glam::Vec3;

use crate::{
    hittable::{Hittable, Point3},
    pixel::Pixel,
    ray::Ray,
    render::Render,
};

type Color = Vec3;
pub struct Camera<T: Render, H: Hittable> {
    pub image_width: i32,
    image_height: i32,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    pub render_mode: T,
    pub world: Option<H>,
    pub samples_per_pixel: i32,
}

impl<T: Render, H: Hittable> Camera<T, H> {
    pub fn new(aspect_ratio: f32, width: i32, render_mode: T) -> Self {
        let focal_length = 1.0;
        let camera_center = Vec3::ZERO;
        let image_width = width;

        let image_height = i32::max((image_width as f32 / aspect_ratio) as i32, 1);

        let viewport_height = 2.0;
        let viewport_width = viewport_height * (image_width as f32 / image_height as f32);
        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        let pixel_del_u = viewport_u / image_width as f32;
        let pixel_del_v = viewport_v / image_height as f32;

        let viewport_upper_left =
            camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;

        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_del_v + pixel_del_u);

        Self {
            image_width: width,
            center: Point3::new(0.0, 0.0, 0.0),
            pixel00_loc: pixel00_loc,
            pixel_delta_u: pixel_del_u,
            pixel_delta_v: pixel_del_v,
            render_mode,
            image_height,
            world: None,
            samples_per_pixel: 20,
        }
    }

    // NOTE: Here we are doing the fixed points taken from the pixel with constant distance
    // for proper anti_alising we need to use random points, instead of using fixed points
    fn anti_alising(&self, i: i32, j: i32, world: &dyn Hittable) -> Vec<Color> {
        let dist = 1.0 / self.samples_per_pixel as f32;
        let mut p = Vec::new();
        for dj in 0..self.samples_per_pixel {
            for di in 0..self.samples_per_pixel {
                let pixel_center = self.pixel00_loc
                    + ((i as f32 + (di as f32 + 0.5) * dist) * self.pixel_delta_u)
                    + ((j as f32 + (dj as f32 + 0.5) * dist) * self.pixel_delta_v);
                let ray_dir = pixel_center - self.center;
                let r = Ray::new(self.center, ray_dir);
                p.push(self.color(&r, world));
            }
        }
        p
    }

    pub fn render_image(&self) -> Vec<Pixel> {
        if let Some(world) = &self.world {
            let mut image: Vec<Pixel> = Vec::new();
            for j in 0..self.image_height as i32 {
                for i in 0..self.image_width as i32 {
                    let mut pixel = Vec3::new(0.0, 0.0, 0.0);
                    for k in self.anti_alising(i, j, world) {
                        pixel += k;
                    }
                    let pixel_sample_space =
                        1.0 / (self.samples_per_pixel * self.samples_per_pixel) as f32;
                    let pix = pixel * pixel_sample_space;
                    image.push(Pixel::from_vec3(pix));
                }
            }
            return image;
        }
        vec![Pixel::new(0, 0, 0); (self.image_width * self.image_height) as usize]
    }

    fn color(&self, r: &Ray, world: &dyn Hittable) -> Color {
        let range = Range {
            start: 0.0,
            end: f32::INFINITY,
        };

        if let Some(hit) = world.hit(r, range) {
            let color = 0.5 * (hit.normal + Vec3::new(1.0, 1.0, 1.0));
            return color;
        }

        let unit_dir = r.direction.normalize();
        let a = 0.5 * (unit_dir.y + 1.0);
        let color = (1.0 - a) * Vec3::new(1.0, 1.0, 1.0) + a * Vec3::new(0.5, 0.7, 1.0);
        return color;
    }
}

impl<T: Render, H: Hittable> Command for Camera<T, H> {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        self.render_mode
            .render(self.image_width, self.image_height, &self.render_image(), f)
    }
}
