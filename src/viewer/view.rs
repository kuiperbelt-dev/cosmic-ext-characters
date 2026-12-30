//! Drawing the viewer: symbol sets on the left, the grid in the middle, the selected character on
//! the right. Colors come from the active COSMIC theme.

use characters_data::unicode;
use cosmic::iced::{Alignment, Font, Length, Padding, font, widget::text::Wrapping};
use cosmic::widget::{self, container, menu};
use cosmic::{Element, Theme, theme};
use cosmic_ext_parts::drawer::{self, Drawer as Panel};
use cosmic_ext_parts::{empty, sidebar as side};

use super::app::{
    CopyAs, Drawer, MenuAction, Message, STRIP_H, Viewer, drawer_page_id, search_h, search_id,
};
use super::entry::Entry;
use super::key::{KeyMessage, ONE_ROW_W};
use super::keys::KEYS;
use super::sets::{Listing, SETS};
use super::shape::{self, Shape};
use crate::keymap;
use crate::keys::{KEY_LABEL, State};
use crate::model::{CELL_H, HEADER_H, Kind, Picked, Pos, Row};
use crate::view::{Palette, SYMBOL_SIZE, category_icon, emoji_text, fill, selected_look, tinted};
use crate::{NAME, fl};

const SIDEBAR_W: u32 = 224;
const DETAIL_W: u32 = 300;
const CELL_W: u32 = 48;
/// The theme's small corner, for panes and the large glyph.
fn radius() -> f32 {
    theme::active().cosmic().corner_radii.radius_s[0]
}
const BIG_GLYPH: f32 = 72.0;

/// The button at the start of the header that shows and hides the sidebar.
pub fn sidebar_toggle(app: &Viewer) -> Element<'_, Message> {
    widget::nav_bar_toggle()
        .active(app.sidebar_shown())
        .on_toggle(Message::ToggleSidebar)
        .into()
}

/// The header's menus.
pub fn menu_bar(app: &Viewer) -> Element<'_, Message> {
    // What acts on the selected character is gray while none is selected.
    let has = app.selected().is_some();
    let on_selected = |label: String, action| {
        if has {
            menu::Item::Button(label, None, action)
        } else {
            menu::Item::ButtonDisabled(label, None, action)
        }
    };
    let file = vec![menu::Item::Button(fl!("menu-quit"), None, MenuAction::Quit)];
    let favorite = fl!("menu-favorite");
    let edit = vec![
        on_selected(fl!("menu-copy"), MenuAction::Copy),
        on_selected(fl!("menu-copy-code"), MenuAction::CopyCode),
        on_selected(fl!("menu-copy-html"), MenuAction::CopyHtml),
        if has {
            menu::Item::CheckBox(
                favorite,
                None,
                app.selected_is_favorite(),
                MenuAction::Favorite,
            )
        } else {
            menu::Item::ButtonDisabled(favorite, None, MenuAction::Favorite)
        },
        menu::Item::Divider,
        menu::Item::Button(fl!("menu-search"), None, MenuAction::Search),
    ];
    let view = vec![
        menu::Item::CheckBox(
            fl!("menu-sidebar"),
            None,
            app.sidebar_shown(),
            MenuAction::Sidebar,
        ),
        menu::Item::Divider,
        menu::Item::Button(fl!("menu-settings"), None, MenuAction::Settings),
        menu::Item::Button(fl!("menu-shortcuts"), None, MenuAction::Shortcuts),
        menu::Item::Divider,
        menu::Item::Button(fl!("menu-about", app = NAME), None, MenuAction::About),
    ];
    widget::responsive_menu_bar()
        .item_height(menu::ItemHeight::Dynamic(40))
        .item_width(menu::ItemWidth::Uniform(300))
        .into_element(
            cosmic::Application::core(app),
            &app.binds,
            app.menus.id(),
            Message::Surface,
            vec![
                (fl!("menu-file"), file),
                (fl!("menu-edit"), edit),
                (fl!("menu-view"), view),
            ],
        )
}

/// The drawer on the page `which`.
pub fn drawer(app: &Viewer, which: Drawer) -> Panel<'_, Message> {
    let panel = |page| drawer::drawer(page, fl!("close"), Message::CloseDrawer);
    match which {
        Drawer::Settings => panel(settings(app)).title(fl!("settings-title")),
        Drawer::Shortcuts => panel(shortcuts()).title(fl!("keys-title")),
        Drawer::About => panel(drawer_page(widget::about(&app.about, |url| {
            Message::OpenUrl(url.to_owned())
        }))),
    }
}

