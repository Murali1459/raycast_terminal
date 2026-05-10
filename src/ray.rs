use std::ops::Range;

use glam::Vec3;

use crate::{hittable::Hittable, pixel::Pixel};

#[derive(Debug)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self { origin, direction }
    }

    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + t * self.direction
    }

    pub(crate) fn color(&self, world: &dyn Hittable) -> crate::pixel::Pixel {
        let range = Range {
            start: 0.0,
            end: f32::INFINITY,
        };
        if let Some(hit) = world.hit(self, range) {
            let color = 0.5 * (hit.normal + Vec3::new(1.0, 1.0, 1.0));
            return Pixel::from_vec3(color);
        }
        let unit_dir = self.direction.normalize();
        let a = 0.5 * (unit_dir.y + 1.0);
        let color = (1.0 - a) * Vec3::new(1.0, 1.0, 1.0) + a * Vec3::new(0.5, 0.7, 1.0);
        return Pixel::from_vec3(color);
    }

    pub fn is_inside_normal(&self, normal: Vec3) -> bool {
        self.direction.dot(normal) > 0.0
    }
}
