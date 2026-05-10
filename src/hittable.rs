use std::ops::Range;

use glam::Vec3;

use crate::ray::Ray;

pub type Point3 = Vec3;

pub struct HitRecord {
    p: Point3,
    pub normal: Vec3,
    pub t: f32,
    front_face: bool,
}

impl HitRecord {
    pub fn new(p: Point3, normal: Vec3, t: f32) -> Self {
        Self {
            p,
            normal,
            t,
            front_face: false,
        }
    }

    pub fn set_face_normal(&mut self, r: &Ray, normal: Vec3) {
        self.front_face = !r.is_inside_normal(normal);
        self.normal = if self.front_face {
            normal
        } else {
            -1.0 * normal
        }
    }
}

pub trait Hittable {
    fn hit(&self, r: &Ray, range: Range<f32>) -> Option<HitRecord>;
}