/// The settings page in the context drawer.
pub fn settings(app: &Viewer) -> Element<'_, Message> {
    let config = &app.config;
    let tone = widget::dropdown(
        &app.tone_names,
        Some(usize::from(config.default_tone.min(5))),
        |i| Message::SetTone(i as u8),
    );
    let section = widget::settings::section()
        .title(fl!("settings-popup"))
        .add(
            widget::settings::item::builder(fl!("insert-on"))
                .toggler(!config.copy_only, Message::SetInsert),
        )
        .add(widget::settings::item::builder(fl!("settings-tone")).control(tone))
        .add(
            widget::settings::item::builder(fl!("settings-at-cursor"))
                .toggler(config.at_cursor, Message::SetAtCursor),
        );
    let mut page = widget::Column::new()
        .spacing(theme::spacing().space_s)
        .push(section);
    if let Some(key) = key_section(app) {
        page = page.push(key);
    }
    drawer_page(page)
}

/// The switch for Super+;, showing what the key does now.
fn key_section(app: &Viewer) -> Option<Element<'_, Message>> {
    let key = app.key.as_ref()?;
    let state = key.state.as_ref()?;
    let taken = match state {
        State::Taken(what) => Some(what),
        _ => None,
    };
    let says = match taken {
        Some(what) => fl!("keys-switch-used-by", what = what.as_str()),
        None => fl!("keys-offer-super"),
    };
    // A switch cannot take a key from something else: that is the button under it.
    let on = matches!(state, State::Ours | State::Elsewhere(_));
    let shortcut = match state {
        State::Elsewhere(label) => label.as_str(),
        _ => KEY_LABEL,
    };
    let switch = widget::toggler(on).on_toggle_maybe(
        taken
            .is_none()
            .then_some(|on| Message::Key(KeyMessage::Switch(on))),
    );
    let mut section = widget::settings::section()
        .title(fl!("keys-title-settings"))
        .add(
            widget::settings::item::builder(fl!("keys-switch", key = shortcut))
                .description(says)
                .control(switch),
        );
    if taken.is_some() {
        section = section.add(widget::settings::item_row(vec![
            widget::button::standard(fl!("keys-replace"))
                .on_press(Message::Key(KeyMessage::Replace))
                .into(),
        ]));
        let (says, message) = match key.recording {
            true => (fl!("keys-press"), KeyMessage::Cancel),
            false => (fl!("keys-another"), KeyMessage::Record),
        };
        section = section.add(widget::settings::item_row(vec![
            widget::button::standard(says)
                .on_press(Message::Key(message))
                .into(),
        ]));
    }
    if let Some((label, what)) = &key.refused {
        section = section.add(widget::settings::item_row(vec![
            widget::text::body(fl!(
                "keys-taken",
                key = label.as_str(),
                what = what.as_str()
            ))
            .into(),
        ]));
    }
    if key.failed {
        section = section.add(widget::settings::item_row(vec![
            widget::text::body(fl!("keys-failed")).into(),
        ]));
    }
    Some(section.into())
}

/// The line above the panes while Super+; is not set.
fn key_offer<'a>(pal: Palette, app: &Viewer) -> Element<'a, Message> {
    let sp = theme::spacing();
    let key = app.key.as_ref();
    let done = key.is_some_and(|k| k.just_set && k.state == Some(State::Ours));
    let (mut says, action) = match key.and_then(|k| k.state.as_ref()) {
        _ if done => (
            fl!("keys-ours"),
            widget::button::standard(fl!("toast-undo")).on_press(Message::Key(KeyMessage::Undo)),
        ),
        Some(State::Taken(what)) => (
            fl!("keys-used-by", what = what.as_str()),
            widget::button::standard(fl!("keys-open-settings"))
                .on_press(Message::ToggleDrawer(Drawer::Settings)),
        ),
        _ => (
            fl!("keys-offer-line"),
            widget::button::suggested(fl!("keys-set-up")).on_press(Message::Key(KeyMessage::SetUp)),
        ),
    };
    if key.is_some_and(|k| k.failed) {
        says = fl!("keys-failed");
    }
    let mut buttons = widget::Row::new().spacing(sp.space_xxs).push(action);
    if !done {
        buttons = buttons.push(
            widget::button::standard(fl!("keys-not-now"))
                .on_press(Message::Key(KeyMessage::NotNow)),
        );
    }
    let body: Element<'a, Message> = if app.room < ONE_ROW_W {
        widget::Column::new()
            .spacing(sp.space_xxs)
            .push(widget::text::body(says))
            .push(buttons)
            .into()
    } else {
        widget::Row::new()
            .spacing(sp.space_xs)
            .align_y(Alignment::Center)
            .push(widget::text::body(says).width(Length::Fill))
            .push(buttons)
            .into()
    };
    pane(
        pal,
        container(body)
            .padding(Padding::from([0, sp.space_xs]))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Alignment::Center)
            .into(),
    )
    .width(Length::Fill)
    .height(app.offer_height() - u32::from(sp.space_xxs))
    .into()
}

