//! The first start under the new ID, as the program does it, in a made-up home.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const OLD: &str = "io.github.prestonbrown.cosmic-ext-characters";
const NEW: &str = "dev.kuiperbelt.Characters";

fn put(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn characters(home: &Path, argument: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cosmic-ext-characters"))
        .arg(argument)
        .env_clear()
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home)
        .output()
        .unwrap()
}

/// A skin tone, and a login item that the user has turned off.
fn earlier(home: &Path) {
    let config = home.join(".config");
    put(&config.join(format!("cosmic/{OLD}/v1/default_tone")), "3");
    put(
        &config.join(format!("autostart/{OLD}.desktop")),
        "[Desktop Entry]\nHidden=true\n",
    );
}

#[test]
fn any_first_start_takes_the_settings_and_the_login_item_along() {
    let home = tempfile::tempdir().unwrap();
    earlier(home.path());
    assert!(characters(home.path(), "--version").status.success());
    let config = home.path().join(".config");
    for id in [OLD, NEW] {
        assert_eq!(
            read(&config.join(format!("cosmic/{id}/v1/default_tone"))),
            "3"
        );
        let item = read(&config.join(format!("autostart/{id}.desktop")));
        assert!(item.contains("Hidden=true"), "{id}");
    }
}

#[test]
fn a_login_start_that_the_user_had_turned_off_ends() {
    let home = tempfile::tempdir().unwrap();
    earlier(home.path());
    // There is no desktop here, so a service that went on would fail.
    let out = characters(home.path(), "serve");
    assert!(out.status.success(), "{out:?}");
    let item = home.path().join(format!(".config/autostart/{NEW}.desktop"));
    assert!(read(&item).contains("Hidden=true"));
}
