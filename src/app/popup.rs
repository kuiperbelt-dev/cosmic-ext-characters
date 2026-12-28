//! What the popup holds while it is on screen, and how input moves around in it.

use cosmic::iced::window;

use super::chooser::{Chooser, MenuRow, Target};
use super::content::build_content;
use super::offer::Offer;
use crate::focus::Lookup;
use crate::layout;
use crate::model::{Content, Kind, Picked, Pos};
use crate::settings::Config;

/// Everything the popup holds while it is on screen. Dropped on hide.
pub struct Popup {
    pub id: window::Id,
    pub query: String,
    pub content: Content,
    pub top: usize,
    pub sel: Option<Pos>,
    pub config: Config,
    /// What had the focus when the popup opened.
    pub window: Lookup,
    /// "Frequently used" as table indices, read when the popup opened.
    recents: Vec<u32>,
    /// The skin tone popover, while it is open.
    pub chooser: Option<Chooser>,
    /// The toast offering to put back the tones just reset.
    pub undo: Option<UndoTones>,
    /// The list of keys is showing.
    pub help: bool,
    /// The emoji the pointer is pressing, and which press it is.
    pub(super) held: Option<(Pos, u64)>,
    presses: u64,
    /// What the status line says was copied, after a pick that left the popup open.
    pub flash: Option<Vec<String>>,
    /// Where the pointer was last heard of, on the panel.
    pointer: Option<(i32, i32)>,
    /// The query is to be selected once the field has the keyboard, so typing replaces it.
    pub(super) reselect: bool,
    /// A character that could not be inserted. This popup holds the keyboard, so it can copy the
    /// character once it has the keyboard, and only then say so.
    pub(super) copy: Option<PendingCopy>,
    /// The popup only takes the keyboard to copy, and draws nothing.
    pub silent: bool,
    /// The surface size is in the log already.
    pub(super) size_logged: bool,
    pub(super) sent_us: Option<u128>,
    /// How much of the panel there is room for.
    pub shape: layout::Shape,
    /// The line about Super+;, while there is one.
    offer: Option<Offer>,
}

/// The single emojis' tones as they were before "Reset tones".
pub struct UndoTones {
    /// Which reset this is, so an earlier one's timer leaves it alone.
    pub(super) n: u64,
    pub(super) tones: Vec<String>,
}

/// A character waiting for a surface with the keyboard to copy it from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingCopy {
    pub(super) text: String,
    /// The popup stays open afterwards (Shift+Enter).
    pub(super) stay: bool,
}

/// What a popup showed when Shift+Enter sent a character to the app, so the popup that comes
/// back looks the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resume {
    pub(super) query: String,
    pub(super) top: usize,
    pub(super) sel: Option<Pos>,
    /// Super+; was set up in this popup, which keeps saying so.
    pub(super) key_set: bool,
}

impl Popup {
    pub(super) fn new(
        id: window::Id,
        sent_us: u128,
        recents: Vec<u32>,
        config: Config,
        window: Lookup,
    ) -> Popup {
        let content = build_content("", &recents);
        let sel = content.first_cell();
        Popup {
            id,
            query: String::new(),
            sel,
            top: 0,
            content,
            config,
            window,
            recents,
            chooser: None,
            undo: None,
            help: false,
            held: None,
            presses: 0,
            flash: None,
            pointer: None,
            reselect: false,
            copy: None,
            silent: false,
            size_logged: false,
            sent_us: Some(sent_us),
            shape: layout::Shape::FULL,
            offer: None,
        }
    }

    /// What the selected cell holds.
    pub fn selected(&self) -> Option<Picked> {
        self.content.picked_at(self.sel?)
    }

    /// The emoji under the selection, if the selected cell is one.
    #[cfg(test)]
    pub fn selected_emoji(&self) -> Option<usize> {
        match self.selected()? {
            Picked::Emoji(i) => Some(i),
            Picked::Symbol(_) => None,
        }
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.content = build_content(&self.query, &self.recents);
        self.top = 0;
        self.sel = self.content.first_cell();
        self.flash = None;
        self.chooser = None;
        self.help = false;
        self.held = None;
    }

    /// The line about Super+;, unless the panel is too short for it.
    pub fn offer(&self) -> Option<&Offer> {
        self.offer
            .as_ref()
            .filter(|_| self.shape.grid_h >= layout::OFFER_H + layout::MIN_GRID_H)
    }

    pub fn set_offer(&mut self, offer: Option<Offer>) {
        self.offer = offer;
        self.scroll_to_selection();
    }

    /// The height the rows scroll in: the panel's grid, less the line about Super+;.
    pub fn grid_h(&self) -> u32 {
        match self.offer() {
            Some(_) => self.shape.grid_h - layout::OFFER_H,
            None => self.shape.grid_h,
        }
    }

