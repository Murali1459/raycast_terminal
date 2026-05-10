use std::ops::Range;

pub fn surround(range: &Range<f32>, x: f32) -> bool {
    return range.start < x && x < range.end;
}
