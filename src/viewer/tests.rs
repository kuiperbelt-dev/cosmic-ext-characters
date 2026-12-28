use super::*;
use cosmic::iced::keyboard::key::Named;

fn viewer() -> Viewer {
    let core = Core::default();
    let (menus, _) = cosmic_ext_parts::menus::Menus::new("viewer-menu");
    let mut v = Viewer::new(core, String::new(), menus);
    let _ = v.handle(Message::Show(Listing::Set(0)));
    v
}

fn selected_char(v: &Viewer) -> char {
    match v.selected().unwrap() {
        Entry::Symbol(c) => c.ch(),
        Entry::Emoji(e) => e.text().chars().next().unwrap(),
    }
}

#[test]
fn it_starts_on_the_first_emoji_group_with_the_grinning_face_selected() {
    let (menus, _) = cosmic_ext_parts::menus::Menus::new("viewer-menu");
    let v = Viewer::new(Core::default(), String::new(), menus);
    assert_eq!(v.listing, Listing::Emoji(0));
    assert_eq!(selected_char(&v), '😀');
    assert_eq!(v.counts.len(), SETS.len());
    assert_eq!(v.counts[8], 160, "box drawing and block elements");
}

#[test]
fn a_query_lists_matches_one_per_row_with_the_best_first() {
    let mut v = viewer();
    let _ = v.handle(Message::Query("e acute".into()));
    assert_eq!(v.content.cols(), 1);
    assert_eq!(selected_char(&v), '\u{E9}');
    let n = v.content.sections()[0].items.len();
    assert!(v.content.sections()[0].title.contains(&n.to_string()));
}

#[test]
fn choosing_a_set_clears_the_query_and_selects_its_first_character() {
    let mut v = viewer();
    let _ = v.handle(Message::Query("heart".into()));
    let box_drawing = SETS.iter().position(|s| s.id == "set-box").unwrap();
    let _ = v.handle(Message::Show(Listing::Set(box_drawing)));
    assert!(v.query.is_empty());
    assert_eq!(v.content.cols(), shape::MAX_COLS);
    assert_eq!(selected_char(&v), '\u{2500}');
}

#[test]
fn arrows_move_the_selection_across_and_down_the_grid() {
    let mut v = viewer();
    let _ = v.handle(Message::Step(true));
    assert_eq!(selected_char(&v), '\u{2191}');
    let _ = v.handle(Message::Move(1));
    // Ten columns: U+2190 to U+2199 fill the first row, so one row down is U+219B.
    assert_eq!(selected_char(&v), '\u{219B}');
}

#[test]
fn escape_clears_a_query_and_the_set_comes_back() {
    let mut v = viewer();
    let _ = v.handle(Message::Query("heart".into()));
    let _ = v.handle(Message::Escape(false));
    assert!(v.query.is_empty());
    assert_eq!(v.content.cols(), shape::MAX_COLS);
}

fn listed(v: &Viewer) -> Vec<char> {
    v.content
        .sections()
        .iter()
        .flat_map(|s| {
            (0..s.items.len())
                .filter_map(move |i| Entry::of(Picked::decode(s.kind, s.items.get(i)?)))
        })
        .map(|e| e.plain().chars().next().unwrap())
        .collect()
}

/// A turn at the shared files, without favorites.
fn files_turn() -> std::sync::MutexGuard<'static, ()> {
    let guard = crate::settings::files_turn();
    let _ = std::fs::remove_file(Favorites::default_path());
    guard
}

#[test]
fn ctrl_d_marks_a_favorite_that_the_favorites_entry_lists() {
    let _turn = files_turn();
    let mut v = viewer();
    let _ = v.handle(Message::Show(Listing::Favorites));
    assert!(listed(&v).is_empty());
    let _ = v.handle(Message::Show(Listing::Set(0)));
    let _ = v.handle(Message::Step(true));
    let _ = v.handle(Message::ToggleFavorite);
    assert!(v.selected_is_favorite());
    let _ = v.handle(Message::Show(Listing::Favorites));
    assert_eq!(listed(&v), ['\u{2191}']);
    let _ = v.handle(Message::ToggleFavorite);
    assert!(listed(&v).is_empty(), "taken out, it leaves the list");
    assert!(v.selected().is_none());
}

