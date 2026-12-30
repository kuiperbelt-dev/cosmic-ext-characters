//! The viewer's state and what each message does to it.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use characters_data::unicode;
use cosmic::app::{Core, Task};
use cosmic::iced::event::{self, Event};
use cosmic::iced::keyboard::{self, Key};
use cosmic::iced::{Subscription, mouse, window};
use cosmic::widget::about::About;
use cosmic::widget::menu::{self, KeyBind, key_bind::Modifier};
use cosmic::widget::{self, text_input};
use cosmic::{Application, Element, executor};
use cosmic_ext_parts::drawer;
use cosmic_ext_parts::feedback::feedback_link;
use cosmic_ext_parts::menus::Menus;

use super::entry::Entry;
use super::key::{Key as QuickKey, KeyMessage};
use super::keys::{self, Action, KEYS};
use super::sets::{self, Listing, SETS};
use super::shape::{self, Shape};
use super::{focus, fonts, view};
use crate::app::{now_secs, top_picks};
use crate::keymap;
use crate::model::{CELL_H, Content, Items, Kind, Picked, Pos, Section};
use crate::recents::{Favorites, Recents};
use crate::settings::Config;
use crate::{APP_ID, NAME, fl};

pub const WINDOW: (f32, f32) = (1080.0, 680.0);
const MIN_WINDOW: (f32, f32) = (360.0, 400.0);
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// The developer name in the metainfo file.
const AUTHOR: &str = "Preston Brown";
/// The narrowest the panes are with a drawer beside them.
const NEEDS: f32 = 648.0;
/// The detail strip under the grid of a window too narrow for the pane.
pub const STRIP_H: u32 = 96;
/// The narrowest header that holds the search box beside the menus.
const HEADER_SEARCH_W: u32 = 460;
const FLASH: Duration = Duration::from_millis(1800);
/// How long the drawer takes to be in the widget tree.
const DRAWN: Duration = Duration::from_millis(60);
/// How many fonts the detail pane samples.
pub const FONT_SAMPLES: usize = 4;
/// How many rows one wheel notch moves.
const WHEEL_ROWS: f32 = 2.0;

/// Window height not taken by the grid: the header and the padding around the panes.
fn chrome_h() -> u32 {
    48 + 2 * u32::from(cosmic::theme::spacing().space_xs)
}

/// The search box over the panes of a window whose header has no room for it.
pub fn search_h() -> u32 {
    32 + 2 * u32::from(cosmic::theme::spacing().space_xxs)
}

/// What a copy puts on the clipboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyAs {
    Character,
    Code,
    Html,
}

/// What the context drawer shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawer {
    Settings,
    Shortcuts,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Quit,
    Copy,
    CopyCode,
    CopyHtml,
    Favorite,
    Search,
    Sidebar,
    Settings,
    Shortcuts,
    About,
}

impl menu::Action for MenuAction {
    type Message = Message;

