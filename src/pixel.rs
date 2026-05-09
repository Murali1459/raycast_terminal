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
        Self {
            r: (255.999 * color.x) as u8,
            g: (255.999 * color.y) as u8,
            b: (255.999 * color.z) as u8,
        }
    }
}