/// A page of the context drawer, marked so that the keyboard can be put on the drawer.
pub fn drawer_page<'a>(page: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(page).id(drawer_page_id()).into()
}

/// The key list in the context drawer, from the table the window handles its keys with.
pub fn shortcuts<'a>() -> Element<'a, Message> {
    let mut column = widget::Column::new().spacing(theme::spacing().space_s);
    for (group, lines) in keymap::listing(KEYS) {
        let mut section = widget::settings::section().title(fl::key_text(group));
        for (keys, label) in lines {
            section = section.add(widget::settings::item(
                fl::key_text(label),
                widget::text::body(keys),
            ));
        }
        column = column.push(section);
    }
    drawer_page(column)
}

pub fn search_field(app: &Viewer) -> Element<'_, Message> {
    // A narrow header has no room to say what is searched.
    let hint = match shape::shape(app.room) {
        Shape::Narrow if app.search_in_header() => fl!("viewer-search-narrow"),
        Shape::Narrow | Shape::Wide | Shape::Medium => fl!("viewer-search"),
    };
    let mut field = widget::search_input(hint, &app.query)
        .id(search_id())
        .on_input(Message::Query)
        .on_submit(|_| Message::Copy(CopyAs::Character))
        .width(Length::Fill);
    // The clear button is there only when there is something to clear.
    if !app.query.is_empty() {
        field = field.on_clear(Message::Query(String::new()));
    }
    container(field).max_width(380.0).into()
}

fn pane<'a>(pal: Palette, body: Element<'a, Message>) -> container::Container<'a, Message, Theme> {
    container(body).class(fill(pal.chip, radius()))
}

fn sidebar<'a>(app: &Viewer, over: bool) -> Element<'a, Message> {
    let browsing = app.query.trim().is_empty();
    // The emoji groups have no count: their names need the width.
    let row = |listing: Listing, lead: Element<'a, Message>, name: String, count: Option<usize>| {
        let mut row = side::row(name, Message::Show(listing))
            .lead(container(lead).center_x(Length::Fixed(20.0)))
            .open(browsing && app.listing == listing);
        if let Some(count) = count {
            row = row.count(count);
        }
        row.into()
    };
    let glyph =
        |glyph: &str| -> Element<'a, Message> { widget::text(glyph.to_owned()).size(16).into() };
    let mut rows = vec![
        row(
            Listing::Recent,
            glyph("\u{25F7}"),
            fl!("viewer-recent"),
            Some(app.recent.len()),
        ),
        row(
            Listing::Favorites,
            glyph("\u{2606}"),
            fl!("viewer-favorites"),
            Some(app.favorite_items().len()),
        ),
        side::heading(fl!("viewer-emoji")),
    ];
    for g in 0..characters_data::group_names().len() {
        rows.push(row(
            Listing::Emoji(g),
            widget::icon(category_icon(Kind::Group(g))).size(16).into(),
            fl::group_title(g),
            None,
        ));
    }
    rows.push(side::heading(fl!("viewer-symbols")));
    for (i, set) in SETS.iter().enumerate() {
        rows.push(row(
            Listing::Set(i),
            glyph(set.glyph),
            fl::set_title(set.id),
            Some(app.counts[i]),
        ));
    }
    rows.push(side::heading(fl!("viewer-all")));
    rows.push(row(
        Listing::All,
        glyph("U"),
        fl!("viewer-unicode"),
        Some(unicode::len()),
    ));
    side::panel(rows, None, Length::Fixed(SIDEBAR_W as f32), over)
}

