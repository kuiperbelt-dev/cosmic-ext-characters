//! What the popup lists for a query.

use crate::drawable::{self, Hidden};
use crate::fl;
use crate::model::{Content, Items, Kind, Picked, Section};
use crate::recents::{self, Recents};

/// Most symbols the popup lists for one query; the rest are in the viewer.
pub const SYMBOLS_SHOWN: usize = 200;

/// What the popup lists for `query`: the recents and every group, or the emoji results followed by
/// the symbols whose Unicode names match.
pub fn build_content(query: &str, recents: &[u32]) -> Content {
    content_without(query, recents, drawable::hidden())
}

/// `build_content` leaving out the emoji in `hidden`.
fn content_without(query: &str, recents: &[u32], hidden: &Hidden) -> Content {
    let listed = |all: Vec<u32>| -> Vec<u32> {
        all.into_iter()
            .filter(|&e| !hidden.has(e as usize))
            .collect()
    };
    if query.trim().is_empty() {
        let mut sections = vec![Section {
            title: fl!("section-recents"),
            kind: Kind::Recents,
            items: Items::List(listed(recents.to_vec())),
        }];
        for g in 0..characters_data::group_names().len() {
            sections.push(Section {
                title: fl::group_title(g),
                kind: Kind::Group(g),
                items: match characters_data::group_range(g) {
                    all if hidden.is_empty() => Items::Range(all),
                    all => Items::List(listed(all.map(|e| e as u32).collect())),
                },
            });
        }
        return Content::new(sections);
    }
    let top = listed(
        top_picks(query)
            .into_iter()
            .filter(|p| !matches!(p, Picked::Symbol(i) if hidden.lacks_font(*i)))
            .map(Picked::item)
            .collect(),
    );
    // An accented letter typed by itself is that letter, not every word that starts with the
    // plain one.
    let emoji = match accented_letter(query) {
        true => Vec::new(),
        false => characters_data::search(query),
    };
    let mut hits = listed(emoji.iter().map(|h| h.index as u32).collect());
    hits.retain(|h| !top.contains(h));
    // A colon code names an emoji; the Unicode names have no such codes.
    let (mut symbols, total) = if query.trim_start().starts_with(':') {
        (Vec::new(), 0)
    } else {
        symbol_hits(query, hidden)
    };
    let more = total - symbols.len();
    let listed_twice = symbols.len();
    symbols.retain(|&s| !top.contains(&Picked::Symbol(s as usize).item()));
    let total = total - (listed_twice - symbols.len());
    // The heading says how many the popup holds back, and the key that lists them all.
    let symbols_title = match more {
        0 => fl!("section-symbols", count = total),
        _ => fl!("section-symbols-cut", shown = symbols.len(), count = total),
    };
    Content::new(vec![
        Section {
            title: fl!("section-top", count = top.len()),
            kind: Kind::Top,
            items: Items::List(top),
        },
        Section {
            title: fl!("section-results", count = hits.len()),
            kind: Kind::Results,
            items: Items::List(hits),
        },
        Section {
            title: symbols_title,
            kind: Kind::Symbols,
            items: Items::List(symbols),
        },
    ])
}

/// What comes first for `query`: the character it names outright (a code such as `U+00E9`, or the
/// letter itself), then those it is an everyday word for.
pub(crate) fn top_picks(query: &str) -> Vec<Picked> {
    let typed = query.trim();
    // One ASCII character is a search, not a name of itself.
    let direct = (typed.len() > 1)
        .then(|| characters_data::unicode::code_of(typed))
        .flatten()
        .and_then(char::from_u32)
        .filter(|&c| !characters_data::is_picture(c))
        .and_then(characters_data::unicode::find)
        .map(|c| Picked::Symbol(c.index()));
    let mut out: Vec<Picked> = direct.into_iter().collect();
    for pick in characters_data::everyday(typed).filter_map(pick_of) {
        if !out.contains(&pick) {
            out.push(pick);
        }
    }
    out
}

fn accented_letter(query: &str) -> bool {
    let mut chars = query.trim().chars();
    matches!(
        (chars.next(), chars.next()),
        (Some(c), None) if !c.is_ascii() && c.is_alphabetic()
    )
}

