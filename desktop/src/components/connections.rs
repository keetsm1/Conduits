//! MCP servers: one shelf row on Home, the full record on Connections.

use super::ui::*;
use crate::{State, google_connection::Status};
use rune::{El, Shape, col, el, row, text, tok::TextStyle};

const MCP_ENDPOINT: &str = "localhost:8000/mcp";
const DESC: TextStyle = TextStyle::new(13., 400.).lh(20.);
const LEGEND: TextStyle = TextStyle::new(11.5, 400.).lh(17.);

pub struct StatusLine {
    pub label: &'static str,
    pub hint: &'static str,
    pub color: u32,
}

pub fn status_text(status: Status) -> StatusLine {
    match status {
        Status::Ready => StatusLine {
            label: "IDLE",
            hint: "Ready to start",
            color: ASH,
        },
        Status::Starting => StatusLine {
            label: "STARTING",
            hint: "Launching MCP",
            color: BRASS,
        },
        Status::SigningIn => StatusLine {
            label: "SIGNING IN",
            hint: "Finish in your browser",
            color: BRASS,
        },
        Status::Connected => StatusLine {
            label: "CONNECTED",
            hint: "Running locally",
            color: MOSS,
        },
        Status::Failed(message) => StatusLine {
            label: "FAILED",
            hint: message,
            color: CLAY,
        },
    }
}

/// A conduit fitting opened up: the three flows inside.
fn workspace_mark(size: f32) -> El {
    let mark = Shape::new()
        .stroke(
            [[2., 3.], [18., 3.], [18., 19.], [2., 19.], [2., 3.]],
            1.15,
            c(SLATE),
        )
        .rounded_rect([5.2, 7.2, 3., 7.6], 0.8, c(0x4285f4))
        .rounded_rect([9.5, 10.4, 3., 4.4], 0.8, c(0x34a853))
        .rounded_rect([13.8, 6.2, 3., 8.6], 0.8, c(0xea4335))
        .rounded_rect([5.2, 16.2, 11.6, 0.6], 0.3, c(HAIR_DEEP));
    el().size(size, size).shape(mark)
}

fn mark_tile(size: f32) -> El {
    col()
        .size(size, size)
        .center()
        .radius(8.)
        .fill(c(PAPER))
        .border(1., c(HAIR_DEEP))
        .child(workspace_mark(size * 0.55))
}

fn status_glyph(paused: bool) -> El {
    let shape = if paused {
        Shape::new()
            .rounded_rect([5.5, 4., 2.4, 10.], 1.2, c(CLAY))
            .rounded_rect([10.5, 4., 2.4, 10.], 1.2, c(CLAY))
    } else {
        Shape::new().rounded_rect([4.6, 4.6, 9.2, 9.2], 2.4, c(MOSS))
    };
    el().size(18., 18.).shape(shape)
}

/// One server, as it reads on the shelf.
pub fn google(s: &State, roomy: bool) -> El {
    let status = s.google.status();
    let line = status_text(status);
    let paused = matches!(status, Status::Starting | Status::SigningIn);
    let button = match status {
        Status::Ready => Some("CONNECT"),
        Status::Failed(_) => Some("RETRY"),
        _ => None,
    };

    let mut card_el = row()
        .w_full()
        .h(if roomy { 76. } else { 54. })
        .center_y()
        .gap(if roomy { 14. } else { 11. })
        .px(if roomy { 16. } else { 12. })
        .fill(c(PAPER))
        .border(1., c(HAIR))
        .radius(10.)
        .continuous_corners()
        .child(mark_tile(if roomy { 38. } else { 28. }))
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(if roomy { 6. } else { 2. })
                .child(label("Google Workspace", NAME, INK).truncate())
                .child(if roomy {
                    row()
                        .center_y()
                        .gap(7.)
                        .child(dot(line.color, 5.))
                        .child(label(line.label, EYEBROW, line.color))
                        .child(label("·", META, HAIR_DEEP))
                        .child(label(line.hint, LEGEND, SLATE))
                } else {
                    text(line.label).font(EYEBROW).color(c(line.color))
                }),
        );
    if let Some(title) = button {
        card_el = card_el.child(
            primary(title)
                .key("google-workspace-connect")
                .h(if roomy { 30. } else { 26. })
                .px(if roomy { 14. } else { 10. })
                .on_press(|s: &mut State| s.google.connect()),
        );
    } else {
        card_el = card_el.child(status_glyph(paused));
    }
    card_el
}

