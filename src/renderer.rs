use crossterm::Command;

use crate::{pixel::Pixel, render::Render};

pub struct Renderer<T: Render> {
    render_mode: T,
    pub pixels: Vec<Pixel>,
}

impl<T: Render> Renderer<T> {
    pub fn new(render_mode: T) -> Self {
        Self {
            render_mode,
            pixels: Vec::new(),
        }
    }
}

impl<T: Render> Command for Renderer<T> {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        self.render_mode.render(&self.pixels, f)
    }
}