    fn message(&self) -> Message {
        match self {
            MenuAction::Quit => Message::Close,
            MenuAction::Copy => Message::Copy(CopyAs::Character),
            MenuAction::CopyCode => Message::Copy(CopyAs::Code),
            MenuAction::CopyHtml => Message::Copy(CopyAs::Html),
            MenuAction::Favorite => Message::ToggleFavorite,
            MenuAction::Search => Message::FocusSearch,
            MenuAction::Sidebar => Message::ToggleSidebar,
            MenuAction::Settings => Message::ToggleDrawer(Drawer::Settings),
            MenuAction::Shortcuts => Message::ToggleDrawer(Drawer::Shortcuts),
            MenuAction::About => Message::ToggleDrawer(Drawer::About),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Query(String),
    /// Typed while no field had the keyboard: the search takes it.
    Typed(String),
    /// An entry in the sidebar.
    Show(Listing),
    /// Adds the selected character to the favorites, or takes it out.
    ToggleFavorite,
    Select(Pos),
    /// Double-click or Enter on a cell: copy it as the character.
    Copy(CopyAs),
    Step(bool),
    Move(i32),
    Scroll(i32),
    Resized(f32, f32),
    /// The sidebar entry before (-1) or after (1) the one in view.
    Entry(i32),
    /// Opens the context drawer on a page, or closes it when it shows that page.
    ToggleDrawer(Drawer),
    CloseDrawer,
    /// Shows or hides the sidebar; in a narrow window, opens it over the grid or closes it.
    ToggleSidebar,
    SetAtCursor(bool),
    /// Whether picking in the popup inserts into the app, or only copies.
    SetInsert(bool),
    /// The default skin tone.
    SetTone(u8),
    /// The drawer is drawn: the keyboard goes to it.
    FocusDrawer,
    OpenUrl(String),
    Close,
    Surface(cosmic::surface::Action<Message>),
    Fonts(u32, Vec<String>),
    FlashDone(u64),
    /// The clipboard holder for a copy started (true) or could not run (false).
    Held(String, bool),
    /// Escape; true when a widget took the key.
    Escape(bool),
    /// Shows or hides the encodings, block and category of the selected character.
    ToggleDetails,
    /// The window got the keyboard: the search field takes it.
    FocusSearch,
    /// The line that offers Super+;, or the switch for it.
    Key(KeyMessage),
    /// A key press while a shortcut is being recorded.
    Pressed(Key, keyboard::Modifiers),
    /// Another start asked this window to come forward, searching for the query when it has one.
    Raise(String),
}

pub struct Viewer {
    core: Core,
    pub query: String,
    /// The sidebar entry in view.
    pub listing: Listing,
    pub recent: Vec<u32>,
    pub favorites: Favorites,
    pub counts: Vec<usize>,
    pub content: Content,
    pub top: usize,
    pub sel: Option<Pos>,
    /// Families per character; None while fontconfig is being asked.
    pub fonts: HashMap<u32, Option<Vec<&'static str>>>,
    pub flash: Option<CopyAs>,
    flashes: u64,
    view_h: u32,
    width: u32,
    height: u32,
    /// The width the panes have: the window's, less the drawer beside them.
    pub room: u32,
    /// Whether a window with room for the sidebar beside the grid shows it.
    pub sidebar: bool,
    /// Whether a narrow window has the sidebar open over the grid.
    pub sidebar_over: bool,
    /// Cells in a row of a set's grid, as last laid out.
    cols: usize,
    /// "Details" is open in the detail pane.
    pub details: bool,
    pub drawer: Option<Drawer>,
    /// The skin tones by name, for the settings' dropdown.
    pub tone_names: Vec<String>,
    pub about: About,
    pub config: Config,
    pub binds: HashMap<KeyBind, MenuAction>,
    pub(super) menus: Menus<Message>,
    /// Super+; as this window last saw it.
    pub(super) key: Option<QuickKey>,
}

/// The sidebar's entries, top to bottom.
pub fn entries() -> Vec<Listing> {
    [Listing::Recent, Listing::Favorites]
        .into_iter()
        .chain((0..characters_data::group_names().len()).map(Listing::Emoji))
        .chain((0..SETS.len()).map(Listing::Set))
        .chain([Listing::All])
        .collect()
}

fn about() -> About {
    About::default()
        .name(NAME)
        .icon(widget::icon::from_name(APP_ID))
        .version(env!("CARGO_PKG_VERSION"))
        .author(AUTHOR)
        .comments(fl!("about-comments"))
        .license(env!("CARGO_PKG_LICENSE"))
        .license_url("https://spdx.org/licenses/GPL-3.0-or-later")
        .links([
            (fl!("about-repository"), REPOSITORY.to_owned()),
            (
                fl!("about-feedback"),
                feedback_link("characters", env!("CARGO_PKG_VERSION")),
            ),
        ])
}

/// The keys the menu prints beside its entries.
fn menu_binds() -> HashMap<KeyBind, MenuAction> {
    let ctrl = vec![Modifier::Ctrl];
    [
        (ctrl.clone(), "q", MenuAction::Quit),
        (ctrl.clone(), "c", MenuAction::Copy),
        (
            vec![Modifier::Ctrl, Modifier::Shift],
            "c",
            MenuAction::CopyCode,
        ),
        (ctrl.clone(), "h", MenuAction::CopyHtml),
        (ctrl.clone(), "d", MenuAction::Favorite),
        (ctrl.clone(), "f", MenuAction::Search),
        (ctrl.clone(), ",", MenuAction::Settings),
        (ctrl, "?", MenuAction::Shortcuts),
    ]
    .map(|(modifiers, key, action)| {
        let key = Key::Character(key.into());
        (KeyBind { modifiers, key }, action)
    })
    .into()
}

/// Family names live for the whole process: iced fonts name their family with a `'static` string.
fn intern(name: &str) -> &'static str {
    static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut names = NAMES.lock().expect("name list lock");
    if let Some(n) = names.iter().find(|n| **n == name) {
        return n;
    }
    let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.push(leaked);
    leaked
}

/// What a search finds, one to a row: what comes first in the popup, then emoji, then every
/// named character.
fn found(query: &str) -> Vec<u32> {
    let hidden = crate::drawable::hidden();
    let top = top_picks(query).into_iter();
    let emoji = characters_data::search(query)
        .into_iter()
        .map(|h| Picked::Emoji(h.index));
    let symbols = unicode::search(query)
        .into_iter()
        .filter(|&i| unicode::get(i as usize).is_some_and(|c| !characters_data::is_picture(c.ch())))
        .map(|i| Picked::Symbol(i as usize));
    let mut seen = std::collections::HashSet::new();
    top.chain(emoji)
        .chain(symbols)
        .filter(|p| !matches!(p, Picked::Emoji(e) if hidden.has(*e)))
        .map(Picked::item)
        .filter(|&i| seen.insert(i))
        .collect()
}

/// What the grid lists for a query or, with none, a sidebar entry.
pub fn build_content(query: &str, listing: Listing, mine: &[u32], cols: usize) -> Content {
    if !query.trim().is_empty() {
        let hits = found(query);
        return Content::with_cols(
            1,
            vec![Section {
                title: fl!("viewer-matches", count = hits.len()),
                kind: Kind::Results,
                items: Items::List(hits),
            }],
        );
    }
    let sections = match listing {
        Listing::Emoji(g) => vec![sets::emoji_section(g)],
        Listing::Set(i) => SETS
            .get(i)
            .map_or_else(Vec::new, |s| sets::sections_of(&s.members())),
        Listing::All => sets::all_sections(),
        Listing::Recent => sets::picked_section(fl!("viewer-recent"), mine),
        Listing::Favorites => sets::picked_section(fl!("viewer-favorites"), mine),
    };
    Content::with_cols(cols, sections)
}

impl Viewer {
    pub(super) fn new(core: Core, query: String, menus: Menus<Message>) -> Viewer {
        let counts = SETS.iter().map(|s| s.members().len()).collect();
        let content = build_content(&query, Listing::Emoji(0), &[], shape::MAX_COLS);
        Viewer {
            core,
            sel: content.first_cell(),
            content,
            query,
            listing: Listing::Emoji(0),
            recent: recent_items(),
            favorites: Favorites::load(Favorites::default_path()),
            counts,
            top: 0,
            fonts: HashMap::new(),
            flash: None,
            flashes: 0,
            view_h: WINDOW.1 as u32 - chrome_h(),
            width: WINDOW.0 as u32,
            height: WINDOW.1 as u32,
            room: WINDOW.0 as u32,
            sidebar: true,
            sidebar_over: false,
            cols: shape::MAX_COLS,
            details: false,
            drawer: None,
            tone_names: (0..6).map(fl::tone_name).collect(),
            about: about(),
            config: Config::default(),
            binds: menu_binds(),
            menus,
            key: None,
        }
    }

