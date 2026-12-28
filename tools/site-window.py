#!/usr/bin/env python3
"""site-window.py READY: a made-up chat window with a text field, for tools/site-shots.sh.

It writes "drawn" to the file READY once it is on screen. The people and messages are invented.
"""
import sys

import gi

gi.require_version("Gdk", "4.0")
gi.require_version("Gtk", "4.0")
from gi.repository import Gdk, GLib, Gtk  # noqa: E402

READY = sys.argv[1]
# Who, what, when; no name for the messages sent from this side.
MESSAGES = [
    ("Noor", "The 9:30 ferry is booked for all five of us 🎉", "18:02"),
    ("Elias", "Great! I’ll bring the map and the big thermos", "18:05"),
    ("", "I have sandwiches and apples", "18:11"),
    ("Noor", "Forecast says dry until four. Take a hat anyway", "18:14"),
    ("Elias", "And something to swim in 🏊", "18:15"),
    ("", "Already in my bag", "18:19"),
]
CHATS = [
    ("Fern Lake hike", "Already in my bag", "18:19"),
    ("Book club", "Chapter nine by Tuesday", "16:40"),
    ("Allotment", "Who has the watering can?", "12:07"),
    ("Mira", "Thanks, got it", "Fri"),
    ("Choir", "Room 4 this week", "Thu"),
]
CSS = """
window { background: #fbfaf7; color: #22282b; font-family: "Open Sans"; font-size: 15px; }
headerbar { background: #efede8; color: #22282b; box-shadow: none; border-bottom: 1px solid #dedbd3; min-height: 44px; }
.chats { background: #f3f1ec; border-right: 1px solid #dedbd3; padding: 10px 8px; }
.chat { padding: 9px 12px; border-radius: 10px; }
.chat.open { background: #dfe9e6; }
.name { font-weight: 600; }
.dim { color: #747b7d; font-size: 13px; }
.bubble { background: #ecebe6; border-radius: 14px; padding: 8px 13px; }
.bubble.own { background: #cfe6e1; }
.who { color: #2b7a6c; font-weight: 600; font-size: 13px; }
entry { background: #ffffff; color: #22282b; border: 1px solid #cfccc4; border-radius: 20px;
        padding: 0 16px; min-height: 40px; font-size: 16px; caret-color: #2b7a6c;
        outline: none; box-shadow: none; }
"""


def label(text, *classes, **props):
    return Gtk.Label(label=text, css_classes=list(classes), xalign=0, **props)


def chat_row(name, last, when, is_open):
    row = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, css_classes=["chat"] + (["open"] if is_open else []))
    top = Gtk.Box()
    top.append(label(name, "name", hexpand=True))
    top.append(label(when, "dim"))
    row.append(top)
    row.append(label(last, "dim"))
    return row


def bubble(who, text, when):
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, css_classes=["bubble"] + ([] if who else ["own"]),
                  halign=Gtk.Align.START if who else Gtk.Align.END)
    if who:
        box.append(label(who, "who"))
    line = Gtk.Box(spacing=12)
    line.append(label(text))
    line.append(label(when, "dim", valign=Gtk.Align.END))
    box.append(line)
    return box


def activate(app):
    css = Gtk.CssProvider()
    css.load_from_data(CSS, -1)
    Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_USER)
    window = Gtk.ApplicationWindow(application=app, title="Fern Lake hike", default_width=1040, default_height=660)
    window.set_titlebar(Gtk.HeaderBar())
    chats = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2, css_classes=["chats"], width_request=250)
    for n, chat in enumerate(CHATS):
        chats.append(chat_row(*chat, n == 0))
    thread = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=10, vexpand=True, valign=Gtk.Align.END)
    for message in MESSAGES:
        thread.append(bubble(*message))
    entry = Gtk.Entry(placeholder_text="Message")

    def send(_):
        thread.append(bubble("", entry.get_text(), "18:24"))
        entry.set_text("")

    entry.connect("activate", send)
    right = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=16, hexpand=True,
                    margin_start=22, margin_end=22, margin_top=16, margin_bottom=18)
    right.append(thread)
    right.append(entry)
    both = Gtk.Box()
    both.append(chats)
    both.append(right)
    window.set_child(both)
    entry.grab_focus()
    window.present()

    def drawn():
        with open(READY, "w", encoding="utf-8") as f:
            f.write("drawn")

    GLib.timeout_add(1200, drawn)


Gtk.Settings.get_default().set_property("gtk-enable-animations", False)
Gtk.Settings.get_default().set_property("gtk-cursor-blink", False)
app = Gtk.Application(application_id="org.example.Chat", flags=32)  # NON_UNIQUE
app.connect("activate", activate)
app.run([])