/// Whether `query` asks for letters: "e with accent", "n with tilde".
fn asks_for_letters(query: &str) -> bool {
    query
        .split_whitespace()
        .any(|w| matches!(w.to_lowercase().as_str(), "with" | "accent" | "umlaut"))
}

/// A letter of the Latin script.
fn latin_letter(c: characters_data::unicode::Char) -> bool {
    let cp = c.ch() as u32;
    c.major() == 'L' && ((0xC0..0x250).contains(&cp) || (0x1E00..0x1F00).contains(&cp))
}

/// Whether any query can list `c`, so that it matters whether a font draws it.
pub(crate) fn popup_may_list(c: characters_data::unicode::Char) -> bool {
    popup_symbol(c) || latin_letter(c)
}

/// Whether the popup lists `c` among the symbols: signs, punctuation and numbers drawn from the
/// fonts that cover them, but not letters and marks (the viewer searches those) and not the CJK
/// radical and symbol blocks, whose fonts are large. Emoji that draw as pictures are in the emoji
/// results already.
fn popup_symbol(c: characters_data::unicode::Char) -> bool {
    let cp = c.ch() as u32;
    !matches!(c.major(), 'L' | 'M' | 'C')
        && !(0x2E80..0x1D000).contains(&cp)
        && !characters_data::is_picture(c.ch())
}

/// The first [`SYMBOLS_SHOWN`] symbols matching `query` (indices into the Unicode tables), and how
/// many match in all.
fn symbol_hits(query: &str, hidden: &Hidden) -> (Vec<u32>, usize) {
    let letters = asks_for_letters(query);
    characters_data::unicode::search_filtered(query, SYMBOLS_SHOWN, |c| {
        (popup_symbol(c) || letters && latin_letter(c)) && !hidden.lacks_font(c.index())
    })
}

/// The most recent picks, as the items of the mixed "Frequently used" list.
pub(super) fn recent_picks(now: u64) -> Vec<u32> {
    shown_recents(&Recents::load(Recents::default_path()), now)
}

/// The best-ranked picks the tables still know, as many as "Frequently used" shows. Picks that
/// are no longer in the tables do not use up a slot.
fn shown_recents(picks: &Recents, now: u64) -> Vec<u32> {
    picks
        .ranked(usize::MAX, now)
        .into_iter()
        .filter_map(|text| pick_of(text).map(Picked::item))
        .take(recents::SHOWN)
        .collect()
}

