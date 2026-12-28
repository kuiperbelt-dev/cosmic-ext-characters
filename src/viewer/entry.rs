//! What the selected cell is, emoji or symbol, as the detail pane shows and copies it.

use characters_data::unicode::{self, Char};

use super::shown;
use crate::model::Picked;
use crate::settings::Config;

/// One emoji or symbol.
#[derive(Clone, Copy, Debug)]
pub enum Entry {
    Emoji(characters_data::Emoji),
    Symbol(Char),
}

impl Entry {
    pub fn of(picked: Picked) -> Option<Entry> {
        match picked {
            Picked::Emoji(i) => characters_data::get(i).map(Entry::Emoji),
            Picked::Symbol(i) => unicode::get(i).map(Entry::Symbol),
        }
    }

    /// What is copied: an emoji in the skin tone chosen for it.
    pub fn text(&self, config: &Config) -> String {
        match self {
            Entry::Emoji(e) => e.toned(config.tone_for(e.text())),
            Entry::Symbol(c) => c.ch().to_string(),
        }
    }

    /// What picks and favorites remember: without a skin tone.
    pub fn plain(&self) -> String {
        match self {
            Entry::Emoji(e) => e.text().to_owned(),
            Entry::Symbol(c) => c.ch().to_string(),
        }
    }

    /// What is drawn.
    pub fn glyph(&self, config: &Config) -> String {
        match self {
            Entry::Emoji(_) => self.text(config),
            Entry::Symbol(c) => shown(*c),
        }
    }

    pub fn name(&self) -> String {
        match self {
            Entry::Emoji(e) => e.name().to_owned(),
            Entry::Symbol(c) => c.display_name(),
        }
    }

    /// `U+2192`, or each code point of a joined emoji.
    pub fn code(&self, config: &Config) -> String {
        let codes: Vec<String> = self.text(config).chars().map(unicode::code_label).collect();
        codes.join(" ")
    }

    /// The code point of a single character, for a list row. A joined emoji has several, which
    /// would leave no room for its name.
    pub fn short_code(&self) -> String {
        let mut chars = match self {
            Entry::Emoji(e) => e.text().chars(),
            Entry::Symbol(c) => return unicode::code_label(c.ch()),
        };
        match (chars.next(), chars.find(|&c| c != '\u{FE0F}')) {
            (Some(first), None) => unicode::code_label(first),
            _ => String::new(),
        }
    }

    pub fn html(&self, config: &Config) -> String {
        match self {
            Entry::Symbol(c) => c.html_entity(),
            Entry::Emoji(_) => self
                .text(config)
                .chars()
                .map(|c| format!("&#x{:X};", u32::from(c)))
                .collect(),
        }
    }
}
