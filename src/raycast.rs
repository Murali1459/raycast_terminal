use glam::Vec3;

use crate::{
    hittable::{Hittable, Point3},
    hittable_list::HittableList,
    hittables::sphere::Sphere,
    pixel::Pixel,
    ray::Ray,
};

pub fn create_image(image_width: i32, image_height: i32) -> Vec<Pixel> {
    // Camera
    let focal_length = 1.0;
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (image_width as f32 / image_height as f32);
    let camera_center = Vec3::ZERO;

    let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

    let pixel_del_u = viewport_u / image_width as f32;
    let pixel_del_v = viewport_v / image_height as f32;

    let viewport_upper_left =
        camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;

    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_del_v + pixel_del_u);

    let mut world = HittableList::<Sphere>::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    let mut image: Vec<Pixel> = Vec::new();
    for j in 0..image_height as i32 {
        for i in 0..image_width as i32 {
            let pixel_center = pixel00_loc + (i as f32 * pixel_del_u) + (j as f32 * pixel_del_v);
            let ray_dir = pixel_center - camera_center;
            let ray: Ray = Ray::new(camera_center, ray_dir);
            let pix: Pixel = ray.color(&world);
            image.push(pix);
        }
    }
    image
}