/// The emoji or the symbol a remembered pick is.
pub(crate) fn pick_of(text: &str) -> Option<Picked> {
    if let Some(e) = characters_data::find(text) {
        return Some(Picked::Emoji(e.index()));
    }
    let mut chars = text.chars();
    let (c, None) = (chars.next()?, chars.next()) else {
        return None;
    };
    characters_data::unicode::find(c).map(|c| Picked::Symbol(c.index()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Row;

    #[test]
    fn a_hidden_emoji_is_in_no_list() {
        let grinning = characters_data::find("😀").expect("in the table").index();
        let hidden = Hidden::find(|text| text != "😀");
        for query in ["", "grinning"] {
            let c = content_without(query, &[grinning as u32], &hidden);
            for s in c.sections().iter().filter(|s| s.kind != Kind::Symbols) {
                assert!(
                    (0..s.items.len()).all(|i| s.items.get(i) != Some(grinning)),
                    "{:?} for {query:?}",
                    s.kind
                );
            }
        }
    }

    #[test]
    fn the_empty_query_lists_the_recents_then_every_group() {
        let c = build_content("", &[3, 4]);
        assert_eq!(c.sections().len(), 10);
        assert_eq!(c.sections()[0].kind, Kind::Recents);
        assert_eq!(c.sections()[0].title, "Frequently used");
        assert_eq!(c.sections()[1].title, "Smileys and emotion");
        assert_eq!(c.sections()[2].title, "People and body");
        assert_eq!(c.sections()[9].kind, Kind::Group(8));
    }

    #[test]
    fn no_recents_means_no_recents_section() {
        let c = build_content("", &[]);
        assert_eq!(c.sections().len(), 9);
        assert_eq!(c.section_of(Kind::Recents), None);
    }

    #[test]
    fn a_query_lists_results_with_their_count() {
        let c = build_content("heart", &[1, 2]);
        assert_eq!(c.sections().len(), 2);
        assert_eq!(c.sections()[0].kind, Kind::Results);
        assert_eq!(c.sections()[1].kind, Kind::Symbols);
        // 46 entries have a word starting "heart" in a name or keyword, or "heart" inside the name.
        assert_eq!(c.sections()[0].title, "Emoji · 46");
        let Some(Row::Cells { section, .. }) = c.row(1) else {
            panic!("a row of cells follows the header");
        };
        // Equal scores put the shorter name first: the red heart.
        let first = section.items.get(0).and_then(characters_data::get).unwrap();
        assert_eq!(first.text(), "❤️");
    }

    #[test]
    fn a_colon_code_lists_no_symbols() {
        let c = build_content(":+1:", &[]);
        assert_eq!(c.section_of(Kind::Symbols), None);
        let first = c.item_at(c.first_cell().unwrap()).unwrap();
        assert_eq!(characters_data::get(first).unwrap().text(), "👍");
    }

    #[test]
    fn symbols_follow_the_emoji_and_leave_out_what_the_emoji_already_show() {
        let c = build_content("heart", &[]);
        let s = c.section_of(Kind::Symbols).unwrap();
        let section = &c.sections()[s];
        let chars: Vec<char> = (0..section.items.len())
            .map(|i| {
                characters_data::unicode::get(section.items.get(i).unwrap())
                    .unwrap()
                    .ch()
            })
            .collect();
        assert!(chars.contains(&'\u{2661}'), "white heart suit");
        assert!(chars.contains(&'\u{2766}'), "floral heart");
        assert!(
            chars.contains(&'\u{2665}'),
            "black heart suit, the text form"
        );
        assert!(!chars.contains(&'\u{1F496}'), "sparkling heart is an emoji");
        assert_eq!(
            section.title,
            fl!("section-symbols", count = section.items.len()),
            "few enough to list all"
        );
    }

    #[test]
    fn a_broad_query_lists_some_symbols_and_counts_the_rest() {
        let c = build_content("sign", &[]);
        let s = c.section_of(Kind::Symbols).unwrap();
        assert_eq!(c.sections()[s].items.len(), SYMBOLS_SHOWN);
        let title = &c.sections()[s].title;
        assert!(
            title.contains("Ctrl+E"),
            "more signs match than fit: {title}"
        );
    }

    #[test]
    fn letters_and_cjk_radicals_are_left_for_the_viewer() {
        let c = build_content("latin small letter schwa", &[]);
        assert!(
            c.section_of(Kind::Symbols).is_none(),
            "letters are not symbols"
        );
        let c = build_content("kangxi radical heart", &[]);
        assert!(
            c.section_of(Kind::Symbols).is_none(),
            "the CJK radicals have large fonts"
        );
    }

    #[test]
    fn a_query_without_matches_lists_nothing() {
        let c = build_content("zzzzqq", &[]);
        assert_eq!(c.rows(), 0);
        assert_eq!(c.first_cell(), None);
    }

    #[test]
    fn picks_missing_from_the_tables_do_not_take_a_slot() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("picks.tsv");
        let mut text = String::new();
        for i in 0..20 {
            text.push_str(&format!("gone{i}\t100\t100\n"));
        }
        text.push_str("😀\t1\t100\n👍\t1\t100\n");
        std::fs::write(&path, text).unwrap();
        let shown = shown_recents(&Recents::load(path), 100);
        let grinning = characters_data::find("😀").unwrap().index() as u32;
        let thumbs = characters_data::find("👍").unwrap().index() as u32;
        assert_eq!(shown.len(), 2);
        assert!(shown.contains(&grinning) && shown.contains(&thumbs));
    }

    #[test]
    fn a_picked_symbol_is_among_the_frequently_used() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("picks.tsv");
        std::fs::write(&path, "€\t3\t100\n👍\t2\t100\nü\t1\t100\n").unwrap();
        let shown = shown_recents(&Recents::load(path), 100);
        let c = build_content("", &shown);
        let chars: Vec<String> = (0..3)
            .map(|col| match c.picked_at(crate::model::Pos { row: 1, col }) {
                Some(Picked::Symbol(i)) => {
                    characters_data::unicode::get(i).unwrap().ch().to_string()
                }
                Some(Picked::Emoji(i)) => characters_data::get(i).unwrap().text().to_owned(),
                None => String::new(),
            })
            .collect();
        assert_eq!(chars, ["€", "👍", "ü"]);
    }

    fn first(query: &str, n: usize) -> Vec<String> {
        let c = build_content(query, &[]);
        let mut out = Vec::new();
        'all: for row in 0..c.rows() {
            for col in 0..c.cols() {
                let at = crate::model::Pos { row, col };
                out.push(match c.picked_at(at) {
                    Some(Picked::Emoji(i)) => characters_data::get(i).unwrap().text().to_owned(),
                    Some(Picked::Symbol(i)) => {
                        characters_data::unicode::get(i).unwrap().ch().to_string()
                    }
                    None => continue,
                });
                if out.len() == n {
                    break 'all;
                }
            }
        }
        out
    }

    #[test]
    fn everyday_words_find_the_common_character_first() {
        for (query, wanted) in [
            // What the review typed.
            ("usa", "🇺🇸"),
            ("arrow right", "→"),
            ("right arrow", "→"),
            ("half", "½"),
            ("1/2", "½"),
            ("micro", "µ"),
            ("trademark", "™"),
            ("lol", "😂"),
            ("tick", "\u{2714}\u{FE0F}"),
            ("hart", "\u{2764}\u{FE0F}"),
            // What else a person types.
            ("love", "\u{2764}\u{FE0F}"),
            ("happy", "😊"),
            ("sad", "😢"),
            ("cry", "😭"),
            ("haha", "😂"),
            ("angry", "😠"),
            ("cool", "😎"),
            ("shrug", "🤷"),
            ("thanks", "🙏"),
            ("ok", "👌"),
            ("yes", "👍"),
            ("no", "👎"),
            ("fire", "🔥"),
            ("party", "🎉"),
            ("birthday", "🎂"),
            ("check", "\u{2714}\u{FE0F}"),
            ("x mark", "\u{274C}"),
            ("warning", "\u{26A0}\u{FE0F}"),
            ("heart", "\u{2764}\u{FE0F}"),
            ("cat", "🐈"),
            ("dog", "🐶"),
            ("coffee", "\u{2615}"),
            ("degree", "°"),
            ("euro", "€"),
            ("pound", "£"),
            ("copyright", "©"),
            ("registered", "®"),
            ("bullet", "•"),
            ("dash", "—"),
            ("ellipsis", "…"),
            ("times", "×"),
            ("divide", "÷"),
            ("plus minus", "±"),
            ("not equal", "≠"),
            ("square root", "√"),
            ("infinity", "∞"),
            ("pi", "π"),
            ("command", "⌘"),
            ("quotes", "“"),
            ("section", "§"),
        ] {
            assert_eq!(first(query, 1), [wanted], "{query}");
        }
        assert_eq!(first("trademark", 2), ["™", "\u{2122}\u{FE0F}"]);
    }

    #[test]
    fn accented_letters_are_found_by_code_by_themselves_and_by_name() {
        assert_eq!(first("U+00E9", 1), ["é"]);
        assert_eq!(first("é", 2), ["é"], "and nothing else that starts with e");
        let with = first("e with accent", 400);
        for c in ["è", "é", "ê", "ë"] {
            assert!(with.iter().any(|w| w == c), "{c} in {with:?}");
        }
        assert_eq!(first("n with tilde", 1), ["ñ"]);
        assert!(
            !first("e", 400).iter().any(|c| c == "é"),
            "not by one letter"
        );
    }

    #[test]
    fn what_comes_first_is_not_listed_again_below() {
        let all = first("arrow right", 400);
        assert_eq!(all.iter().filter(|c| *c == "→").count(), 1, "{all:?}");
        assert_eq!(all.iter().filter(|c| *c == "\u{27A1}\u{FE0F}").count(), 1);
    }
}
