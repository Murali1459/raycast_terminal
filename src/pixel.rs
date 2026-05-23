#[derive(Debug, Clone)]
pub struct Pixel {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Pixel {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub(crate) fn from_vec3(color: glam::Vec3) -> Pixel {
        let interval = 0.000..0.999;
        Self {
            r: (256.0 * color.x.clamp(interval.start, interval.end)) as u8,
            g: (256.0 * color.y.clamp(interval.start, interval.end)) as u8,
            b: (256.0 * color.z.clamp(interval.start, interval.end)) as u8,
        }
    }
}
