//! Emoji the installed color font cannot draw. An older Noto Color Emoji lacks the newest ones,
//! which would show as blanks or as their parts. The service asks once at start: a child process of
//! the same program shapes every emoji with the font and prints what fails, so neither the font nor
//! the shaper stays in the service's memory. Until it has answered, and in any process that does
//! not ask, every emoji is listed.
//!
//! Some systems have the emoji font only in a form the text renderer draws blank. A package for
//! such a system puts a bitmap copy of the font in the app's own folder, which this process then
//! uses in place of the installed one. Where neither can be drawn, no emoji are listed.

use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use cosmic::iced::advanced::graphics::text::{cosmic_text::fontdb, font_system};

static HIDDEN: OnceLock<Hidden> = OnceLock::new();

/// The family the emoji cells name.
pub const FAMILY: &str = "Noto Color Emoji";

/// Set when the installed emoji font draws blank and there is no other.
static NO_EMOJI: AtomicBool = AtomicBool::new(false);

pub fn no_emoji() -> bool {
    NO_EMOJI.load(Ordering::Relaxed)
}

/// The bitmap font a package may put beside the app, under the same prefix as the program.
fn own_font() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let path = exe
        .parent()?
        .parent()?
        .join("share/cosmic-ext-characters/NotoColorEmoji.ttf");
    path.is_file().then_some(path)
}

/// Chooses the face the emoji cells draw with, in this process only. Call before the first emoji
/// is shaped.
pub fn prepare_fonts() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        let Ok(mut fonts) = font_system().write() else {
            return;
        };
        let db = fonts.raw().db();
        // Both fonts have the family's name, and the renderer takes the installed one first: what
        // it must not use has to leave the database.
        let (drawn, blank): (Vec<fontdb::ID>, Vec<fontdb::ID>) = db
            .faces()
            .filter(|face| face.families.iter().any(|(name, _)| name == FAMILY))
            .map(|face| face.id)
            .partition(|&id| db.with_face_data(id, emoji_coverage::draws_pictures) == Some(true));
        let Some(own) = own_font() else {
            NO_EMOJI.store(drawn.is_empty() && !blank.is_empty(), Ordering::Relaxed);
            return;
        };
        if blank.is_empty() && !drawn.is_empty() {
            return;
        }
        let db = fonts.raw().db_mut();
        for id in blank {
            db.remove_face(id);
        }
        // From the file, so its pages are mapped as they are drawn and not held on the heap.
        if drawn.is_empty()
            && let Err(e) = db.load_font_file(&own)
        {
            cosmic_ext_log::warning!("emoji-font-failed", "The emoji font was not loaded: {e}");
            NO_EMOJI.store(true, Ordering::Relaxed);
        }
    });
}

/// What the font lacks, as indices into the emoji tables, ascending.
#[derive(Default)]
pub struct Hidden {
    /// Not drawn at all, so not listed.
    gone: Vec<usize>,
    /// Drawn plain but not in every skin tone, so listed without tones.
    untoned: Vec<usize>,
    /// Symbols and letters (indices into the Unicode tables, ascending) that no installed font
    /// draws.
    no_font: Vec<usize>,
}

impl Hidden {
    /// Every table entry, or skin tone of one, that `draws` says no to.
    pub fn find(draws: impl Fn(&str) -> bool) -> Hidden {
        let mut found = Hidden::default();
        for e in characters_data::iter() {
            if !draws(e.text()) {
                found.gone.push(e.index());
            } else if e.has_tones() && !(1..=5).all(|tone| draws(&e.toned(tone))) {
                found.untoned.push(e.index());
            }
        }
        found
    }

    /// Reads what `print_missing` printed.
    fn parse(answer: &str) -> Option<Hidden> {
        let mut lines = answer.lines();
        if lines.next() != Some(HEADER) {
            return None;
        }
        let mut found = Hidden::default();
        for line in lines {
            if let Some(index) = line.strip_prefix(UNTONED) {
                found.untoned.push(index.parse().ok()?);
            } else if let Some(index) = line.strip_prefix(NO_FONT) {
                found.no_font.push(index.parse().ok()?);
            } else {
                found.gone.push(line.parse().ok()?);
            }
        }
        // An old font lacks a few. One that lacks most is damaged, and hiding by it would empty the
        // grid.
        if found.gone.len() > characters_data::len() / 2 {
            return None;
        }
        found.gone.sort_unstable();
        found.no_font.sort_unstable();
        Some(found)
    }

    pub fn is_empty(&self) -> bool {
        self.gone.is_empty() && !no_emoji()
    }

