//! The line in the popup that offers Super+; while it is not set up.

use cosmic::app::Task;
use cosmic::widget::text_input;

use super::{Characters, Message, search_id};
use crate::keys::{self, Setup, State};

/// What the line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The key is free: "Set up" and "Not now".
    Ask,
    /// Something else has the key, by the name to show for it.
    Taken(String),
    /// It has just been set up here: "Undo".
    Done,
    /// The shortcuts could not be changed.
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferAction {
    SetUp,
    NotNow,
    Undo,
    /// The viewer's settings, where a key that something else has can be taken or changed.
    Settings,
}

/// The line a popup opens with: none once the question has been answered or the key is ours.
pub(super) fn offer_now(setup: &Setup) -> Option<Offer> {
    if setup.answered() {
        return None;
    }
    match keys::state(setup) {
        Ok(State::Free) => Some(Offer::Ask),
        Ok(State::Taken(what)) => Some(Offer::Taken(what)),
        Ok(State::Ours | State::Elsewhere(_)) => None,
        Err(_) => {
            cosmic_ext_log::warning!("shortcuts-unreadable", "The shortcuts could not be read");
            None
        }
    }
}

impl Characters {
    pub(super) fn offer_action(&mut self, action: OfferAction) -> Task<Message> {
        if action == OfferAction::Settings {
            super::deliver::open_settings();
            return self.hide();
        }
        let (Some(setup), Some(p)) = (&self.keys, &mut self.popup) else {
            return Task::none();
        };
        p.chooser = None;
        let next = match action {
            OfferAction::SetUp => {
                match keys::install(setup, false).and_then(|_| keys::state(setup)) {
                    Ok(State::Ours | State::Elsewhere(_)) => Some(Offer::Done),
                    Ok(State::Taken(what)) => Some(Offer::Taken(what)),
                    Ok(State::Free) => Some(Offer::Failed),
                    Err(_) => {
                        cosmic_ext_log::error!(
                            "shortcut-change-failed",
                            "The shortcut was not changed"
                        );
                        Some(Offer::Failed)
                    }
                }
            }
            OfferAction::NotNow => {
                setup.mark_answered();
                None
            }
            OfferAction::Undo => match keys::switch_off(setup) {
                Ok(()) => {
                    setup.unmark_answered();
                    offer_now(setup)
                }
                Err(_) => {
                    cosmic_ext_log::error!(
                        "shortcut-change-failed",
                        "The shortcut was not changed"
                    );
                    Some(Offer::Failed)
                }
            },
            OfferAction::Settings => return Task::none(),
        };
        p.set_offer(next);
        text_input::focus(search_id())
    }
}