#[test]
fn a_copy_puts_the_character_first_in_recent() {
    let _turn = files_turn();
    let mut v = viewer();
    let _ = v.handle(Message::Show(Listing::Set(0)));
    let _ = v.handle(Message::Step(true));
    let _ = v.handle(Message::Step(true));
    let _ = v.handle(Message::Copy(CopyAs::Code));
    let _ = v.handle(Message::Show(Listing::Recent));
    assert!(listed(&v).contains(&'\u{2192}'));
}

#[test]
fn the_start_query_comes_from_the_search_flag() {
    assert_eq!(
        start_from(&["--search".into(), "arrow".into()]).query,
        "arrow"
    );
    assert_eq!(start_from(&[]), Start::default());
    assert!(start_from(&["--settings".into()]).settings);
}

#[test]
fn the_unicode_entry_lists_every_block() {
    let v = build_content("", Listing::All, &[], shape::MAX_COLS);
    assert!(v.sections().len() > 300);
}

#[test]
fn narrowing_the_window_keeps_the_selected_character() {
    let mut v = viewer();
    let _ = v.handle(Message::Move(1));
    let _ = v.handle(Message::Resized(360.0, 700.0));
    assert_eq!(v.content.cols(), 6);
    assert_eq!(selected_char(&v), '\u{219A}', "ten cells on from the first");
}

#[test]
fn the_sidebar_keys_walk_the_entries_and_wrap() {
    let mut v = viewer();
    let _ = v.handle(Message::Show(Listing::Emoji(0)));
    let _ = v.handle(Message::Entry(-1));
    assert_eq!(v.listing, Listing::Favorites);
    let _ = v.handle(Message::Entry(-1));
    let _ = v.handle(Message::Entry(-1));
    assert_eq!(v.listing, Listing::All);
}

#[test]
fn escape_closes_the_drawer_before_it_clears_the_search() {
    let mut v = viewer();
    let _ = v.handle(Message::Query("heart".into()));
    let _ = v.handle(Message::ToggleDrawer(Drawer::Shortcuts));
    let _ = v.handle(Message::Escape(false));
    assert_eq!(v.drawer, None);
    assert_eq!(v.query, "heart");
}

#[test]
fn arrow_keys_leave_the_text_field_its_left_and_right() {
    use keyboard::Modifiers;
    let none = Modifiers::empty();
    assert!(matches!(
        key_message(Key::Named(Named::ArrowRight), none, true),
        Some(Message::Step(true))
    ));
    assert!(key_message(Key::Named(Named::ArrowRight), none, false).is_none());
    assert!(matches!(
        key_message(Key::Named(Named::ArrowDown), none, false),
        Some(Message::Move(1))
    ));
}

#[test]
fn recent_shows_what_the_popup_picked_while_the_viewer_was_open() {
    let _turn = files_turn();
    let mut v = viewer();
    Recents::load(Recents::default_path()).record("\u{2603}", now_secs());
    let _ = v.handle(Message::Show(Listing::Recent));
    assert!(listed(&v).contains(&'\u{2603}'));
}

#[test]
fn enter_belongs_to_the_button_that_took_it() {
    use keyboard::Modifiers;
    let enter = Key::Named(Named::Enter);
    let none = Modifiers::empty();
    assert!(key_message(enter.clone(), none, false).is_none());
    assert!(matches!(
        key_message(enter, none, true),
        Some(Message::Copy(CopyAs::Character))
    ));
}

#[test]
fn a_drawer_page_closes_when_chosen_again_and_gives_way_to_another() {
    let mut v = viewer();
    let _ = v.handle(Message::ToggleDrawer(Drawer::About));
    assert_eq!(v.drawer, Some(Drawer::About));
    let _ = v.handle(Message::ToggleDrawer(Drawer::Shortcuts));
    assert_eq!(v.drawer, Some(Drawer::Shortcuts));
    let _ = v.handle(Message::ToggleDrawer(Drawer::Shortcuts));
    assert_eq!(v.drawer, None);
}

