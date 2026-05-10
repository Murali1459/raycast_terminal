use std::ops::Range;

use crate::{
    hittable::{HitRecord, Hittable, Point3},
    ray::Ray,
    utility::surround,
};

pub struct Sphere {
    center: Point3,
    radius: f32,
}

impl Sphere {
    pub fn new(center: Point3, radius: f32) -> Self {
        Sphere { center, radius }
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, range: Range<f32>) -> Option<crate::hittable::HitRecord> {
        let oc = self.center - r.origin;
        let a = r.direction.length_squared();
        let h = r.direction.dot(oc);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = h * h - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();
        let mut root = (h - sqrtd) / a;
        if !surround(&range, root) {
            root = (h + sqrtd) / a;
            if !surround(&range, root) {
                return None;
            }
        }
        let t = root;
        let p = r.at(root);
        let outward_normal = (p - self.center) / self.radius;
        let mut hit_record = HitRecord::new(p, outward_normal, t);
        hit_record.set_face_normal(r, outward_normal);
        return Some(hit_record);
    }
}
