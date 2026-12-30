# Characters changelog

## 0.1.6 (2026-12-30)

- Buttons and spacing follow the density set in COSMIC.
- Problems are written to the system log.

## 0.1.5 (2026-12-29)

- The popup opens at the text cursor also while Shorthand or Prattle is running, once they are updated too.
- A picked emoji goes into the text while Shorthand 0.2.1 or later is running. Before, it was only copied.

## 0.1.4 (2026-12-29)

- Fedora: emoji show. The package brings its own emoji font for the app, and other programs keep
  the system's.
- Where no installed font can draw emoji, the app says so instead of showing an empty grid.

## 0.1.3 (2026-12-28)

- The character viewer has a new sidebar, which Tab reaches. Its panels stay beside the grid where
  there is room, and an empty list says so in the middle.
- File, Edit and View menus, with each key beside its entry. Ctrl+Q closes the viewer.
- A button at the top left, and View > Show sidebar, hide the sidebar. In a narrow window it opens
  over the grid.
- Built with the December 2026 COSMIC toolkit.
- About has a link to send feedback.
- New app ID and a new icon color. Your settings, a dock pin and a turned-off start at login carry over.
- Fixed a crash of the popup after it had been idle for a while, for example when the keyboard layout changed.
- The popup offers Super+; until you set it up or say no, and says what happened, with Undo.
- Symbols you insert show up under Frequently used too.
- Everyday words find the common character first: usa, half, arrow right, lol, tick.
- Accented letters are found by name ("e with accent"), by code (U+00E9) and by typing them.
- Picks copied while the popup stays open add to each other, and the status line shows them.
- After Shift+Enter the search words are selected, so typing replaces them.
- Shift+click inserts and keeps the popup open.
- A right click no longer stops the typing.
- Ctrl+Page Up and Ctrl+Page Down go to the previous and next emoji category.
- Ctrl+/ opens the list of keys.
- The buttons without a label show their names, and search says it covers symbols too.
- A resting pointer no longer takes the selection when the popup opens under it.
- Symbols that no installed font can draw are no longer offered as boxes.
- A shortcut you named is shown by that name.
- View > Settings… can record another key when Super+; is taken.
- The viewer lists and finds emoji too, in nine groups above the symbol sets.
- UTF-8, block and category sit behind Details in the viewer.
- Enter stays in the status line when there are more symbols; their number is in the heading.
- The viewer's scroll bar no longer lies over the preview and the font cards.
- A search without results no longer says "Nothing selected".
- Typing anywhere in the viewer starts a search, also after a click in the sidebar.
- Messages in plain words.

## 0.1.2 (2026-12-26)

- Double-clicking an entry in a menu no longer closes the app.

## 0.1.1 (2026-12-26)

- Set up Super+; with a click: a notification offers it the first time, and the character viewer
  has a line for it until it is set.
- A switch for the key in View > Settings…. It names what else has the key, with a button to
  replace it.
- Characters starts right after installing, without logging out.
- Keeps running when its log cannot be written.

## 0.1.0 (2026-12-25)

- First version. An emoji picker that opens over the window you are in.
- Enter puts what you choose into the app you were typing in and leaves the clipboard alone. Where
  that cannot be done, as in X11 apps, the emoji is copied and a note says so.
- While Prattle runs, the emoji goes into the app through it.
- With no window focused, the emoji still goes into a launcher's search box, where that box takes
  text from input methods; otherwise it is copied.
- A setting to open the popup beside the text cursor, off at first. It is in the character viewer,
  under View > Settings….
- Ctrl+C copies. The switch "Insert into the app", under Ctrl+T and in the settings, makes Enter
  copy too.
- Voice typing and input methods can write in the character viewer's search box.
- Search by name, keyword or GitHub and Slack code, with your most used emoji first.
- What you insert into a password field is not remembered.
- A default skin tone, and a tone of its own for any single emoji. Resetting those can be undone.
- Symbols by Unicode name or code, and a character viewer with symbol sets, recents and favorites.
- Menus open on every click, also right after another menu was used or closed. Escape closes an open menu.
