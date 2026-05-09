use crate::render::Render;

pub struct PPM {
    width: i32,
    height: i32,
}

impl PPM {
    pub fn new(cols: i32, rows: i32) -> Self {
        Self {
            width: cols,
            height: rows,
        }
    }
}

impl Render for PPM {
    fn render(
        &self,
        pixels: &Vec<crate::pixel::Pixel>,
        f: &mut impl std::fmt::Write,
    ) -> std::fmt::Result {
        let headers = format!("P3\n{} {}\n255\n", self.width, self.height);
        f.write_str(&headers)?;
        for pixel in pixels {
            let p = format!("{} {} {}\n", pixel.r, pixel.g, pixel.b);
            f.write_str(&p)?;
        }
        Ok(())
    }
}