    /// Fits the panes again after something above them came or went.
    pub(super) fn refit(&mut self) {
        self.relayout(self.width, self.height);
    }

    /// Fits the panes to the window, the sidebar and the drawer.
    fn relayout(&mut self, width: u32, height: u32) {
        (self.width, self.height) = (width, height);
        self.room = drawer::content_room(width as f32, NEEDS, self.drawer.is_some()) as u32;
        let narrow = shape::shape(self.room) == Shape::Narrow;
        self.sidebar_over &= narrow;
        let cols = shape::cols(self.room, self.sidebar);
        let taken = chrome_h()
            + self.offer_height()
            + if self.search_in_header() {
                0
            } else {
                search_h()
            }
            + match shape::shape(self.room) {
                Shape::Wide => 0,
                Shape::Medium | Shape::Narrow => STRIP_H,
            };
        self.view_h = height.saturating_sub(taken).max(CELL_H);
        // A new number of columns moves every cell; the selection stays on its character.
        if self.cols != cols {
            self.cols = cols;
            let item = self.sel.and_then(|p| self.content.item_at(p));
            self.content = self.listed();
            self.top = 0;
            self.sel = item
                .and_then(|i| self.content.pos_of(i))
                .or_else(|| self.content.first_cell());
        }
        self.scroll_to_selection();
    }