    pub fn has(&self, index: usize) -> bool {
        (no_emoji() && index < characters_data::len()) || self.gone.binary_search(&index).is_ok()
    }

    /// Whether the character at `index` of the Unicode tables would show as a box.
    pub fn lacks_font(&self, index: usize) -> bool {
        self.no_font.binary_search(&index).is_ok()
    }
}

/// What is known to be left out.
pub fn hidden() -> &'static Hidden {
    static NONE: Hidden = Hidden {
        gone: Vec::new(),
        untoned: Vec::new(),
        no_font: Vec::new(),
    };
    HIDDEN.get().unwrap_or(&NONE)
}

/// The hidden command `start` runs.
pub const COMMAND: &str = "missing-emoji";
/// The first line of `print_missing`, so that a child that failed is not read as "all drawn".
const HEADER: &str = "missing";
/// Marks a line of `print_missing` for an entry drawn plain only.
const UNTONED: &str = "untoned ";
/// Marks a line for a character of the Unicode tables that no font draws.
const NO_FONT: &str = "nofont ";

/// Asks a child about the font without holding up anything else.
pub fn start() {
    let spawned = std::thread::Builder::new()
        .name("emoji font".into())
        .stack_size(64 * 1024)
        .spawn(|| {
            let started = std::time::Instant::now();
            let Some(mut hidden) = ask().as_deref().and_then(Hidden::parse) else {
                cosmic_ext_log::warning!(
                    "emoji-font-failed",
                    "The emoji font was not read; every emoji is listed"
                );
                return;
            };
            cosmic_ext_log::debug!(
                "fonts",
                "fonts: {} emoji not drawn, {} without tones, {} symbols in no font, {:.1} ms",
                hidden.gone.len(),
                hidden.untoned.len(),
                hidden.no_font.len(),
                started.elapsed().as_secs_f64() * 1000.0
            );
            characters_data::set_untoned(std::mem::take(&mut hidden.untoned));
            let _ = HIDDEN.set(hidden);
        });
    if let Err(e) = spawned {
        cosmic_ext_log::warning!("emoji-font-failed", "The emoji font was not read: {e}");
    }
}

/// What `COMMAND` does: prints the table entries no font draws. False when the fonts could not be
/// read.
pub fn print_missing() -> bool {
    let emoji = font_file().and_then(|path| look(&path));
    let covered = font_coverage();
    if emoji.is_none() && covered.is_none() {
        return false;
    }
    let hidden = emoji.unwrap_or_default();
    answer!("{HEADER}");
    for index in hidden.gone {
        answer!("{index}");
    }
    for index in hidden.untoned {
        answer!("{UNTONED}{index}");
    }
    if let Some(covered) = covered {
        for c in characters_data::unicode::iter() {
            if crate::app::popup_may_list(c) && !covers(&covered, c.ch()) {
                answer!("{NO_FONT}{}", c.index());
            }
        }
    }
    true
}

/// The output of a child running `COMMAND`. The service ignores SIGCHLD, so the child is read to
/// its end and its exit status is not asked for.
fn ask() -> Option<String> {
    output(std::process::Command::new(std::env::current_exe().ok()?).arg(COMMAND))
}

fn output(command: &mut std::process::Command) -> Option<String> {
    let mut child = command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    let mut answer = String::new();
    std::io::Read::read_to_string(child.stdout.as_mut()?, &mut answer).ok()?;
    let _ = child.wait();
    Some(answer)
}

/// The code points the installed fonts have, as ranges in order; None when fontconfig says
/// nothing useful.
fn font_coverage() -> Option<Vec<(u32, u32)>> {
    let listed = output(
        std::process::Command::new("fc-list").args(["--format", "%{family}\t%{charset}\n"]),
    )?;
    let ranges = ranges(&listed);
    covers(&ranges, 'a').then_some(ranges)
}

/// The ranges of `family TAB charset` lines, merged. Unifont does not count: where it has no
/// design for a character it draws a box with the code in it.
fn ranges(listed: &str) -> Vec<(u32, u32)> {
    let mut all: Vec<(u32, u32)> = listed
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(family, _)| !family.starts_with("Unifont") && !family.starts_with("LastResort"))
        .flat_map(|(_, charset)| charset.split_whitespace())
        .filter_map(|range| {
            let (from, to) = range.split_once('-').unwrap_or((range, range));
            let hex = |text| u32::from_str_radix(text, 16).ok();
            Some((hex(from)?, hex(to)?))
        })
        .collect();
    all.sort_unstable();
    let mut merged: Vec<(u32, u32)> = Vec::new();
    for (from, to) in all {
        match merged.last_mut() {
            Some(last) if from <= last.1.saturating_add(1) => last.1 = last.1.max(to),
            _ => merged.push((from, to)),
        }
    }
    merged
}

