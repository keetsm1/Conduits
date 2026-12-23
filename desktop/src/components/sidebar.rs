//! The shell: an ink-forest rail with a numbered index, and the mark that opens it.

use super::ui::*;
use crate::State;
use rune::{Color, El, Shape, col, el, row, text, tok::TextStyle, tok::motion};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Page {
    #[default]
    Homepage,
    Workflows,
    Chat,
    Connections,
}

impl Page {
    pub(crate) const ALL: [Self; 4] = [
        Self::Homepage,
        Self::Workflows,
        Self::Chat,
        Self::Connections,
    ];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Homepage => "Home",
            Self::Workflows => "Workflows",
            Self::Chat => "Chat",
            Self::Connections => "Connections",
        }
    }

    /// The numbered index printed beside the title, as a plate number on a map.
    pub(crate) fn index(self) -> &'static str {
        match self {
            Self::Homepage => "01",
            Self::Workflows => "02",
            Self::Chat => "03",
            Self::Connections => "04",
        }
    }

    pub(crate) fn icon(self, color: Color) -> El {
        let weight = 1.4;
        let shape = Shape::new();
        let shape = match self {
            Self::Homepage => shape.stroke(
                [
                    [2.0, 8.4],
                    [9.0, 2.4],
                    [16.0, 8.4],
                    [16.0, 16.0],
                    [11.4, 16.0],
                    [11.4, 11.6],
                    [6.6, 11.6],
                    [6.6, 16.0],
                    [2.0, 16.0],
                    [2.0, 8.4],
                ],
                weight,
                color,
            ),
            Self::Workflows => shape
                .stroke([[3.0, 9.0], [7.6, 9.0]], weight, color)
                .stroke([[10.4, 9.0], [15.0, 9.0]], weight, color)
                .stroke([[9.0, 9.0], [9.0, 4.4]], weight, color)
                .rounded_rect([1.2, 7.2, 3.6, 3.6], 0.9, color)
                .rounded_rect([12.6, 7.2, 3.6, 3.6], 0.9, color)
                .rounded_rect([7.2, 1.4, 3.6, 3.6], 0.9, color),
            Self::Chat => shape.stroke(
                [
                    [4.0, 3.0],
                    [14.4, 3.0],
                    [16.0, 4.6],
                    [16.0, 10.6],
                    [14.0, 12.6],
                    [7.4, 12.6],
                    [4.0, 16.0],
                    [4.0, 12.6],
                    [2.0, 10.6],
                    [2.0, 5.0],
                    [4.0, 3.0],
                ],
                weight,
                color,
            ),
            Self::Connections => shape
                .rounded_rect([1.4, 5.6, 8.6, 6.8], 3.4, color)
                .rounded_rect([8.0, 5.6, 8.6, 6.8], 3.4, color),
        };
        el().size(18., 18.).shape(shape)
    }
}

