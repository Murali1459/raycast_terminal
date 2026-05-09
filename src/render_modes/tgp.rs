use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use std::collections::HashMap;

use crate::pixel::Pixel;
use crate::render::Render;

const ESCAPE: &str = "\x1b";

#[derive(Debug, Clone)]
pub struct Tgp {
    cdata: HashMap<char, String>,
}

impl Tgp {
    pub fn new(cols: i32, rows: i32) -> Self {
        Self {
            cdata: HashMap::from([
                ('f', "24".to_string()),
                ('a', "T".to_string()),
                // s,v = source bitmap width/height in pixels (here one pixel sample per cell for payload size).
                ('s', format!("{cols}")),
                ('v', format!("{rows}")),
                // c,r = placement size in cells; Kitty scales he image to this rectangle (see graphics-protocol).
                ('c', format!("{cols}")),
                ('r', format!("{rows}")),
            ]),
        }
    }
}

impl Render for Tgp {
    fn render(&self, pixels: &Vec<Pixel>, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        let cdata: String = self
            .cdata
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",");

        let mut pixel_vec: Vec<u8> = Vec::new();

        for k in pixels {
            pixel_vec.push(k.r);
            pixel_vec.push(k.g);
            pixel_vec.push(k.b);
        }

        // Base64 encode the whole payload first
        let b64 = BASE64_STANDARD.encode(&pixel_vec);

        // Now chunk the base64 string
        let chunk_size = 4096;
        let chunks = b64.as_bytes().chunks(chunk_size);

        let total_chunks = chunks.len(); // or calculate beforehand

        for (i, chunk) in chunks.enumerate() {
            let payload = std::str::from_utf8(chunk).unwrap();

            let cmd = if i == 0 {
                // First chunk: full metadata + m=1 if more chunks
                if total_chunks > 1 {
                    format!("{}_G{},m=1;{}\x1b\\", ESCAPE, cdata, payload)
                } else {
                    format!("{}_G{};{}\x1b\\", ESCAPE, cdata, payload)
                }
            } else if i == total_chunks - 1 {
                // Last chunk
                format!("{}_Gm=0;{}\x1b\\", ESCAPE, payload)
            } else {
                // Middle chunk
                format!("{}_Gm=1;{}\x1b\\", ESCAPE, payload)
            };

            f.write_str(&cmd)?;
        }

        Ok(())
    }
}
