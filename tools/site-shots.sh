#!/bin/bash
# The website's pictures: Characters in the real cosmic-comp, nested inside a headless vdesk desktop,
# over a made-up chat (tools/site-window.py). Never touches the live desktop: runtime, config, state
# and home folders are all its own.
#
#   tools/site-shots.sh OUTDIR [BINARY]
#
# OUTDIR gets the pictures as .webp, twice as large as they are shown, and the uncut ones in raw/.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=tools/runtime-dir.sh
. "$here/runtime-dir.sh"
out=$(realpath -m "${1:?usage: site-shots.sh OUTDIR [BINARY]}")
bin=$(realpath "${2:-$here/../target/release/cosmic-ext-characters}")
comp=${COMP:-/usr/bin/cosmic-comp}
for f in "$bin" "$comp"; do [ -x "$f" ] || { echo "site-shots: no $f" >&2; exit 2; }; done
for c in vdesk cosmic-randr swaybg wtype magick python3; do
  command -v $c > /dev/null || { echo "site-shots: $c is not installed" >&2; exit 2; }
done
raw=$out/raw
mkdir -p "$raw"

export VDESK_NAME=${VDESK_NAME:-characters-site-$$}
work=$(mktemp -d "${TMPDIR:-/tmp}/characters-site.XXXXXX")
state=$work/state/cosmic-ext-characters
cfg=$work/config/cosmic/dev.kuiperbelt.Characters/v1
mode=$work/config/cosmic/com.system76.CosmicTheme.Mode/v1
mkdir -p "$work"/{run,cache,data,home} "$state" "$cfg" "$mode"
chmod 700 "$work/run"
echo true > "$mode/is_dark"
pids=()
cleanup() {
  local pid
  for pid in "${pids[@]}"; do kill "$pid" 2> /dev/null || true; done
  sleep 0.5
  cp "$work"/*.log "$raw/"
  vdesk stop > /dev/null 2>&1 || true
  rm -rf "${work:?}"
}
trap cleanup EXIT

# A new window gets two thirds of the desktop.
scale=2 width=1600 height=1000
vdesk start "$((width * scale))x$((height * scale))" > /dev/null
outer=$(vdesk sh sh -c 'echo $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY')
bus=$(vdesk sh sh -c 'echo $DBUS_SESSION_BUS_ADDRESS')
# A pointer, for the sidebar of the viewer. It has to exist before the nested compositor starts.
python3 -I "$here/vinput.py" "$outer" "$((width * scale))" "$((height * scale))" --listen "$work/vin.sock" \
  > "$work/vin.log" 2>&1 < /dev/null &
pids+=($!)
for _ in $(seq 50); do [ -S "$work/vin.sock" ] && break; sleep 0.1; done
pointer() { python3 -I "$here/vclick.py" "$work/vin.sock" "$@"; }
pointer "move 2 2"
# Everything inside runs with this environment and nothing of the caller's.
base=(env -i HOME="$work/home" USER=someone PATH=/usr/bin:/bin LANG=en_US.UTF-8
  DBUS_SESSION_BUS_ADDRESS="$bus" DBUS_SYSTEM_BUS_ADDRESS="unix:path=$work/none"
  XDG_CONFIG_HOME="$work/config" XDG_STATE_HOME="$work/state" XDG_CACHE_HOME="$work/cache"
  XDG_DATA_HOME="$work/data" XDG_RUNTIME_DIR="$work/run")
"${base[@]}" WAYLAND_DISPLAY="$outer" COSMIC_BACKEND=winit "$comp" > "$work/comp.log" 2>&1 < /dev/null &
pids+=($!)
wl=
for _ in $(seq 100); do
  for s in "$work"/run/wayland-[0-9]; do [ ! -S "$s" ] || wl=${s##*/}; done
  [ -z "$wl" ] || break
  sleep 0.1
done
[ -n "$wl" ] || { echo "site-shots: cosmic-comp did not start" >&2; tail "$work/comp.log" >&2; exit 2; }
sleep 2
inner=("${base[@]}" WAYLAND_DISPLAY="$wl" GDK_BACKEND=wayland XDG_CURRENT_DESKTOP=COSMIC
  CHARACTERS_SOCKET="$work/sock" CHARACTERS_NO_START=1 KUIPERBELT_LOG=stderr
  CHARACTERS_CARET_DISPLAY="$work/run/$wl" CHARACTERS_NO_KEYS_OFFER=1)