    pub fn search_in_header(&self) -> bool {
        self.width >= HEADER_SEARCH_W
    }

    /// Whether the sidebar is in view.
    pub fn sidebar_shown(&self) -> bool {
        match shape::shape(self.room) {
            Shape::Narrow => self.sidebar_over,
            Shape::Wide | Shape::Medium => self.sidebar,
        }
    }

    /// The window's width, which places the drawer.
    pub fn drawer_place(&self) -> drawer::Place {
        drawer::place(self.width as f32, NEEDS)
    }

    /// Height of the area the grid scrolls in.
    pub fn view_height(&self) -> u32 {
        self.view_h
    }

    /// The emoji or symbol under the selection.
    pub fn selected(&self) -> Option<Entry> {
        Entry::of(self.content.picked_at(self.sel?)?)
    }

    pub fn favorite_items(&self) -> Vec<u32> {
        sets::items_of(self.favorites.all())
    }

    pub fn selected_is_favorite(&self) -> bool {
        self.selected()
            .is_some_and(|e| self.favorites.contains(&e.plain()))
    }

    fn listed(&self) -> Content {
        let mine = match self.listing {
            Listing::Recent => self.recent.clone(),
            Listing::Favorites => self.favorite_items(),
            _ => Vec::new(),
        };
        build_content(&self.query, self.listing, &mine, self.cols)
    }

    fn toggle_favorite(&mut self) -> Task<Message> {
        let Some(e) = self.selected() else {
            return Task::none();
        };
        self.favorites.toggle(&e.plain());
        if self.listing != Listing::Favorites || !self.query.trim().is_empty() {
            return Task::none();
        }
        // The list changed under the selection, which stays at its place in the grid.
        let at = self.sel;
        self.content = self.listed();
        self.top = self.top.min(self.content.max_top(self.view_h));
        self.sel = at
            .filter(|&p| self.content.item_at(p).is_some())
            .or_else(|| self.content.first_cell());
        self.selection_changed()
    }

    fn rebuild(&mut self) -> Task<Message> {
        self.content = self.listed();
        self.top = 0;
        self.sel = self.content.first_cell();
        self.flash = None;
        self.selection_changed()
    }

    fn scroll_to_selection(&mut self) {
        if let Some(sel) = self.sel {
            self.top = self.content.top_to_show(self.top, sel.row, self.view_h);
        }
    }