    fn scroll_to_selection(&mut self) {
        if let Some(sel) = self.sel {
            self.top = self.content.top_to_show(self.top, sel.row, self.grid_h());
        }
    }

    /// The panel got more or less room.
    pub fn reshape(&mut self, shape: layout::Shape) {
        if self.shape != shape {
            self.shape = shape;
            self.scroll_to_selection();
        }
    }

    pub fn move_by(&mut self, rows: i32) {
        if let Some(sel) = self.sel {
            self.sel = Some(self.content.step_down(sel, rows));
            self.scroll_to_selection();
        }
        self.flash = None;
    }

    /// Moves by the rows in view, less one.
    pub fn page(&mut self, down: bool) {
        let rows = (self.grid_h() / layout::CELL).saturating_sub(1).max(1) as i32;
        self.move_by(if down { rows } else { -rows });
    }

    pub fn step(&mut self, forward: bool) {
        if let Some(sel) = self.sel {
            self.sel = Some(self.content.step_across(sel, forward));
            self.scroll_to_selection();
        }
        self.flash = None;
    }

    pub fn scroll(&mut self, rows: i32) {
        let max = self.content.max_top(self.grid_h()) as i32;
        self.top = (self.top as i32 + rows).clamp(0, max) as usize;
        self.chooser = None;
        self.held = None;
    }

    /// The category button to highlight: the section at the top of the view.
    pub fn current_kind(&self) -> Option<Kind> {
        let s = self.content.section_at(self.top)?;
        Some(self.content.sections()[s].kind)
    }

    /// The emoji with skin tones in the cell at `pos`.
    pub fn toned_at(&self, pos: Pos) -> Option<usize> {
        let Picked::Emoji(emoji) = self.content.picked_at(pos)? else {
            return None;
        };
        characters_data::get(emoji)
            .is_some_and(|e| e.has_tones())
            .then_some(emoji)
    }

    /// Opens the popover beside the cell at `pos`, if its emoji has tones.
    pub fn open_tones(&mut self, pos: Pos) {
        let Some(emoji) = self.toned_at(pos) else {
            return;
        };
        let Some(e) = characters_data::get(emoji) else {
            return;
        };
        self.sel = Some(pos);
        self.held = None;
        self.flash = None;
        self.help = false;
        self.chooser = Some(Chooser::new(
            Target::Own { emoji, at: pos },
            self.config.tone_for(e.text()),
            Vec::new(),
        ));
    }

    /// The popover for the selected cell, scrolled into view first.
    pub fn open_tones_selected(&mut self) {
        self.scroll_to_selection();
        if let Some(sel) = self.sel {
            self.open_tones(sel);
        }
    }

    /// The hand button: opens the default tone popover, or closes it.
    pub fn toggle_tone_menu(&mut self) {
        self.held = None;
        if self
            .chooser
            .as_ref()
            .is_some_and(|c| c.target == Target::Default)
        {
            self.chooser = None;
            return;
        }
        let mut rows = Vec::new();
        if !self.config.tone_overrides.is_empty() {
            rows.push(MenuRow::ResetTones);
        }
        rows.push(MenuRow::Insert);
        rows.push(MenuRow::Shortcuts);
        if self.offer == Some(Offer::Ask) {
            rows.push(MenuRow::SetKey);
        }
        self.help = false;
        self.chooser = Some(Chooser::new(
            Target::Default,
            self.config.default_tone,
            rows,
        ));
    }

    /// Closes the popover or the key list; false when neither was open.
    pub fn close_layer(&mut self) -> bool {
        let help = std::mem::take(&mut self.help);
        self.chooser.take().is_some() || help
    }

    /// Starts a press on an emoji with tones; the number tells a long press from an earlier one.
    pub(super) fn press(&mut self, pos: Pos) -> u64 {
        self.presses += 1;
        self.held = Some((pos, self.presses));
        self.sel = Some(pos);
        self.flash = None;
        self.presses
    }

    /// Where the cell at `pos` is drawn, in panel coordinates.
    pub fn cell_box(&self, pos: Pos) -> layout::Box2 {
        let above: u32 = (self.top..pos.row)
            .filter_map(|r| self.content.row(r))
            .map(|r| r.height())
            .sum();
        layout::Box2 {
            x: layout::GRID_X + pos.col as u32 * layout::CELL_W,
            y: layout::GRID_Y + above,
            w: layout::CELL_W,
            h: layout::CELL,
        }
    }