#[test]
fn the_settings_page_shows_and_changes_what_is_saved_and_nothing_else() {
    let _turn = files_turn();
    let mut v = viewer();
    let _ = v.handle(Message::ToggleDrawer(Drawer::Settings));
    let before = Config::load();
    assert!(!before.at_cursor && !v.config.at_cursor);
    // The popup saves a choice of its own while the page is open.
    Config {
        default_tone: 2,
        ..before.clone()
    }
    .save();
    let _ = v.handle(Message::SetAtCursor(true));
    let saved = Config::load();
    assert!(saved.at_cursor && v.config.at_cursor);
    assert_eq!(saved.default_tone, 2);
    let _ = v.handle(Message::SetAtCursor(false));
    assert!(!Config::load().at_cursor);
    before.save();
}

#[test]
fn the_settings_save_the_insert_switch_and_the_default_skin_tone() {
    let _turn = crate::settings::files_turn();
    let mut v = viewer();
    let _ = v.handle(Message::SetInsert(false));
    let _ = v.handle(Message::SetTone(3));
    let saved = Config::load();
    assert!(saved.copy_only);
    assert_eq!(saved.default_tone, 3);
    let _ = v.handle(Message::SetInsert(true));
    assert!(!Config::load().copy_only);
    Config::default().change(|c| c.default_tone = 0);
}

#[test]
fn a_drawer_beside_the_panes_takes_its_width_and_the_selection_stays() {
    let mut v = viewer();
    let _ = v.handle(Message::Resized(1080.0, 680.0));
    let _ = v.handle(Message::Move(1));
    let _ = v.handle(Message::ToggleDrawer(Drawer::Shortcuts));
    // 1080 - 648 - 8 leaves the drawer 424, and the panes 648: (648 - 232 - 40) / 48 cells.
    assert_eq!(v.room, 648);
    assert_eq!(v.content.cols(), 7);
    assert_eq!(selected_char(&v), '\u{219A}', "ten cells on from the first");
    let _ = v.handle(Message::CloseDrawer);
    assert_eq!(v.content.cols(), 10);
    // Too narrow for both: the drawer lies over the panes.
    let _ = v.handle(Message::Resized(900.0, 680.0));
    let _ = v.handle(Message::ToggleDrawer(Drawer::Shortcuts));
    assert_eq!(v.room, 900);
}

#[test]
fn a_wide_window_hides_the_sidebar_and_gives_the_grid_its_room() {
    let mut v = viewer();
    let _ = v.handle(Message::Resized(880.0, 680.0));
    assert_eq!(v.content.cols(), 6);
    let _ = v.handle(Message::ToggleSidebar);
    assert!(!v.sidebar_shown());
    assert_eq!(v.content.cols(), 10);
}

#[test]
fn a_narrow_window_opens_the_sidebar_over_the_grid_until_a_set_is_chosen() {
    let mut v = viewer();
    let _ = v.handle(Message::Resized(460.0, 680.0));
    assert!(!v.sidebar_shown());
    let _ = v.handle(Message::ToggleSidebar);
    assert!(v.sidebar_shown());
    let _ = v.handle(Message::Show(Listing::Set(1)));
    assert!(!v.sidebar_shown());
    // Escape closes it before it clears the search.
    let _ = v.handle(Message::Query("arrow".into()));
    let _ = v.handle(Message::ToggleSidebar);
    let _ = v.handle(Message::Escape(false));
    assert!(!v.sidebar_shown());
    assert_eq!(v.query, "arrow");
    // A window that has room again has its sidebar beside the grid.
    let _ = v.handle(Message::Resized(1080.0, 680.0));
    assert!(v.sidebar_shown());
}

#[test]
fn ctrl_q_and_ctrl_w_close_the_window() {
    use keyboard::Modifiers;
    for key in ["q", "w"] {
        assert!(matches!(
            key_message(Key::Character(key), Modifiers::CTRL, false),
            Some(Message::Close)
        ));
    }
}

