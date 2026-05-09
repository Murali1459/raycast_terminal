use crate::pixel::Pixel;

pub trait Render {
    fn render(&self, pixels: &Vec<Pixel>, f: &mut impl std::fmt::Write) -> std::fmt::Result;
}
