use crate::pixel::Pixel;

pub trait Render {
    fn render(
        &self,
        iwidth: i32,
        iheight: i32,
        pixels: &Vec<Pixel>,
        f: &mut impl std::fmt::Write,
    ) -> std::fmt::Result;
}
