use rune::tok::{self, motion, type_};
use rune::{ChromeInsets, Color, El, Shape, col, el, oklch, row, text};

use crate::State;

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
            Self::Homepage => "Homepage",
            Self::Workflows => "Workflows",
            Self::Chat => "Chat",
            Self::Connections => "Connections",
        }
    }

    fn icon(self, color: Color) -> El {
        let shape = Shape::new();
        let weight = 1.5;
        let shape = match self {
            Self::Homepage => shape.stroke(
                [
                    [2.0, 8.0],
                    [9.0, 2.5],
                    [16.0, 8.0],
                    [15.0, 8.0],
                    [15.0, 15.5],
                    [11.0, 15.5],
                    [11.0, 11.0],
                    [7.0, 11.0],
                    [7.0, 15.5],
                    [3.0, 15.5],
                    [3.0, 8.0],
                    [2.0, 8.0],
                ],
                weight,
                color,
            ),
            Self::Workflows => shape
                .stroke(
                    [[5.0, 9.0], [8.5, 9.0], [8.5, 4.5], [12.0, 4.5]],
                    weight,
                    color,
                )
                .stroke([[8.5, 9.0], [8.5, 13.5], [12.0, 13.5]], weight, color)
                .rounded_rect([1.0, 7.0, 5.0, 4.0], 1.0, color)
                .rounded_rect([12.0, 2.5, 5.0, 4.0], 1.0, color)
                .rounded_rect([12.0, 11.5, 5.0, 4.0], 1.0, color),
            Self::Chat => shape.stroke(
                [
                    [4.0, 3.0],
                    [14.0, 3.0],
                    [16.0, 5.0],
                    [16.0, 11.0],
                    [14.0, 13.0],
                    [8.0, 13.0],
                    [4.0, 16.0],
                    [4.0, 13.0],
                    [2.0, 11.0],
                    [2.0, 5.0],
                    [4.0, 3.0],
                ],
                weight,
                color,
            ),
            Self::Connections => shape
                .stroke([[6.5, 2.0], [6.5, 6.0]], weight, color)
                .stroke([[11.5, 2.0], [11.5, 6.0]], weight, color)
                .stroke(
                    [
                        [4.5, 6.0],
                        [13.5, 6.0],
                        [13.5, 9.5],
                        [11.0, 12.0],
                        [7.0, 12.0],
                        [4.5, 9.5],
                        [4.5, 6.0],
                    ],
                    weight,
                    color,
                )
                .stroke([[9.0, 12.0], [9.0, 16.0]], weight, color),
        };

        el().size(18.0, 18.0).shape(shape)
    }
}

pub(crate) fn tab_bar(active_page: Page, dark: bool, chrome: ChromeInsets) -> El {
    let theme = tok::theme(dark);
    let accent = tok::accent(0, dark);
    let hover_indicator = if dark {
        oklch(0.80, 0.12, 256.0)
    } else {
        oklch(0.48, 0.15, 256.0)
    };
    let mut nav = row()
        .w_full()
        .pl(chrome.leading + 10.0)
        .pr(chrome.trailing + 10.0)
        .pt(chrome.top)
        .gap(8.0)
        .center()
        .role("tablist")
        .label("Pages");

    for (index, page) in Page::ALL.into_iter().enumerate() {
        let active = page == active_page;
        let label_color = if active {
            theme.text
        } else {
            theme.text_secondary
        };
        nav = nav.child(
            col()
                .key(format!("nav-{}", page.title()))
                .h(38.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .radius(8.0)
                .hover_group_pointer()
                .hover_motion(motion::INSTANT, motion::INSTANT)
                .role("tab")
                .label(page.title())
                .checked(active)
                .position_in_set(index + 1, Page::ALL.len())
                .focusable(true)
                .focus_ring(2.0, 0.0, accent)
                .on_press(move |state: &mut State| state.page = page)
                .child(
                    el().size(22.0, 3.0)
                        .radius(1.5)
                        .fill(Color::TRANSPARENT)
                        .group_fill(hover_indicator),
                )
                .child(
                    row()
                        .center_y()
                        .gap(8.0)
                        .child(page.icon(if active { accent } else { label_color }))
                        .child(text(page.title()).font(type_::LABEL).color(label_color)),
                ),
        );
    }

    nav
}