/// Home: the shelf row, labelled in the margin like a field note.
pub fn shelf(s: &State, roomy: bool) -> El {
    col()
        .w_full()
        .gap(8.)
        .child(row().center_y().gap(9.).child(label("MCP SERVER", EYEBROW, SLATE)))
        .child(google(s, roomy))
}

fn chevron(open: bool) -> El {
    let points = if open {
        [[2., 7.], [6., 3.], [10., 7.]]
    } else {
        [[4., 2.], [8., 6.], [4., 10.]]
    };
    el()
        .size(12., 12.)
        .shape(Shape::new().stroke(points, 1.4, c(MOSS)))
}

/// Connections: the page plate on the left, the server record and its details on the right.
pub fn page(s: &State, roomy: bool) -> El {
    let aside = col()
        .w(if roomy { 150. } else { 118. })
        .gap(10.)
        .child(
            col()
                .gap(7.)
                .child(label("CONNECTIONS", EYEBROW, SLATE))
                .child(label("04", HEADLINE, HAIR_DEEP)),
        )
        .child(if roomy {
            text(
                "One line between this workspace and the services you keep elsewhere. \
                 Connections run beside the app, not inside it.",
            )
            .font(DESC)
            .color(c(SLATE))
            .wrap()
        } else {
            text("Local connections, kept beside the app.")
                .font(SMALL)
                .color(c(SLATE))
                .wrap()
        })
        .child(
            row()
                .pt(if roomy { 8. } else { 2. })
                .center_y()
                .gap(8.)
                .child(el().h(1.).grow(1.).fill(c(HAIR_DEEP)))
                .child(dot(MOSS, 4.)),
        );

    let toggle = if s.details {
        "Hide server details"
    } else {
        "Server details"
    };
    let mut record = col()
        .w_full()
        .gap(if roomy { 12. } else { 8. })
        .child(label("MCP SERVERS", EYEBROW, SLATE))
        .child(rule(c(HAIR)))
        .child(google(s, roomy))
        .child(
            row()
                .w_full()
                .center_y()
                .gap(10.)
                .child(label("ENDPOINT", META, ASH))
                .child(label(MCP_ENDPOINT, VALUE, SLATE))
                .child(spacer())
                .child(
                    action(
                        row()
                            .key("details")
                            .role("button")
                            .label(toggle)
                            .checked(s.details),
                    )
                    .h(if roomy { 30. } else { 26. })
                    .px(12.)
                    .gap(8.)
                    .center_y()
                    .radius(6.)
                    .border(1., c(HAIR_DEEP))
                    .hover_fill(c(BONE))
                    .on_press(|s: &mut State| s.details = !s.details)
                    .child(chevron(s.details))
                    .child(
                        text(if s.details { "Hide details" } else { "Details" })
                            .font(SMALL)
                            .color(c(INK)),
                    ),
                ),
        );

    if s.details {
        let endpoint = || {
            row()
                .w_full()
                .center_y()
                .gap(10.)
                .child(el().w(76.)).child(label("ENDPOINT", META, ASH))
                .child(
                    text(format!("http://{MCP_ENDPOINT}"))
                        .font(VALUE)
                        .color(c(MOSS))
                        .key("endpoint"),
                )
        };
        let mut details = col()
            .w_full()
            .gap(if roomy { 11. } else { 3. })
            .pt(if roomy { 13. } else { 4. })
            .child(detail_row("TRANSPORT", "Streamable HTTP"))
            .child(endpoint());
        if roomy {
            details = details
                .child(detail_row("SERVER", "localhost:8000"))
                .child(detail_row("LAUNCH", "backend/connections/google"));
        }
        record = record
            .child(rule(c(HAIR)))
            .child(details);
    }

    row()
        .w_full()
        .h_full()
        .gap(if roomy { 28. } else { 18. })
        .pt(4.)
        .child(aside)
        .child(col().grow(1.).max_w(560.).child(record))
}

fn detail_row(key: &'static str, value: &'static str) -> El {
    row()
        .w_full()
        .center_y()
        .gap(10.)
        .child(el().w(76.)).child(label(key, META, ASH))
        .child(label(value, NAME, INK))
}
