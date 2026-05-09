use glam::Vec3;

use crate::pixel::Pixel;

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

    pub(crate) fn color(&self) -> crate::pixel::Pixel {
        if self.hit_sphere(Vec3::new(0.0, 0.0, -5.0), 0.9) {
            return Pixel::from_vec3(Vec3::new(1.0, 0.0, 0.0));
        }
        let unit_dir = self.direction.normalize();
        let a = 0.5 * (unit_dir.y + 1.0);
        let color = (1.0 - a) * Vec3::new(1.0, 1.0, 1.0) + a * Vec3::new(0.5, 0.7, 1.0);
        return Pixel::from_vec3(color);
    }

    fn hit_sphere(&self, centre: Vec3, raidus: f32) -> bool {
        let oc = centre - self.origin;
        let a = self.direction.dot(self.direction);
        let b = -2.0 * self.direction.dot(oc);
        let c = oc.dot(oc) - raidus * raidus;
        let discriminant = b * b - 4.0 * a * c;
        discriminant >= 0.0
    }
}