    /// Asks fontconfig which fonts have the selected character, once per character.
    fn selection_changed(&mut self) -> Task<Message> {
        // Emoji draw in the color font; only a symbol's fonts are asked about.
        let Some(Entry::Symbol(c)) = self.selected() else {
            return Task::none();
        };
        let cp = c.ch() as u32;
        if self.fonts.contains_key(&cp) {
            return Task::none();
        }
        self.fonts.insert(cp, None);
        cosmic::task::future(async move {
            let found = tokio::task::spawn_blocking(move || fonts::families_with(cp))
                .await
                .unwrap_or_default();
            Message::Fonts(cp, found)
        })
    }

    fn copy(&mut self, how: CopyAs) -> Task<Message> {
        let Some(e) = self.selected() else {
            return Task::none();
        };
        let text = match how {
            CopyAs::Character => e.text(&self.config),
            CopyAs::Code => e.code(&self.config),
            CopyAs::Html => e.html(&self.config),
        };
        cosmic_ext_log::debug!("copied", "copied");
        // Closing right after a copy must not end the process before the holder has the text.
        let holding = crate::leave::Unfinished::start();
        let mut picks = Recents::load(Recents::default_path());
        picks.record(&e.plain(), now_secs());
        self.recent = recent_items();
        self.flash = Some(how);
        self.flashes += 1;
        let n = self.flashes;
        Task::batch([
            // A separate process keeps the text on the clipboard after this window is closed.
            cosmic::task::future(async move {
                let held = {
                    let text = text.clone();
                    tokio::task::spawn_blocking(move || {
                        let _holding = holding;
                        crate::hold::spawn(&text)
                    })
                    .await
                    .unwrap_or(false)
                };
                Message::Held(text, held)
            }),
            cosmic::task::future(async move {
                tokio::time::sleep(FLASH).await;
                Message::FlashDone(n)
            }),
        ])
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Query(q) => {
                self.query = q;
                self.rebuild()
            }
            Message::Typed(text) => {
                self.query.push_str(&text);
                // The matches are not left under the sidebar of a narrow window.
                self.sidebar_over = false;
                let listed = self.rebuild();
                let field = text_input::focus(search_id())
                    .chain(text_input::move_cursor_to_end(search_id()));
                Task::batch([listed, field])
            }
            Message::Show(listing) => {
                if listing == Listing::Recent {
                    // The popup records picks too.
                    self.recent = recent_items();
                }
                self.listing = listing;
                self.sidebar_over = false;
                self.query.clear();
                self.rebuild()
            }
            Message::ToggleFavorite => self.toggle_favorite(),
            Message::Select(pos) => {
                self.sel = Some(pos);
                self.flash = None;
                self.selection_changed()
            }
            Message::Copy(how) => self.copy(how),
            Message::Step(forward) => {
                if let Some(sel) = self.sel {
                    self.sel = Some(self.content.step_across(sel, forward));
                    self.scroll_to_selection();
                }
                self.flash = None;
                self.selection_changed()
            }
            Message::Move(rows) => {
                if let Some(sel) = self.sel {
                    self.sel = Some(self.content.step_down(sel, rows));
                    self.scroll_to_selection();
                }
                self.flash = None;
                self.selection_changed()
            }
            Message::Scroll(rows) => {
                let max = self.content.max_top(self.view_h) as i32;
                self.top = (self.top as i32 + rows).clamp(0, max) as usize;
                Task::none()
            }
            Message::Resized(width, height) => {
                self.relayout(width as u32, height as u32);
                Task::none()
            }
            Message::Entry(by) => {
                let all = entries();
                let at = all.iter().position(|&e| e == self.listing).unwrap_or(0);
                let next = (at as i32 + by).rem_euclid(all.len() as i32) as usize;
                self.handle(Message::Show(all[next]))
            }
            Message::ToggleDrawer(drawer) if self.drawer == Some(drawer) => {
                self.handle(Message::CloseDrawer)
            }
            Message::ToggleDrawer(drawer) => {
                if drawer == Drawer::Settings {
                    self.config = Config::load();
                    self.refresh_key();
                }
                self.drawer = Some(drawer);
                self.refit();
                // The drawer's controls exist only once it has been drawn.
                cosmic::task::future(async {
                    tokio::time::sleep(DRAWN).await;
                    Message::FocusDrawer
                })
            }
            Message::FocusDrawer => {
                cosmic::iced::advanced::widget::operate(focus::focus_before(drawer_page_id()))
            }
            Message::CloseDrawer => {
                if self.recording_key() {
                    self.change_key(KeyMessage::Cancel);
                }
                self.drawer = None;
                self.refit();
                text_input::focus(search_id())
            }
            Message::ToggleSidebar => {
                if shape::shape(self.room) == Shape::Narrow {
                    self.sidebar_over = !self.sidebar_over;
                } else {
                    self.sidebar = !self.sidebar;
                    self.refit();
                }
                Task::none()
            }
            Message::SetAtCursor(on) => {
                self.config.change(|c| c.at_cursor = on);
                Task::none()
            }
            Message::SetInsert(on) => {
                self.config.change(|c| c.copy_only = !on);
                Task::none()
            }
            Message::SetTone(tone) => {
                self.config.change(|c| c.default_tone = tone);
                Task::none()
            }
            Message::OpenUrl(url) => {
                open_url(url);
                Task::none()
            }
            Message::Close => crate::leave::leave(),
            Message::Surface(action) => {
                self.menus.send(action);
                Task::none()
            }
            Message::Fonts(cp, families) => {
                let names = families
                    .iter()
                    .take(FONT_SAMPLES)
                    .map(|f| intern(f))
                    .collect();
                self.fonts.insert(cp, Some(names));
                Task::none()
            }
            Message::Held(text, held) => {
                if held {
                    Task::none()
                } else {
                    cosmic_ext_log::warning!(
                        "clipboard-holder-failed",
                        "No clipboard holder; copying from this window"
                    );
                    cosmic::iced::clipboard::write(text)
                }
            }
            Message::FlashDone(n) => {
                if n == self.flashes {
                    self.flash = None;
                }
                Task::none()
            }
            Message::ToggleDetails => {
                self.details = !self.details;
                Task::none()
            }
            Message::FocusSearch => {
                self.refresh_key();
                text_input::focus(search_id())
            }
            Message::Key(message) => {
                self.change_key(message);
                Task::none()
            }
            Message::Pressed(key, modifiers) => {
                self.record_key(&key, modifiers);
                Task::none()
            }
            Message::Raise(query) => {
                let mut tasks = Vec::new();
                if !query.trim().is_empty() {
                    self.query = query;
                    tasks.push(self.rebuild());
                }
                if let Some(id) = self.core.main_window_id() {
                    tasks.push(window::minimize::<cosmic::Action<Message>>(id, false));
                    tasks.push(window::gain_focus::<cosmic::Action<Message>>(id));
                }
                tasks.push(text_input::focus(search_id()));
                Task::batch(tasks)
            }
            Message::Escape(captured) => {
                if self.menus.escape(captured) {
                    Task::none()
                } else if self.sidebar_over {
                    self.sidebar_over = false;
                    Task::none()
                } else if self.drawer.is_some() {
                    self.handle(Message::CloseDrawer)
                } else if self.query.is_empty() {
                    Task::none()
                } else {
                    self.query.clear();
                    self.rebuild()
                }
            }
        }
    }
}

