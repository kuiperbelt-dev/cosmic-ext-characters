//! Whether a font draws an emoji sequence: shaped with the font's own tables, it must come out as
//! one glyph and not the font's "missing" glyph. A sequence the font has no ligature for comes out
//! as several glyphs (an emoji and a loose joiner), which is how the popup would show it.

#![cfg_attr(not(test), warn(clippy::print_stderr, clippy::print_stdout))]

use rustybuzz::ttf_parser::{RawFace, Tag};
use rustybuzz::{Face, UnicodeBuffer};

/// Whether the face at `index` holds color glyphs the popup can draw: bitmaps (`CBDT`, `sbix`) or
/// flat color layers (`COLR` version 0). A font with only the gradient glyphs of `COLR` version 1
/// draws blank.
pub fn draws_pictures(font: &[u8], index: u32) -> bool {
    let Ok(face) = RawFace::parse(font, index) else {
        return false;
    };
    let table = |tag| face.table(Tag::from_bytes(tag));
    // Bytes 2 and 3 of `COLR` count its version 0 glyphs.
    let layers = table(b"COLR").and_then(|colr| colr.get(2..4));
    table(b"CBDT").is_some() || table(b"sbix").is_some() || layers.is_some_and(|n| n != [0, 0])
}

pub struct Coverage<'a> {
    face: Face<'a>,
}

impl<'a> Coverage<'a> {
    pub fn new(font: &'a [u8]) -> Option<Coverage<'a>> {
        Some(Coverage {
            face: Face::from_slice(font, 0)?,
        })
    }

    pub fn draws(&self, text: &str) -> bool {
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        let shaped = rustybuzz::shape(&self.face, &[], buffer);
        let glyphs = shaped.glyph_infos();
        glyphs.len() == 1 && glyphs[0].glyph_id != 0
    }
}