    /// The pointer is at `at` within the cell at `pos`. It takes the selection only once it has
    /// moved: cells that appear or change under a pointer that rests leave the selection alone.
    pub fn hover(&mut self, pos: Pos, at: (f32, f32)) {
        let cell = self.cell_box(pos);
        let now = (cell.x as i32 + at.0 as i32, cell.y as i32 + at.1 as i32);
        let moved = self.pointer.is_some_and(|was| was != now);
        self.pointer = Some(now);
        if moved && self.sel != Some(pos) {
            self.sel = Some(pos);
            self.flash = None;
        }
    }

    pub fn snapshot(&self) -> Resume {
        Resume {
            query: self.query.clone(),
            top: self.top,
            sel: self.sel,
            key_set: self.offer == Some(Offer::Done),
        }
    }

    /// Restores a view taken by [`Popup::snapshot`]: the query, the scroll and the selection, each as
    /// far as the content still has them.
    pub fn restore(&mut self, r: Resume) {
        self.set_query(r.query);
        self.reselect = true;
        if r.key_set {
            self.offer = Some(Offer::Done);
        }
        self.top = r.top.min(self.content.max_top(self.grid_h()));
        if let Some(sel) = r.sel.filter(|&s| self.content.item_at(s).is_some()) {
            self.sel = Some(sel);
        }
    }

    /// Goes `by` categories on from the one the selection is in, around at both ends. A search has
    /// no categories.
    pub fn step_category(&mut self, by: i32) {
        if !self.query.trim().is_empty() {
            return;
        }
        let row = self.sel.map_or(self.top, |s| s.row);
        let Some(at) = self.content.section_at(row) else {
            return;
        };
        let count = self.content.sections().len() as i32;
        let next = (at as i32 + by).rem_euclid(count) as usize;
        self.jump_to(self.content.sections()[next].kind);
    }

    pub fn jump_to(&mut self, kind: Kind) {
        let Some(s) = self.content.section_of(kind) else {
            return;
        };
        self.chooser = None;
        self.held = None;
        let header = self.content.section_row(s);
        self.top = header.min(self.content.max_top(self.grid_h()));
        self.sel = Some(Pos {
            row: header + 1,
            col: 0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_finds_the_symbol_and_the_selection_knows_it_is_one() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        p.set_query("U+2192".into());
        let c = p.content.section_of(Kind::Top).unwrap();
        p.sel = Some(Pos {
            row: p.content.section_row(c) + 1,
            col: 0,
        });
        let Some(Picked::Symbol(i)) = p.selected() else {
            panic!("a symbol is selected");
        };
        assert_eq!(characters_data::unicode::get(i).unwrap().ch(), '\u{2192}');
        assert_eq!(p.selected_emoji(), None);
    }

    #[test]
    fn a_resumed_popup_has_the_query_scroll_and_selection_it_had() {
        let mut a = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        a.set_query("face".into());
        a.move_by(3);
        a.step(true);
        a.scroll(2);
        let view = a.snapshot();
        let mut b = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        b.restore(view);
        assert_eq!(b.query, "face");
        assert_eq!((b.top, b.sel), (a.top, a.sel));
        assert_eq!(b.selected(), a.selected());
    }

    #[test]
    fn a_resumed_selection_that_no_longer_exists_falls_back_to_the_first_cell() {
        let mut b = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        b.restore(Resume {
            query: "zzzzqq".into(),
            top: 5,
            sel: Some(Pos { row: 9, col: 3 }),
            key_set: false,
        });
        assert_eq!(b.top, 0);
        assert_eq!(b.sel, None);
    }

    #[test]
    fn jumping_to_a_category_puts_its_header_on_top_and_selects_its_first_cell() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![3, 4],
            Config::default(),
            Lookup::Unsupported,
        );
        p.set_query(String::new());
        p.jump_to(Kind::Group(5));
        let s = p.content.section_of(Kind::Group(5)).unwrap();
        let header = p.content.section_row(s);
        assert_eq!(p.top, header);
        assert_eq!(
            p.sel,
            Some(Pos {
                row: header + 1,
                col: 0
            })
        );
        assert_eq!(p.current_kind(), Some(Kind::Group(5)));
    }