/// How many characters "Recent" lists.
const RECENT_SHOWN: usize = 100;

/// What was copied or picked last, as items of a mixed list.
fn recent_items() -> Vec<u32> {
    let picks = Recents::load(Recents::default_path());
    let mut out = sets::items_of(picks.latest(usize::MAX).into_iter());
    out.truncate(RECENT_SHOWN);
    out
}

/// Marks the page in the context drawer, after the drawer's own Close button.
pub fn drawer_page_id() -> widget::Id {
    widget::Id::new("viewer-drawer-page")
}

pub fn search_id() -> widget::Id {
    widget::Id::new("viewer-search")
}

/// How the viewer starts: with the query of `--search TEXT`, or its settings open for `--settings`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Start {
    pub query: String,
    pub settings: bool,
}

fn start_from(args: &[String]) -> Start {
    match args {
        [flag, q, ..] if flag == "--search" => Start {
            query: q.clone(),
            settings: false,
        },
        [flag, ..] if flag == "--settings" => Start {
            query: String::new(),
            settings: true,
        },
        _ => Start::default(),
    }
}

/// Runs the viewer window until it closes. `args` are what followed `viewer` on the command line.
pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let start = start_from(args);
    let query = start.query.clone();
    let socket = crate::ipc::viewer_socket_path();
    let claim = match crate::ipc::claim(&socket) {
        Ok(Some((claim, listener))) => {
            crate::ipc::set_listener(listener);
            Some(claim)
        }
        Ok(None) => {
            if crate::ipc::raise_viewer(&socket, &query).is_ok() {
                cosmic_ext_log::debug!("viewer-raised", "viewer already open, raised it");
                return Ok(());
            }
            None
        }
        Err(e) => {
            cosmic_ext_log::warning!(
                "viewer-socket-unavailable",
                "The viewer's socket is unavailable: {e}"
            );
            None
        }
    };
    let settings = cosmic::app::Settings::default()
        .size(cosmic::iced::Size::new(WINDOW.0, WINDOW.1))
        .size_limits(
            cosmic::iced::Limits::NONE
                .min_width(MIN_WINDOW.0)
                .min_height(MIN_WINDOW.1),
        );
    let result = cosmic::app::run::<Viewer>(settings, start);
    if claim.is_some() {
        let _ = std::fs::remove_file(&socket);
    }
    result?;
    Ok(())
}