/// An emoji in the color font, a symbol in the system's.
fn drawn<'a>(entry: Entry, app: &Viewer, size: f32) -> widget::Text<'a, Theme> {
    let glyph = entry.glyph(&app.config);
    match entry {
        Entry::Emoji(_) => emoji_text(glyph, size),
        Entry::Symbol(_) => widget::text(glyph).size(size),
    }
}

fn cell<'a>(pal: Palette, app: &Viewer, entry: Entry, selected: bool) -> Element<'a, Message> {
    let glyph = container(drawn(entry, app, SYMBOL_SIZE))
        .center(Length::Fill)
        .width(CELL_W)
        .height(CELL_H);
    if selected {
        container(glyph)
            .width(CELL_W)
            .height(CELL_H)
            .class(selected_look(pal))
            .into()
    } else {
        glyph.into()
    }
}

/// One search result: the character, its name and its code.
fn result_row<'a>(
    pal: Palette,
    app: &Viewer,
    entry: Entry,
    selected: bool,
) -> Element<'a, Message> {
    let row = widget::Row::new()
        .align_y(Alignment::Center)
        .spacing(theme::spacing().space_xs)
        .push(
            container(drawn(entry, app, SYMBOL_SIZE))
                .center_x(Length::Fixed(40.0))
                .width(40),
        )
        .push(
            container(widget::text::body(entry.name()).wrapping(Wrapping::None))
                .width(Length::Fill)
                .clip(true),
        )
        .push(
            container(widget::text::caption(entry.short_code()).font(cosmic::font::mono()))
                .padding(Padding::from([0, theme::spacing().space_xs, 0, 0]))
                .class(tinted(pal.muted, None, 0.0)),
        );
    let base = container(row)
        .width(Length::Fill)
        .height(CELL_H)
        .align_y(Alignment::Center);
    if selected {
        base.class(selected_look(pal)).into()
    } else {
        base.into()
    }
}

fn section_header<'a>(pal: Palette, title: &str) -> Element<'a, Message> {
    container(widget::text::caption_heading(title.to_owned()))
        .height(HEADER_H)
        .padding(Padding::from([0, theme::spacing().space_xxs]))
        .align_y(Alignment::Center)
        .class(tinted(pal.muted, None, 0.0))
        .into()
}

/// What the grid's place shows when there is nothing to list.
fn nothing<'a>(app: &Viewer) -> Element<'a, Message> {
    let (icon, title) = match app.listing {
        _ if !app.query.trim().is_empty() => ("system-search-symbolic", fl!("no-results")),
        Listing::Favorites => ("insert-star-symbolic", fl!("viewer-no-favorites")),
        Listing::Recent => ("document-open-recent-symbolic", fl!("viewer-no-recent")),
        Listing::Emoji(_) if crate::drawable::no_emoji() => {
            ("system-search-symbolic", fl!("no-emoji-font"))
        }
        _ => ("system-search-symbolic", fl!("no-results")),
    };
    empty::page(icon, title).view()
}

/// The rows in view, and a couple past the bottom edge that the container clips.
fn grid<'a>(pal: Palette, app: &Viewer) -> Element<'a, Message> {
    if app.content.rows() == 0 {
        return nothing(app);
    }
    let mut column = widget::Column::new();
    let mut used = 0;
    let mut r = app.top;
    while used < app.view_height() + CELL_H * 2 {
        let Some(row) = app.content.row(r) else { break };
        used += row.height();
        match row {
            Row::Header(section) => column = column.push(section_header(pal, &section.title)),
            Row::Cells {
                section,
                first,
                count,
            } => {
                let mut cells = widget::Row::new();
                for col in 0..count {
                    let Some(entry) = section
                        .items
                        .get(first + col)
                        .and_then(|i| Entry::of(Picked::decode(section.kind, i)))
                    else {
                        continue;
                    };
                    let pos = Pos { row: r, col };
                    let selected = app.sel == Some(pos);
                    let body = if app.content.cols() == 1 {
                        result_row(pal, app, entry, selected)
                    } else {
                        cell(pal, app, entry, selected)
                    };
                    cells = cells.push(
                        widget::mouse_area(body)
                            .on_press(Message::Select(pos))
                            .on_double_click(Message::Copy(CopyAs::Character)),
                    );
                }
                column = column.push(cells);
            }
        }
        r += 1;
    }
    column.into()
}

