use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use std::collections::HashMap;

use crossterm::Command;

const ESCAPE: &str = "\x1b";

#[derive(Debug, Clone)]
pub struct Tgp {
    cdata: HashMap<char, String>,
    pub payload: Vec<u8>,
}

impl Tgp {
    pub fn new() -> Self {
        Self {
            cdata: HashMap::new(),
            payload: Vec::new(),
        }
    }

    pub fn add_cdate(&mut self, k: char, t: String) {
        self.cdata.insert(k, t);
    }
}

impl Command for Tgp {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        let cdata: String = self
            .cdata
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",");

        // Base64 encode the whole payload first
        let b64 = BASE64_STANDARD.encode(&self.payload);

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
