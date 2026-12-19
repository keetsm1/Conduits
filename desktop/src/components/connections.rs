use rune::tok::{self, type_};
use rune::{Color, El, Shape, col, el, text};

use crate::State;
use crate::google_connection::Status;

pub(crate) fn google_workspace_card(status: Status, dark: bool, theme: tok::Theme) -> El {
    let accent = tok::accent(0, dark);
    let (label, detail, can_connect) = match status {
        Status::Ready => ("Connect", None, true),
        Status::Starting => ("Connecting…", Some("Starting MCP"), false),
        Status::SigningIn => ("Connecting…", Some("Finish in browser"), false),
        Status::Connected => ("Connected", None, false),
        Status::Failed(detail) => ("Retry", Some(detail), true),
    };

    let mut button = el()
        .key("google-workspace-connect")
        .role("button")
        .label(label)
        .size(108.0, 30.0)
        .center()
        .radius(8.0)
        .border(
            1.0,
            if can_connect {
                accent
            } else {
                theme.card_border
            },
        )
        .disabled(!can_connect)
        .child(text(label).font(type_::LABEL).color(if can_connect {
            theme.text
        } else {
            theme.text_secondary
        }));

    if can_connect {
        button = button
            .focusable(true)
            .focus_ring(2.0, 2.0, accent)
            .hover_group_pointer()
            .hover_fill(theme.hover)
            .on_press(|s: &mut State| s.google.connect());
    }

    let mark = Shape::new()
        .rounded_rect([0.0, 0.0, 9.0, 9.0], 2.0, Color::srgb(0x4285f4))
        .rounded_rect([12.0, 0.0, 9.0, 9.0], 2.0, Color::srgb(0xea4335))
        .rounded_rect([0.0, 12.0, 9.0, 9.0], 2.0, Color::srgb(0xfbbc04))
        .rounded_rect([12.0, 12.0, 9.0, 9.0], 2.0, Color::srgb(0x34a853));

    let mut card = col()
        .key("google-workspace-card")
        .size(140.0, 140.0)
        .center()
        .gap(8.0)
        .radius(18.0)
        .fill(theme.card)
        .border(1.0, theme.card_border)
        .child(el().size(21.0, 21.0).shape(mark))
        .child(
            text("Google Workspace")
                .font(type_::TITLE)
                .color(theme.text),
        )
        .child(button);

    if let Some(detail) = detail {
        card = card.child(text(detail).font(type_::LABEL).color(theme.text_secondary));
    }

    card
}