#[test]
fn a_header_without_room_leaves_the_search_box_to_the_panes() {
    let mut v = viewer();
    let _ = v.handle(Message::Resized(460.0, 680.0));
    assert!(v.search_in_header());
    // 680 - 72 for the header and padding - 96 for the strip.
    assert_eq!(v.view_height(), 512);
    let _ = v.handle(Message::Resized(368.0, 680.0));
    assert!(!v.search_in_header());
    assert_eq!(v.view_height(), 464);
}

#[test]
fn a_search_finds_emoji_first_then_the_characters_and_each_once() {
    let mut v = viewer();
    let _ = v.handle(Message::Query("smile".into()));
    assert!(
        matches!(v.selected(), Some(Entry::Emoji(_))),
        "{:?}",
        v.selected()
    );
    let items: Vec<usize> = (0..v.content.sections()[0].items.len())
        .filter_map(|i| v.content.sections()[0].items.get(i))
        .collect();
    let mut once = items.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), items.len());
    assert!(
        items
            .iter()
            .any(|&i| matches!(Picked::decode(Kind::Results, i), Picked::Symbol(_)))
    );
}

#[test]
fn one_result_is_counted_as_one() {
    let mut v = viewer();
    let _ = v.handle(Message::Query("U+2766".into()));
    assert_eq!(v.content.sections()[0].title, "1 result");
}

#[test]
fn a_copied_emoji_is_listed_under_recent_with_its_name() {
    let _turn = files_turn();
    let mut v = viewer();
    let _ = v.handle(Message::Show(Listing::Emoji(0)));
    let _ = v.handle(Message::Copy(CopyAs::Character));
    let _ = v.handle(Message::Show(Listing::Recent));
    let got: Vec<String> = (0..v.content.cols())
        .filter_map(|col| {
            let at = crate::model::Pos { row: 1, col };
            Entry::of(v.content.picked_at(at)?).map(|e| e.name())
        })
        .collect();
    assert!(got.contains(&"grinning face".to_owned()), "{got:?}");
}

#[test]
fn a_list_row_gives_the_code_of_a_single_character_only() {
    let code = |text| {
        Entry::of(crate::app::pick_of(text).unwrap())
            .unwrap()
            .short_code()
    };
    assert_eq!(code("\u{27A1}\u{FE0F}"), "U+27A1");
    assert_eq!(code("\u{2766}"), "U+2766");
    assert_eq!(code("\u{1F469}\u{200D}\u{1F4BB}"), "");
}

#[test]
fn a_letter_no_field_took_starts_a_search_and_later_ones_add_to_it() {
    let mut v = viewer();
    for c in ["h", "e"] {
        let m = typed_message(Some(c), keyboard::Modifiers::empty(), true).expect(c);
        let _ = v.handle(m);
    }
    assert_eq!(v.query, "he");
    assert_eq!(v.content.cols(), 1, "the matches are listed");
}

#[test]
fn keys_that_are_not_typing_start_no_search() {
    use keyboard::Modifiers as M;
    let none = |text, mods, free| typed_message(text, mods, free).is_none();
    // A text field took it.
    assert!(none(Some("a"), M::empty(), false));
    for mods in [M::CTRL, M::ALT, M::LOGO] {
        assert!(none(Some("a"), mods, true), "{mods:?}");
    }
    // Space presses a focused button; Tab, Enter and Escape carry control characters.
    for text in [" ", "\t", "\r", "\u{1b}", "\u{8}", ""] {
        assert!(none(Some(text), M::empty(), true), "{text:?}");
    }
    assert!(none(None, M::empty(), true));
    assert!(!none(Some("A"), M::SHIFT, true));
}

#[test]
fn a_letter_typed_over_the_open_sidebar_shows_the_matches() {
    let mut v = viewer();
    let _ = v.handle(Message::Resized(400.0, 600.0));
    let _ = v.handle(Message::ToggleSidebar);
    assert!(v.sidebar_shown());
    let _ = v.handle(Message::Typed("h".into()));
    assert!(!v.sidebar_shown());
}
