use std::ops::Range;

use crate::{
    hittable::{self, HitRecord, Hittable},
    ray::Ray,
};

#[derive(Debug)]
pub struct HittableList<T: Hittable> {
    hittables: Vec<T>,
}

impl<T: Hittable> HittableList<T> {
    pub fn new() -> Self {
        Self {
            hittables: Vec::new(),
        }
    }

    pub fn add(&mut self, hittable: T) {
        self.hittables.push(hittable);
    }
}

impl<T: Hittable> Hittable for HittableList<T> {
    fn hit(&self, r: &Ray, range: Range<f32>) -> Option<HitRecord> {
        let mut closest_so_far = range.end;
        let mut hit_record: Option<HitRecord> = None;
        for hittable in &self.hittables {
            let new_range = Range {
                start: range.start,
                end: closest_so_far,
            };
            if let Some(rec) = hittable.hit(&r, new_range) {
                closest_so_far = rec.t;
                hit_record = Some(rec);
            }
        }
        hit_record
    }
}