fn covers(ranges: &[(u32, u32)], c: char) -> bool {
    let cp = c as u32;
    let next = ranges.partition_point(|&(_, to)| to < cp);
    ranges.get(next).is_some_and(|&(from, _)| from <= cp)
}

/// The file of the font the grid draws with: the app's own where the installed one draws blank.
fn font_file() -> Option<String> {
    let installed = installed_font();
    let Some(own) = own_font() else {
        return installed;
    };
    let drawn = |path: &String| {
        std::fs::read(path).is_ok_and(|bytes| emoji_coverage::draws_pictures(&bytes, 0))
    };
    installed
        .filter(drawn)
        .or_else(|| own.into_os_string().into_string().ok())
}

/// The file fontconfig gives for the emoji family.
fn installed_font() -> Option<String> {
    let answer =
        output(std::process::Command::new("fc-match").args(["-f", "%{family}\n%{file}", FAMILY]))?;
    let (family, file) = answer.split_once('\n')?;
    // Another family stands in when the font is not installed; it says nothing about the grid.
    family.contains(FAMILY).then(|| file.to_string())
}

/// Shapes every emoji with the font, mapped so that only the pages read are loaded, and none stay.
fn look(path: &str) -> Option<Hidden> {
    let file = std::fs::File::open(path).ok()?;
    let len = usize::try_from(file.metadata().ok()?.len()).ok()?;
    // SAFETY: a private, read-only mapping of an open file, unmapped below after its last use. A
    // font package replaces its file by renaming over it, which leaves this mapping whole.
    let map = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            len,
            libc::PROT_READ,
            libc::MAP_PRIVATE,
            file.as_raw_fd(),
            0,
        )
    };
    if map == libc::MAP_FAILED {
        return None;
    }
    // SAFETY: `map` is `len` readable bytes until the munmap below.
    let bytes = unsafe { std::slice::from_raw_parts(map.cast::<u8>(), len) };
    let hidden =
        emoji_coverage::Coverage::new(bytes).map(|font| Hidden::find(|text| font.draws(text)));
    // SAFETY: the mapping made above; nothing borrows it any more.
    unsafe { libc::munmap(map, len) };
    hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_complete_answer_hides_anything() {
        let hidden = Hidden::parse("missing\n7\n3\nuntoned 4\n").expect("an answer");
        assert!(hidden.has(3) && hidden.has(7) && !hidden.has(4));
        assert_eq!(hidden.untoned, [4]);
        assert!(Hidden::parse("missing\n").is_some_and(|h| h.is_empty()));
        assert!(Hidden::parse("").is_none(), "the child died");
        assert!(Hidden::parse("error: no font\n").is_none());
    }

    #[test]
    fn a_font_that_draws_next_to_nothing_hides_nothing() {
        let all: String = (0..characters_data::len())
            .map(|i| format!("{i}\n"))
            .collect();
        assert!(Hidden::parse(&format!("missing\n{all}")).is_none());
    }

    #[test]
    fn what_the_font_does_not_draw_is_hidden() {
        let gone = characters_data::find("😀").expect("in the table").index();
        let kept = characters_data::find("👍").expect("in the table").index();
        let hidden = Hidden::find(|text| text != "😀");
        assert!(hidden.has(gone));
        assert!(!hidden.has(kept));
        assert!(Hidden::find(|_| true).is_empty());
        let wave = characters_data::find("👋").expect("in the table");
        let plain_only = Hidden::find(|text| text != wave.toned(3));
        assert_eq!(plain_only.untoned, [wave.index()]);
        assert!(plain_only.is_empty(), "the plain form stays listed");
    }

    #[test]
    fn a_character_is_drawn_when_a_font_with_real_shapes_has_it() {
        let listed = "Noto Sans\t20-7e 2192\nUnifont Upper\t1f8d8\nDejaVu\t7f-80 2193-2195\n";
        let have = ranges(listed);
        assert_eq!(have, [(0x20, 0x80), (0x2192, 0x2195)]);
        for c in ['a', '\u{80}', '\u{2192}', '\u{2195}'] {
            assert!(covers(&have, c), "{c}");
        }
        for c in ['\u{81}', '\u{2196}', '\u{1F8D8}', '\u{1}'] {
            assert!(!covers(&have, c), "{c}");
        }
        let hidden = Hidden::parse("missing\nnofont 9\nnofont 2\n").expect("an answer");
        assert!(hidden.lacks_font(2) && hidden.lacks_font(9) && !hidden.lacks_font(3));
        assert!(!hidden.has(2), "that is the other table");
    }
}