    #[test]
    fn arrow_keys_move_the_selection_and_scroll_to_keep_it_visible() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![3, 4],
            Config::default(),
            Lookup::Unsupported,
        );
        p.set_query(String::new());
        let start = p.sel.unwrap();
        for _ in 0..20 {
            p.move_by(1);
        }
        let sel = p.sel.unwrap();
        assert!(sel.row > start.row);
        assert!(p.top > 0, "the view followed the selection");
        let shown: u32 = (p.top..=sel.row)
            .filter_map(|r| p.content.row(r))
            .map(|r| r.height())
            .sum();
        assert!(shown <= layout::GRID_H, "the selected row is fully in view");
    }

    #[test]
    fn category_keys_go_round_every_category_the_last_one_too() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![3, 4],
            Config::default(),
            Lookup::Unsupported,
        );
        p.step_category(1);
        assert_eq!(p.content.kind_at(p.sel.unwrap()), Some(Kind::Group(0)));
        p.step_category(-1);
        p.step_category(-1);
        // Flags, at the very end, where the view cannot put its title on top.
        assert_eq!(p.content.kind_at(p.sel.unwrap()), Some(Kind::Group(8)));
        p.step_category(1);
        assert_eq!(p.content.kind_at(p.sel.unwrap()), Some(Kind::Recents));
    }

    #[test]
    fn a_resting_pointer_takes_the_selection_only_once_it_moves() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        let first = p.sel;
        let other = Pos { row: 2, col: 3 };
        p.hover(other, (10.0, 10.0));
        assert_eq!(p.sel, first, "the popup opened under the pointer");
        p.hover(other, (10.0, 10.0));
        assert_eq!(p.sel, first);
        p.hover(other, (11.0, 10.0));
        assert_eq!(p.sel, Some(other));
        // New results under the pointer, which has not moved on the panel.
        p.set_query("heart".into());
        let first = p.sel;
        p.hover(other, (11.0, 10.0));
        assert_eq!(p.sel, first);
    }

    #[test]
    fn scrolling_stops_at_both_ends() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![3, 4],
            Config::default(),
            Lookup::Unsupported,
        );
        p.set_query(String::new());
        p.scroll(-5);
        assert_eq!(p.top, 0);
        p.scroll(100_000);
        assert_eq!(p.top, p.content.max_top(layout::GRID_H));
    }

    #[test]
    fn typing_resets_the_view_to_the_first_result() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![3, 4],
            Config::default(),
            Lookup::Unsupported,
        );
        p.scroll(30);
        p.set_query("cat".into());
        assert_eq!(p.top, 0);
        assert_eq!(p.sel, Some(Pos { row: 1, col: 0 }));
        assert_eq!(
            characters_data::get(p.selected_emoji().unwrap())
                .unwrap()
                .text(),
            "🐈"
        );
    }

    fn waving() -> Popup {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        p.set_query("waving hand".into());
        p
    }

    #[test]
    fn an_emoji_with_tones_opens_its_popover_and_the_hand_button_replaces_it() {
        let mut p = waving();
        p.config.default_tone = 3;
        p.open_tones_selected();
        let wave = characters_data::find("👋").unwrap().index();
        let c = p.chooser.clone().expect("open");
        assert_eq!(
            c.target,
            Target::Own {
                emoji: wave,
                at: p.sel.unwrap()
            }
        );
        assert_eq!(c.focus, 3, "the tone it shows has the focus");
        p.toggle_tone_menu();
        assert_eq!(p.chooser.as_ref().map(|c| c.target), Some(Target::Default));
        p.toggle_tone_menu();
        assert!(p.chooser.is_none());
        assert!(
            !p.close_layer(),
            "nothing open: Escape then hides the popup"
        );
    }

    #[test]
    fn an_emoji_without_tones_gets_no_popover() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        p.set_query("grinning face".into());
        p.open_tones_selected();
        assert!(p.chooser.is_none());
    }

    #[test]
    fn typing_scrolling_and_jumping_close_the_popover() {
        let mut p = waving();
        p.open_tones_selected();
        p.set_query("waving han".into());
        assert!(p.chooser.is_none());
        p.open_tones_selected();
        p.scroll(1);
        assert!(p.chooser.is_none());
        p.set_query(String::new());
        p.toggle_tone_menu();
        p.jump_to(Kind::Group(1));
        assert!(p.chooser.is_none());
    }

    #[test]
    fn a_cell_is_placed_by_the_rows_above_it() {
        let p = Popup::new(
            window::Id::unique(),
            0,
            vec![],
            Config::default(),
            Lookup::Unsupported,
        );
        // Padding and border 13, field 40, gap 8: the grid starts 61 down, its header is 28.
        let at = p.cell_box(Pos { row: 2, col: 3 });
        assert_eq!((at.x, at.y), (13 + 3 * 44, 61 + 28 + 40));
    }

    #[test]
    fn page_keys_move_a_screen_less_one_row_and_less_on_a_short_panel() {
        let mut p = Popup::new(
            window::Id::unique(),
            0,
            vec![3, 4],
            Config::default(),
            Lookup::Unsupported,
        );
        p.jump_to(Kind::Group(0));
        let start = p.sel.unwrap().row;
        p.page(true);
        assert_eq!(p.sel.unwrap().row, start + 6);
        p.page(false);
        assert_eq!(p.sel.unwrap().row, start);
        p.shape = layout::Shape {
            grid_h: 134,
            bar: false,
        };
        p.page(true);
        assert_eq!(p.sel.unwrap().row, start + 2);
    }
}
