//! Everyday words and the characters people mean by them, made by hand. What a query lists here
//! ranks first, before anything the names and keywords match.

/// The words, separated by `|`, and their characters separated by spaces. A character that needs
/// the variation selector `U+FE0F` to draw as a picture is the emoji; without it, the plain sign.
const EVERYDAY: &[(&str, &str)] = &[
    // Feelings and gestures
    ("love", "\u{2764}\u{FE0F}"),
    ("hart", "\u{2764}\u{FE0F}"),
    ("happy|smile|smiley", "😊"),
    ("sad", "😢"),
    ("cry|crying", "😭"),
    ("lol|lmao|haha|laugh|laughing", "😂"),
    ("wink", "😉"),
    ("kiss", "😘"),
    ("angry|mad", "😠"),
    ("cool", "😎"),
    ("heart eyes|in love", "😍"),
    ("shrug|idk", "🤷"),
    ("thanks|thank you|please|pray", "🙏"),
    ("ok|okay", "👌"),
    ("yes|like|thumbs up", "👍"),
    ("no|dislike|thumbs down", "👎"),
    ("clap|applause", "👏"),
    ("eyes", "👀"),
    ("poop|poo", "💩"),
    ("skull|dead", "💀"),
    // Things
    ("fire|lit", "🔥"),
    ("party|congrats|congratulations", "🎉"),
    ("birthday", "🎂"),
    ("rocket", "🚀"),
    ("idea|lightbulb", "💡"),
    ("sparkle|sparkles", "✨"),
    ("rainbow", "🌈"),
    ("sun|sunny", "\u{2600}\u{FE0F}"),
    ("rain|rainy", "🌧\u{FE0F}"),
    ("snow|snowy", "\u{2744}\u{FE0F}"),
    ("coffee", "\u{2615}"),
    ("beer", "🍺"),
    ("pizza", "🍕"),
    ("dog|puppy", "🐶"),
    ("house|home", "🏠"),
    ("car", "🚗"),
    ("phone", "📱"),
    ("email|e-mail|mail", "📧"),
    ("money", "💰"),
    ("warning|caution", "\u{26A0}\u{FE0F}"),
    ("star", "\u{2B50} ★ ☆"),
    ("question|question mark", "\u{2753}"),
    (
        "check|checkmark|check mark|tick|done",
        "\u{2714}\u{FE0F} \u{2705} ✓",
    ),
    ("cross|wrong|x mark", "\u{274C} ✗"),
    // Flags
    ("usa|us flag|united states|america", "🇺🇸"),
    ("uk|britain|england flag", "🇬🇧"),
    // Arrows and keys
    ("arrow right|right arrow", "→ \u{27A1}\u{FE0F} ⇒"),
    ("arrow left|left arrow", "← \u{2B05}\u{FE0F} ⇐"),
    ("arrow up|up arrow", "↑ \u{2B06}\u{FE0F}"),
    ("arrow down|down arrow", "↓ \u{2B07}\u{FE0F}"),
    ("arrow|arrows", "→ ← ↑ ↓"),
    ("command|cmd", "⌘"),
    ("option", "⌥"),
    ("shift", "⇧"),
    ("enter|return", "⏎ ↵"),
    // Numbers and math
    ("half|1/2|one half", "½"),
    ("quarter|1/4", "¼"),
    ("three quarters|3/4", "¾"),
    ("third|1/3", "⅓"),
    ("degree|degrees", "°"),
    ("squared", "²"),
    ("cubed", "³"),
    ("times|multiply|multiplication", "×"),
    ("divide|division", "÷"),
    ("plus minus|plusminus|+-", "±"),
    ("minus", "\u{2212}"),
    ("not equal|!=", "≠"),
    ("approximately|approx|about equal", "≈"),
    ("less than or equal|<=", "≤"),
    ("greater than or equal|>=", "≥"),
    ("square root|root", "√"),
    ("infinity|infinite", "∞"),
    ("sum", "∑"),
    ("percent", "%"),
    ("per mille", "‰"),
    // Money
    ("euro", "€"),
    ("pound|pounds", "£"),
    ("yen", "¥"),
    ("cent|cents", "¢"),
    ("dollar|dollars", "$"),
    ("bitcoin", "₿"),
    // Signs
    ("trademark|tm", "™ \u{2122}\u{FE0F}"),
    ("copyright", "© \u{A9}\u{FE0F}"),
    ("registered", "® \u{AE}\u{FE0F}"),
    ("section", "§"),
    ("paragraph|pilcrow", "¶"),
    // Punctuation
    ("bullet", "•"),
    ("middle dot|dot", "·"),
    ("dash|em dash", "— –"),
    ("en dash", "–"),
    ("ellipsis|...", "…"),
    ("quotes|quotation marks|curly quotes", "“ ” ‘ ’"),
    ("apostrophe", "’"),
    // Greek letters used as signs
    ("micro|mu", "µ"),
    ("pi", "π"),
    ("ohm|omega", "Ω"),
    ("delta", "Δ"),
    ("alpha", "α"),
    ("beta", "β"),
];

/// The characters that `query`, as a whole, is an everyday word for.
pub fn everyday(query: &str) -> impl Iterator<Item = &'static str> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let wanted = words.join(" ");
    EVERYDAY
        .iter()
        .filter(move |(names, _)| names.split('|').any(|n| n == wanted))
        .flat_map(|(_, characters)| characters.split(' '))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_listed_is_in_the_tables() {
        for (names, characters) in EVERYDAY {
            for text in characters.split(' ') {
                let mut chars = text.chars();
                let one = chars.next().filter(|_| chars.next().is_none());
                assert!(
                    crate::find(text).is_some() || one.and_then(crate::unicode::find).is_some(),
                    "{text:?} for {names}"
                );
            }
        }
    }

    #[test]
    fn no_word_is_listed_twice() {
        let mut seen = std::collections::HashSet::new();
        for (names, _) in EVERYDAY {
            for name in names.split('|') {
                assert!(seen.insert(name), "{name}");
            }
        }
    }

    #[test]
    fn the_whole_query_must_be_the_word_in_any_case_and_spacing() {
        assert_eq!(everyday("  Arrow   RIGHT ").next(), Some("→"));
        assert_eq!(everyday("arrow righ").next(), None);
        assert_eq!(everyday("").next(), None);
    }
}