fn key_value<'a>(pal: Palette, key: String, value: String, mono: bool) -> Element<'a, Message> {
    let mut text = widget::text::body(value);
    if mono {
        text = text.font(cosmic::font::mono());
    }
    widget::Row::new()
        .spacing(theme::spacing().space_xxs)
        .push(
            container(widget::text::caption(key))
                .width(96)
                .class(tinted(pal.muted, None, 0.0)),
        )
        .push(text)
        .into()
}

fn font_chips<'a>(pal: Palette, app: &Viewer, c: unicode::Char) -> Element<'a, Message> {
    let cp = c.ch() as u32;
    let families = match app.fonts.get(&cp) {
        Some(Some(f)) => f,
        _ => return widget::Space::new().into(),
    };
    if families.is_empty() {
        return container(widget::text::caption(fl!("viewer-no-fonts")))
            .class(tinted(pal.muted, None, 0.0))
            .into();
    }
    let mut row = widget::Row::new().spacing(theme::spacing().space_xxs);
    for &family in families {
        let face = Font {
            family: font::Family::Name(family),
            ..Font::DEFAULT
        };
        let chip = widget::Column::new()
            .align_x(Alignment::Center)
            .spacing(2)
            .push(widget::text(super::shown(c)).size(24).font(face))
            .push(
                container(
                    widget::text::caption(family)
                        .size(10)
                        .align_x(Alignment::Center),
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
            );
        row = row.push(
            container(chip)
                .padding(Padding::from([6, 4]))
                .width(Length::FillPortion(1))
                .height(72)
                .align_y(Alignment::Center)
                .class(fill(pal.background, pal.cell_radius)),
        );
    }
    row.into()
}

fn detail<'a>(pal: Palette, app: &Viewer) -> Element<'a, Message> {
    let sp = theme::spacing();
    let Some(entry) = app.selected() else {
        return widget::Space::new().into();
    };
    let big = container(drawn(entry, app, BIG_GLYPH))
        .center(Length::Fill)
        .width(Length::Fill)
        .height(132)
        .class(fill(pal.background, radius()));
    let copied = |how: CopyAs| app.flash == Some(how);
    let button = |label: String, how: CopyAs, primary: bool| {
        let label = if copied(how) {
            fl!("viewer-copied")
        } else {
            label
        };
        let b = if primary {
            widget::button::suggested(label)
        } else {
            widget::button::standard(label)
        };
        b.on_press(Message::Copy(how))
    };
    let buttons = widget::Column::new()
        .width(Length::Fill)
        .spacing(sp.space_xxs)
        .push(
            widget::Row::new()
                .width(Length::Fill)
                .spacing(sp.space_xxs)
                .push(button(fl!("viewer-copy"), CopyAs::Character, true).width(Length::Fill))
                .push(favorite_button(app)),
        )
        .push(
            widget::Row::new()
                .spacing(sp.space_xxs)
                .push(button(fl!("viewer-copy-code"), CopyAs::Code, false).width(Length::Fill))
                .push(button(fl!("viewer-copy-html"), CopyAs::Html, false).width(Length::Fill)),
        );
    let mut facts = widget::Column::new()
        .spacing(sp.space_xxs)
        .push(key_value(
            pal,
            fl!("viewer-code-point"),
            entry.code(&app.config),
            true,
        ))
        .push(key_value(
            pal,
            fl!("viewer-html"),
            entry.html(&app.config),
            true,
        ));
    if let Entry::Symbol(c) = entry {
        let open = app.details;
        let arrow = if open { "\u{25BE}" } else { "\u{25B8}" };
        facts = facts.push(
            widget::button::text(format!("{arrow} {}", fl!("viewer-details")))
                .on_press(Message::ToggleDetails),
        );
        if open {
            facts = facts
                .push(key_value(pal, fl!("viewer-utf8"), c.utf8_hex(), true))
                .push(key_value(
                    pal,
                    fl!("viewer-block"),
                    c.block().to_owned(),
                    false,
                ))
                .push(key_value(
                    pal,
                    fl!("viewer-category"),
                    c.category().to_owned(),
                    false,
                ));
        }
    }
    let mut info = widget::Column::new()
        .spacing(sp.space_xs)
        .push(big)
        .push(widget::text::title4(entry.name()))
        .push(facts);
    if let Entry::Symbol(c) = entry {
        info = info
            .push(
                container(widget::text::caption_heading(fl!("viewer-fonts")))
                    .class(tinted(pal.muted, None, 0.0)),
            )
            .push(font_chips(pal, app, c));
    }
    widget::Column::new()
        .spacing(sp.space_xs)
        .padding(sp.space_s)
        // The scroll bar has its own strip, beside the preview and the font cards.
        .push(
            widget::scrollable(container(info).padding(Padding::from([0, sp.space_xs, 0, 0])))
                .height(Length::Fill),
        )
        .push(buttons)
        .into()
}

fn favorite_button<'a>(app: &Viewer) -> Element<'a, Message> {
    let (star, hint) = if app.selected_is_favorite() {
        ("\u{2605}", fl!("viewer-unfavorite"))
    } else {
        ("\u{2606}", fl!("viewer-favorite"))
    };
    widget::tooltip(
        widget::button::standard(star).on_press(Message::ToggleFavorite),
        widget::text::body(hint),
        widget::tooltip::Position::Top,
    )
    .into()
}

/// The detail of a window with no room for the pane: the character, its name and code, and the
/// two things most done with it.
fn strip<'a>(pal: Palette, app: &Viewer) -> Element<'a, Message> {
    let sp = theme::spacing();
    let Some(entry) = app.selected() else {
        return widget::Space::new().into();
    };
    let names = widget::Column::new()
        .spacing(sp.space_xxxs)
        .width(Length::Fill)
        .push(
            container(widget::text::body(entry.name()).wrapping(Wrapping::None))
                .width(Length::Fill)
                .clip(true),
        )
        .push(
            container(widget::text::caption(entry.code(&app.config)))
                .class(tinted(pal.muted, None, 0.0)),
        );
    let copy = if app.flash == Some(CopyAs::Character) {
        fl!("viewer-copied")
    } else {
        fl!("viewer-copy")
    };
    widget::Row::new()
        .spacing(sp.space_xs)
        .padding(Padding::from([0, sp.space_xs]))
        .align_y(Alignment::Center)
        .push(drawn(entry, app, 40.0))
        .push(names)
        .push(widget::button::suggested(copy).on_press(Message::Copy(CopyAs::Character)))
        .push(favorite_button(app))
        .height(Length::Fill)
        .into()
}

pub fn window(app: &Viewer) -> Element<'_, Message> {
    let sp = theme::spacing();
    let pal = Palette::current();
    let shape = shape::shape(app.room);
    let grid_pane = pane(
        pal,
        container(grid(pal, app))
            .padding(sp.space_xs)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into(),
    )
    .width(Length::Fill)
    .height(Length::Fill);
    let mut middle = widget::Column::new().spacing(sp.space_xxs).push(grid_pane);
    if shape != Shape::Wide {
        middle = middle.push(
            pane(pal, strip(pal, app))
                .width(Length::Fill)
                .height(STRIP_H - u32::from(sp.space_xxs)),
        );
    }
    let mut row = widget::Row::new()
        .spacing(sp.space_xxs)
        .padding(Padding::from([0, sp.space_xxs, sp.space_xxs, sp.space_xxs]));
    if shape != Shape::Narrow && app.sidebar {
        row = row.push(sidebar(app, false));
    }
    row = row.push(middle.width(Length::Fill).height(Length::Fill));
    if shape == Shape::Wide {
        row = row.push(
            pane(pal, detail(pal, app))
                .width(DETAIL_W)
                .height(Length::Fill),
        );
    }
    let search = (!app.search_in_header()).then(|| {
        container(search_field(app))
            .padding(Padding::from([0, sp.space_xxs]))
            .height(search_h())
    });
    let offer = app.offers_key().then(|| {
        container(key_offer(pal, app)).padding(Padding::from([
            0,
            sp.space_xxs,
            sp.space_xxs,
            sp.space_xxs,
        ]))
    });
    let panes = widget::Column::new()
        .push_maybe(search)
        .push_maybe(offer)
        .push(row.height(Length::Fill));
    // The stack is there without the overlay too, so the panes keep their place in it.
    let mut layers = cosmic::iced::widget::stack([panes.into()])
        .width(Length::Fill)
        .height(Length::Fill);
    if shape == Shape::Narrow && app.sidebar_over {
        let scrim = widget::mouse_area(
            widget::space::horizontal()
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::ToggleSidebar);
        layers = layers.push(
            widget::Row::new()
                .padding(Padding::from([0, 0, sp.space_xxs, sp.space_xxs]))
                .push(cosmic::iced::widget::opaque(sidebar(app, true)))
                .push(scrim),
        );
    }
    layers.into()
}