/// The rail. `waiting` lights the foot of it when a connection needs the user.
pub(crate) fn tabs(active: Page, compact: bool, top: f32, waiting: bool) -> El {
    let brand = if compact {
        row().h(54.).justify_center().child(brand_mark(21.))
    } else {
        row()
            .h(54.)
            .center_y()
            .gap(11.)
            .child(brand_mark(21.))
            .child(
                text("Conduits")
                    .font(TextStyle::new(16.5, 600.).tracking(-0.3))
                    .color(c(PAPER)),
            )
    };
    let wordmark = if compact {
        row()
    } else {
        row()
            .w_full()
            .h(20.)
            .center_y()
            .px(10.)
            .child(label("WORKSPACE", EYEBROW, FERN))
            .child(spacer())
            .child(label("v0.1", META, ASH))
    };

    let mut list = col().gap(2.).role("tablist").label("Pages");
    for page in Page::ALL {
        let selected = active == page;
        let row_el = if compact {
            nav_compact(page, selected)
        } else {
            nav_item(page, selected)
        };
        list = list.child(row_el);
    }

    let foot = if compact {
        col().w_full().pt(12.).child(row().h(24.).justify_center().child(dot(
            if waiting { BRASS } else { MOSS },
            5.,
        )))
    } else {
        col()
            .w_full()
            .pt(12.)
            .gap(3.)
            .child(label("WORKSPACE MCP", EYEBROW, FERN))
            .child(
                row()
                    .center_y()
                    .gap(7.)
                    .child(dot(if waiting { BRASS } else { MOSS }, 5.))
                    .child(label("localhost:8000", META, BONE)),
            )
    };

    col()
        .w(if compact { 62. } else { 192. })
        .h_full()
        .pt(top)
        .px(if compact { 9. } else { 14. })
        .fill(c(COAL))
        .gradient(c(COAL), c(PINE))
        .border_sides([0., 1., 0., 0.], ca(COAL, 0.9))
        .child(brand)
        .child(wordmark)
        .child(el().h(if compact { 10. } else { 14. }))
        .child(list)
        .child(spacer())
        .child(rule(ca(PAPER, 0.07)))
        .child(foot)
}

fn nav_item(page: Page, selected: bool) -> El {
    let text_color: Color = if selected { c(PAPER) } else { ca(PAPER, 0.7) };
    action(row())
        .key(format!("nav-{}", page.title()))
        .role("tab")
        .label(page.title())
        .checked(selected)
        .position_in_set(
            Page::ALL.iter().position(|p| *p == page).unwrap() + 1,
            Page::ALL.len(),
        )
        .w_full()
        .h(34.)
        .center_y()
        .gap(8.)
        .pl(12.)
        .pr(9.)
        .fill(c(if selected { PINE } else { COAL }))
        .border(1., if selected { ca(MOSS, 0.4) } else { c(COAL) })
        .radius(5.)
        .hover_fill(c(PINE))
        .hover_border(ca(FERN, 0.28))
        .hover_motion(motion::INSTANT, motion::SETTLE)
        .on_press(move |s: &mut State| s.page = page)
        .child(text(page.index()).font(META).color(if selected { c(FERN) } else { ca(FERN, 0.55) }))
        .child(text(title_of(page)).font(META).color(text_color))
        .child(spacer())
        .child(
            page.icon(c(if selected { PAPER } else { FERN }))
                .group_color(c(PAPER)),
        )
        .child(
            el()
                .absolute(0., 8.)
                .size(3., 18.)
                .radius(2.)
                .fill(ca(FERN, if selected { 1. } else { 0. }))
                .group_fill(c(FERN))
                .hover_motion(motion::INSTANT, motion::INSTANT),
        )
}

fn nav_compact(page: Page, selected: bool) -> El {
    action(row())
        .key(format!("nav-{}", page.title()))
        .role("tab")
        .label(page.title())
        .help(page.title())
        .checked(selected)
        .position_in_set(
            Page::ALL.iter().position(|p| *p == page).unwrap() + 1,
            Page::ALL.len(),
        )
        .size(36., 36.)
        .center()
        .fill(c(if selected { PINE } else { COAL }))
        .border(1., if selected { ca(MOSS, 0.4) } else { c(COAL) })
        .radius(6.)
        .hover_fill(c(PINE))
        .on_press(move |s: &mut State| s.page = page)
        .child(page.icon(if selected { c(PAPER) } else { ca(FERN, 0.8) }))
        .child(
            el()
                .absolute(0., 9.)
                .size(3., 18.)
                .radius(2.)
                .fill(ca(FERN, if selected { 1. } else { 0. }))
                .group_fill(c(FERN))
                .hover_motion(motion::INSTANT, motion::INSTANT),
        )
}

fn title_of(page: Page) -> &'static str {
    match page {
        Page::Homepage => "HOME",
        Page::Workflows => "WORKFLOWS",
        Page::Chat => "CHAT",
        Page::Connections => "CONNECTIONS",
    }
}