refuse_live "${inner[@]}"
output=$("${inner[@]}" cosmic-randr list --kdl | sed -n 's/^output "\([^"]*\)".*/\1/p' | head -1)
"${inner[@]}" cosmic-randr mode --scale "$scale" "$output" "$((width * scale))" "$((height * scale))"

# bg LOG CMD...: CMD in the nested desktop; its process id is in $last.
bg() {
  local log=$1
  shift
  "${inner[@]}" "$@" > "$work/$log.log" 2>&1 < /dev/null &
  last=$!
  pids+=("$last")
}
magick -size "$((width * scale))x$((height * scale))" gradient:'#3a3570-#d98f8a' "$work/sky.png"
bg bg swaybg -i "$work/sky.png" -m fill
bg serve "$bin" serve
sleep 0.5
confirm_runtime "$last" "$work/run"
for _ in $(seq 100); do [ -S "$work/sock" ] && break; sleep 0.1; done
[ -S "$work/sock" ] || { echo "site-shots: the service did not start" >&2; exit 2; }

type_text() { "${inner[@]}" wtype -d 40 "$1"; sleep 0.6; }
key() { "${inner[@]}" wtype "$@"; sleep 0.5; }
popup() { "${inner[@]}" "$bin" show; sleep 1.4; }
shot() { sleep 0.8; vdesk shot "$raw/$1.png"; }
# Picks that fill "Frequently used", most used first; the counts are made up.
picks() {
  local n=30 e now
  now=$(date +%s)
  for e in 👍 😂 ❤️ 🎉 🙏 ✅ 👀 🔥; do printf '%s\t%s\t%s\n' "$e" "$n" "$now"; n=$((n - 3)); done > "$state/picks.tsv"
}
chat() {
  rm -f "$work/drawn"
  bg chat python3 -I "$here/site-window.py" "$work/drawn"
  window=$last
  for _ in $(seq 100); do [ -s "$work/drawn" ] && break; sleep 0.1; done
  [ -s "$work/drawn" ] || { echo "site-shots: the chat did not appear" >&2; cat "$work/chat.log" >&2; exit 2; }
  sleep 1
}
close_window() { kill "$window" 2> /dev/null || true; sleep 1; }

picks
chat
type_text "Thank you both "
popup; shot popup
type_text "heart"; shot search
key -k Return; sleep 1.5; shot inserted
key -k Return; shot sent
for word in ":tada:" "flag ca" "euro" "U+2192"; do
  popup; type_text "$word"; shot "find-$(echo "$word" | tr -dc a-z0-9)"; key -k Escape
done
popup; type_text "hand"; key -k Down; key -k Menu; key -k Right; key -k Right; shot tones
key -k Escape; key -k Escape
close_window

echo true > "$cfg/at_cursor"
sleep 1
picks
chat
type_text "See you at the dock "
popup; shot cursor
type_text "boat"; shot cursor-search
key -k Escape
close_window

bg viewer "$bin" viewer
window=$last
sleep 0.5
confirm_runtime "$window" "$work/run"
sleep 2.5
# The Arrows entry of the sidebar.
pointer "move 715 1408" "wait 0.3" "down" "wait 0.1" "up" "wait 0.5" "move 2 2"
shot viewer
type_text "e acute"; sleep 1.5; shot viewer-search
close_window
# cut NAME SHOT "X,Y WIDTHxHEIGHT" [WIDTH]: a part of a picture, in the desktop's own units, as wide
# as WIDTH pixels at the most.
cut() {
  local at size
  read -r at size <<< "$3"
  magick "$raw/$2.png" -crop "$((${size%x*} * scale))x$((${size#*x} * scale))+$((${at%,*} * scale))+$((${at#*,} * scale))" \
    +repage -resize "${4:-1090}x>" -strip -quality 84 -define webp:method=6 "$out/$1.webp"
}
# The window is 1044 x 660 at 290,136; the popup 378 x 440 at 611,235.
cut search search "242,96 1140x740" 2176
cut search-small search "592,216 640x600"
cut card search "600,226 480x270" 1000
cut inserted inserted "700,600 660x212"
for name in tada flagca euro 2192; do cut "find-$name" "find-$name" "615,240 368x200" 736; done
cut tones tones "600,226 545x300"
cut cursor cursor "700,226 660x610"
cut viewer viewer "242,96 1140x740" 2176
cut viewer-small viewer "500,126 850x690"
ls -l "$out"
