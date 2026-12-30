//! Super+; in the viewer: the line that offers it while it is not set, and the switch in Settings.

use cosmic::iced::keyboard::{Key as Pressed, Modifiers, key::Named};
use cosmic_shortcuts::Binding;

use super::app::Viewer;
use crate::keys::{self, Setup, State};

/// What the line and the switch ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyMessage {
    SetUp,
    NotNow,
    /// Takes back what "Set up" did just now.
    Undo,
    Switch(bool),
    /// Takes the key from what has it.
    Replace,
    /// "Use another key…": the next key press is the shortcut.
    Record,
    /// Stops waiting for that press.
    Cancel,
}

/// The key as the viewer last saw it.
pub struct Key {
    setup: Setup,
    /// None when the shortcut files cannot be read.
    pub state: Option<State>,
    answered: bool,
    /// The line is kept away, as check scripts ask.
    quiet: bool,
    /// "Set up" was pressed in this window, whose line keeps saying what came of it.
    pub just_set: bool,
    /// The last change did not happen.
    pub failed: bool,
    /// The next key press is taken as the shortcut.
    pub recording: bool,
    /// The key just pressed there, and what already has it.
    pub refused: Option<(String, String)>,
}

/// The line's height with the space under it: one row of a button, or two where there is no room for one.
fn row_h() -> u32 {
    let sp = cosmic::theme::spacing();
    u32::from(sp.space_l) + 2 * u32::from(sp.space_xxs)
}

/// The words over the buttons.
fn two_rows_h() -> u32 {
    let sp = cosmic::theme::spacing();
    u32::from(sp.space_l) + 20 + 3 * u32::from(sp.space_xxs) + u32::from(sp.space_xs)
}
/// the room from which the line is one row.
pub const ONE_ROW_W: u32 = 580;

impl Viewer {
    /// Starts showing the key. Without a `setup` there is no line and no switch; without `line`,
    /// only the switch.
    pub fn find_key(&mut self, setup: Option<Setup>, line: bool) {
        self.key = setup.map(|setup| Key {
            setup,
            state: None,
            answered: false,
            quiet: !line,
            just_set: false,
            failed: false,
            recording: false,
            refused: None,
        });
        self.refresh_key();
    }

    /// Reads the key again: COSMIC Settings, the notification and the command change it too.
    pub fn refresh_key(&mut self) {
        let Some(key) = &mut self.key else {
            return;
        };
        key.state = keys::state(&key.setup)
            .map_err(|_| {
                cosmic_ext_log::warning!("shortcuts-unreadable", "The shortcuts could not be read")
            })
            .ok();
        key.answered = key.setup.answered();
        self.refit();
    }

    pub fn offers_key(&self) -> bool {
        self.key.as_ref().is_some_and(|k| {
            !k.quiet
                && (k.just_set
                    || !k.answered
                        && k.state
                            .as_ref()
                            .is_some_and(|s| !matches!(s, State::Ours | State::Elsewhere(_))))
        })
    }

    /// The height the line takes above the panes.
    pub fn offer_height(&self) -> u32 {
        match self.offers_key() {
            false => 0,
            true if self.room < ONE_ROW_W => two_rows_h(),
            true => row_h(),
        }
    }

    pub fn change_key(&mut self, message: KeyMessage) {
        let Some(key) = &mut self.key else {
            return;
        };
        key.refused = None;
        key.recording = message == KeyMessage::Record;
        let setup = &key.setup;
        // A key that something else has is refused without an error, and shows as taken.
        let done = match message {
            KeyMessage::SetUp | KeyMessage::Switch(true) => keys::install(setup, false).map(drop),
            KeyMessage::Replace => keys::install(setup, true).map(drop),
            KeyMessage::Switch(false) => {
                setup.mark_answered();
                keys::switch_off(setup)
            }
            KeyMessage::NotNow => {
                setup.mark_answered();
                Ok(())
            }
            KeyMessage::Undo => keys::switch_off(setup).map(|()| setup.unmark_answered()),
            KeyMessage::Record | KeyMessage::Cancel => Ok(()),
        };
        key.failed = done
            .map_err(|_| {
                cosmic_ext_log::error!("shortcut-change-failed", "The shortcut was not changed")
            })
            .is_err();
        self.refresh_key();
        if let Some(key) = &mut self.key {
            key.just_set = match message {
                KeyMessage::SetUp => key.state == Some(State::Ours),
                KeyMessage::Undo | KeyMessage::Switch(_) | KeyMessage::NotNow => false,
                KeyMessage::Replace | KeyMessage::Record | KeyMessage::Cancel => key.just_set,
            };
        }
        self.refit();
    }

    pub fn recording_key(&self) -> bool {
        self.key.as_ref().is_some_and(|k| k.recording)
    }

    /// A key press while a shortcut is being recorded. Escape gives up; a press that cannot be a
    /// shortcut is waited out.
    pub fn record_key(&mut self, pressed: &Pressed, modifiers: Modifiers) {
        if *pressed == Pressed::Named(Named::Escape) {
            return self.change_key(KeyMessage::Cancel);
        }
        let (Some(key), Some(binding)) = (&mut self.key, chord(pressed, modifiers)) else {
            return;
        };
        key.recording = false;
        let setup = &key.setup;
        let done = keys::key_state(setup, &binding).and_then(|state| match state {
            State::Taken(what) => {
                key.refused = Some((keys::label(&binding), what));
                Ok(())
            }
            _ => keys::install_on(setup, &binding, false).map(drop),
        });
        key.failed = done
            .map_err(|_| {
                cosmic_ext_log::error!("shortcut-change-failed", "The shortcut was not changed")
            })
            .is_err();
        self.refresh_key();
    }
}

/// The shortcut a press stands for: a letter, digit, sign or function key held with Super, Ctrl
/// or Alt.
fn chord(pressed: &Pressed, modifiers: Modifiers) -> Option<Binding> {
    let held = [
        (modifiers.logo(), "Super"),
        (modifiers.control(), "Ctrl"),
        (modifiers.alt(), "Alt"),
    ];
    if !held.iter().any(|(down, _)| *down) {
        return None;
    }
    let name = match pressed {
        Pressed::Character(c) if c == " " => "space".to_owned(),
        Pressed::Character(c) => keys::PUNCTUATION
            .iter()
            .find(|(sign, _)| sign == c)
            .map_or_else(|| c.to_string(), |(_, name)| (*name).to_owned()),
        Pressed::Named(n) => {
            let name = format!("{n:?}");
            let number = name.strip_prefix('F')?;
            number.parse::<u8>().ok()?;
            name
        }
        _ => return None,
    };
    let mut text = String::new();
    for (down, word) in held.into_iter().chain([(modifiers.shift(), "Shift")]) {
        if down {
            text.push_str(word);
            text.push('+');
        }
    }
    text.push_str(&name);
    Binding::parse(&text).ok()
}

#[cfg(test)]
#[path = "key_tests.rs"]
mod tests;
