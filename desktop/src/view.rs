//! View function for the app.
//! Under `rune dev`, edits to function bodies in this file patch live without restarting.

use rune::tok::{self, motion, type_};
use rune::{Cx, El, col, el, text};

use crate::State;
use crate::components::connections::google_workspace_card;
use crate::components::sidebar::{Page, tab_bar};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let theme = tok::theme(dark);
    let mut content = col().grow(1.0).w_full().center().gap(16.0).child(
        text(s.page.title())
            .key(s.page.title())
            .role("heading")
            .font(type_::TITLE)
            .color(theme.text),
    );

    content = match s.page {
        Page::Homepage => content.child(lights(s, dark, theme)),
        Page::Connections => content.child(google_workspace_card(s.google.status(), dark, theme)),
        _ => content,
    };

    col()
        .w_full()
        .h_full()
        .fill(theme.bg)
        .child(tab_bar(s.page, dark, cx.chrome_insets()))
        .child(content)
}

fn lights(s: &State, dark: bool, t: tok::Theme) -> El {
    let title = text(if s.on { "Lights on" } else { "Lights off" })
        .font(type_::TITLE)
        .color(t.text);

    let knob = el()
        .key("knob")
        .size(18.0, 18.0)
        .radius(9.0)
        .fill(t.knob)
        .absolute(if s.on { 18.0 } else { 2.0 }, 2.0);

    let switch = el()
        .key("switch")
        .role("switch")
        .label("Lights")
        .checked(s.on)
        .focusable(true)
        .size(38.0, 22.0)
        .radius(11.0)
        .fill(if s.on {
            tok::accent(0, dark)
        } else {
            t.control_off
        })
        .motion(motion::SNAPPY)
        .on_press(|s: &mut State| s.on = !s.on)
        .child(knob);

    col().center().gap(16.0).child(title).child(switch)
}