impl Application for Viewer {
    type Executor = executor::Default;
    type Flags = Start;
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(mut core: Core, start: Start) -> (Self, Task<Message>) {
        crate::fl::init();
        // The search box has the middle of the header, or the menus the whole of a narrow one.
        core.set_header_title(String::new());
        // The sidebar is the app's own. libcosmic keeps 15 px at the left for its navigation bar, even an empty one.
        core.nav_bar_set_toggled(false);
        let (menus, menu_actions) = Menus::new("viewer-menu");
        // Tones show as chosen, and what the emoji font cannot draw is left out.
        crate::drawable::prepare_fonts();
        crate::drawable::start();
        let mut viewer = Viewer::new(core, start.query, menus);
        viewer.config = Config::load();
        let first = viewer.rebuild();
        let line = std::env::var_os(crate::keys_offer::NO_OFFER).is_none();
        viewer.find_key(crate::keys::Setup::from_env().ok(), line);
        let then = if start.settings {
            viewer.handle(Message::ToggleDrawer(Drawer::Settings))
        } else {
            text_input::focus(search_id())
        };
        (viewer, Task::batch([menu_actions, first, then]))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        self.handle(message)
    }

    fn on_app_exit(&mut self) -> Option<Message> {
        Some(Message::Close)
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        self.menus.closed(id);
        (Some(id) == self.core.main_window_id()).then_some(Message::Close)
    }

    fn header_start(&self) -> Vec<Element<'_, Message>> {
        vec![view::sidebar_toggle(self), view::menu_bar(self)]
    }

    fn header_center(&self) -> Vec<Element<'_, Message>> {
        match self.search_in_header() {
            true => vec![view::search_field(self)],
            false => Vec::new(),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        // While a shortcut is being recorded, every press is that, and no key of the window's.
        let keys = if self.recording_key() {
            event::listen_with(|event, _, _| match event {
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                    Some(Message::Pressed(key, modifiers))
                }
                _ => None,
            })
        } else {
            event::listen_with(|event, status, _| match event {
                Event::Window(window::Event::Resized(size)) => {
                    Some(Message::Resized(size.width, size.height))
                }
                Event::Window(window::Event::Focused) => Some(Message::FocusSearch),
                Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                    (status == event::Status::Ignored).then(|| {
                        let rows = match delta {
                            mouse::ScrollDelta::Lines { y, .. } => -y * WHEEL_ROWS,
                            mouse::ScrollDelta::Pixels { y, .. } => -y / CELL_H as f32,
                        };
                        Message::Scroll(rows.round() as i32)
                    })
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key,
                    modifiers,
                    text,
                    ..
                }) => {
                    let free = status == event::Status::Ignored;
                    key_message(key.as_ref(), modifiers, free)
                        .or_else(|| typed_message(text.as_deref(), modifiers, free))
                }
                _ => None,
            })
        };
        Subscription::batch([raise_requests(), keys])
    }

    fn view(&self) -> Element<'_, Message> {
        let open = self.drawer.map(|d| view::drawer(self, d));
        drawer::with(view::window(self), open, self.drawer_place())
    }
}

