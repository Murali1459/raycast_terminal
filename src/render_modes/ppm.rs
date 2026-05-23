use crate::render::Render;

pub struct PPM {}

impl PPM {
    pub fn new() -> Self {
        Self {}
    }
}

impl Render for PPM {
    fn render(
        &self,
        iwidth: i32,
        iheight: i32,
        pixels: &Vec<crate::pixel::Pixel>,
        f: &mut impl std::fmt::Write,
    ) -> std::fmt::Result {
        let headers = format!("P3\n{} {}\n255\n", iwidth, iheight);
        f.write_str(&headers)?;
        for pixel in pixels {
            let p = format!("{} {} {}\n", pixel.r, pixel.g, pixel.b);
            f.write_str(&p)?;
        }
        Ok(())
    }
}
