<img src="https://raw.githubusercontent.com/kuiperbelt-dev/cosmic-ext-characters/main/res/dev.kuiperbelt.Characters.svg" alt="" width="96" align="right">

# Characters

An emoji and symbol picker. Insert emoji, currency signs and accented letters in any app, or look up any named Unicode character.

[Manual](https://github.com/kuiperbelt-dev/cosmic-ext-characters/blob/main/docs/MANUAL.md) · [kuiperbelt.dev/characters](https://kuiperbelt.dev/characters/) · [What's new](https://github.com/kuiperbelt-dev/cosmic-ext-characters/blob/main/CHANGELOG.md)

![The popup with heart typed in and the red heart selected](https://raw.githubusercontent.com/kuiperbelt-dev/cosmic-ext-characters/main/docs/images/search.png)

If you miss Control+Command+Space from a Mac, this does the same job on COSMIC. There's also a character viewer with every named Unicode character, for when you need something rare.

## Install

For Pop!_OS, Ubuntu 24.04 or newer, Debian 13, and Fedora 44 and 45, on 64-bit Intel and AMD processors. Characters needs COSMIC.

On Pop!_OS, Ubuntu and Debian, add my package source once, and you get updates with the rest of your system:

```sh
wget https://apt.kuiperbelt.dev/kuiperbelt-archive.deb
sudo apt install ./kuiperbelt-archive.deb
sudo apt update
sudo apt install cosmic-ext-characters
```

After that all my apps are in COSMIC Store too.

On Fedora:

```sh
sudo curl -Lo /etc/yum.repos.d/kuiperbelt.repo \
  https://dnf.kuiperbelt.dev/kuiperbelt.repo
sudo dnf install cosmic-ext-characters
```

To install without the package source, download the `.deb` from the [releases page](https://github.com/kuiperbelt-dev/cosmic-ext-characters/releases), open a terminal in that folder and run `sudo apt install ./cosmic-ext-characters_*_amd64.deb`. The Fedora `.rpm` is on the same page.

## First steps

Open Characters from the app library and click **Set up** in the line at the bottom. From then on Super+; opens it over the window you're in.

Type a few letters, like `heart`, and press Enter. The emoji lands where you were typing. The codes from GitHub and Slack work too, like `:tada:`, and so do `euro`, `half` and `e with accent`.

| Key | Does |
|---|---|
| Enter | Insert and close |
| Shift+Enter | Insert and stay open |
| Ctrl+C | Copy only |
| Ctrl+T | Skin tone |
| Ctrl+E | The character viewer |
| Ctrl+? | All keys |

For the skin tone of one emoji, right-click it. The popup can also open right beside the text cursor; switch that on under **View > Settings…** in the character viewer.

## Known limits

- Some apps can't take an emoji this way. It's copied instead, a note tells you, and you paste it with Ctrl+V.
- On Ubuntu 24.04 the newest few emoji are missing, because its emoji font is older.
- Emoji with two people have no skin tones.
- The character viewer copies characters but doesn't insert them. It leaves out Chinese characters and Korean syllables.
- Search words are English, and so is the app.

## Privacy and files

Characters doesn't collect anything and makes no network connections. What you insert into a password field is not remembered.

| Where | What |
|---|---|
| `~/.config/cosmic/dev.kuiperbelt.Characters/` | Settings and skin tones |
| `~/.local/state/cosmic-ext-characters/` | The emoji you use most, and your favorites |

To remove Characters, run `cosmic-ext-characters keys remove` first, so Super+; does again what it did before. Then `sudo apt remove cosmic-ext-characters`.

## Build it yourself

You need a current stable [Rust](https://rustup.rs) and these packages:

```sh
sudo apt install build-essential just pkg-config libxkbcommon-dev libwayland-dev fonts-noto-color-emoji
git clone https://github.com/kuiperbelt-dev/cosmic-ext-characters
cd cosmic-ext-characters
just build-release
sudo just install
```

## Feedback and contributing

My apps don't phone home, so I only know what you tell me. What broke, what's missing, what gets on your nerves? [Send feedback](https://kuiperbelt.dev/feedback/) or open an [issue](https://github.com/kuiperbelt-dev/cosmic-ext-characters/issues). Tell me if you like something, too.

If you like to tinker, it's all here. Take Characters apart, build your own version, send me a pull request. [docs/DESIGN.md](https://github.com/kuiperbelt-dev/cosmic-ext-characters/blob/main/docs/DESIGN.md) explains how it works inside.

## License

[GPL-3.0-or-later](https://github.com/kuiperbelt-dev/cosmic-ext-characters/blob/main/LICENSE). [THIRD-PARTY-LICENSES.md](https://github.com/kuiperbelt-dev/cosmic-ext-characters/blob/main/THIRD-PARTY-LICENSES.md) lists everything built into it.

The emoji data comes from Unicode and CLDR, and the short codes from [gemoji](https://github.com/github/gemoji) and [emoji-data](https://github.com/iamcal/emoji-data).

COSMIC is a trademark of System76, Inc. Characters is an independent project and is not affiliated with or endorsed by System76.

This project was written with substantial help from AI coding tools, and reviewed and tested by a human.