/// Reads raise requests off the viewer's socket for the window's lifetime.
fn raise_requests() -> Subscription<Message> {
    use cosmic::iced::futures::SinkExt;
    use cosmic::iced::futures::channel::mpsc::Sender;
    use tokio::io::{AsyncBufReadExt, BufReader};
    struct Socket;
    Subscription::run_with(std::any::TypeId::of::<Socket>(), |_| {
        cosmic::iced::stream::channel(4, |mut output: Sender<Message>| async move {
            let listener = crate::ipc::take_listener()
                .ok_or_else(|| std::io::Error::other("no claimed socket"))
                .and_then(|l| {
                    l.set_nonblocking(true)?;
                    tokio::net::UnixListener::from_std(l)
                });
            let Ok(listener) = listener else {
                std::future::pending::<()>().await;
                return;
            };
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    continue;
                };
                let mut lines = BufReader::new(stream).lines();
                let wait = Duration::from_secs(1);
                while let Ok(Ok(Some(line))) = tokio::time::timeout(wait, lines.next_line()).await {
                    if let Some(query) = crate::ipc::parse_raise(&line)
                        && output.send(Message::Raise(query)).await.is_err()
                    {
                        return;
                    }
                }
            }
        })
    })
}

/// Opens a web page in the browser.
fn open_url(url: String) {
    std::thread::spawn(
        move || match std::process::Command::new("xdg-open").arg(&url).status() {
            Ok(status) if status.success() => {}
            _ => cosmic_ext_log::error!("web-page-failed", "The web page could not be opened"),
        },
    );
}

/// Text typed with no field to take it, which goes to the search.
fn typed_message(
    text: Option<&str>,
    modifiers: keyboard::Modifiers,
    free: bool,
) -> Option<Message> {
    let text = text?;
    let shortcut = modifiers.control() || modifiers.alt() || modifiers.logo();
    let typing =
        free && !shortcut && !text.trim().is_empty() && !text.chars().any(char::is_control);
    typing.then(|| Message::Typed(text.to_owned()))
}

/// `free` is false when a widget took the key: a text field's editing keys and a button's Enter
/// stay their own.
fn key_message(key: Key<&str>, modifiers: keyboard::Modifiers, free: bool) -> Option<Message> {
    let keys::Do {
        action,
        field_first,
    } = keymap::find(KEYS, key, modifiers)?.action;
    if field_first && !free {
        return None;
    }
    Some(match action {
        Action::Move(rows) => Message::Move(rows),
        Action::Step(forward) => Message::Step(forward),
        Action::Entry(by) => Message::Entry(by),
        Action::Search => Message::FocusSearch,
        Action::Copy => Message::Copy(CopyAs::Character),
        Action::CopyCode => Message::Copy(CopyAs::Code),
        Action::CopyHtml => Message::Copy(CopyAs::Html),
        Action::Favorite => Message::ToggleFavorite,
        Action::Help => Message::ToggleDrawer(Drawer::Shortcuts),
        Action::Settings => Message::ToggleDrawer(Drawer::Settings),
        Action::Close => Message::Close,
        Action::Escape => Message::Escape(!free),
    })
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
