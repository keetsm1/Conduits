use crate::{
    State,
    components::{
        connections,
        sidebar::{Page, tabs},
        ui::*,
    },
};
use rune::{Cx, El, ScrollSpec, Shape, SurfaceFit, col, el, row, text, tok::TextStyle};
use std::f32::consts::{FRAC_PI_2, PI};

const HERO_MIN: f32 = 178.;
const LINKS_H: f32 = 84.;
const CAPTION: TextStyle = TextStyle::new(12., 400.).lh(18.);

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (width, height) = cx.window_size();
    let top = cx.chrome_insets().top.max(32.);
    let pad = if width < 720. { 16. } else { 22. };
    let roomy = width >= 860. && height - top >= 420.;
    let waiting = matches!(s.google.status(), crate::google_connection::Status::SigningIn);

    let header = row()
        .h(54.)
        .center_y()
        .gap(12.)
        .px(pad)
        .child(label(s.page.index(), META, ASH))
        .child(el().w(18.).h(1.).fill(c(HAIR_DEEP)))
        .child(
            text(s.page.title())
                .font(HEADLINE)
                .color(c(INK))
                .key(s.page.title())
                .role("heading"),
        )
        .child(spacer())
        .child(label("CONDUITS / WORKSPACE", META, HAIR_DEEP));

    let body = match s.page {
        Page::Homepage => home(s, roomy),
        Page::Connections => connections::page(s, roomy),
        Page::Workflows => empty(
            Page::Workflows,
            "02 — WORKFLOWS",
            "Nothing flows yet",
            "Workflow editing lands in a later build. Your connections already feed it.",
            "Draw a workflow",
        ),
        Page::Chat => empty(
            Page::Chat,
            "03 — CHAT",
            "No agent is listening",
            "Chat needs an agent runtime. Point one at an MCP server and it will answer here.",
            "Choose an agent",
        ),
    };

    row()
        .w_full()
        .h_full()
        .fill(c(PAPER))
        .child(tabs(s.page, width < 720., top, waiting))
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .h_full()
                .pt(top)
                .child(header)
                .child(rule(c(HAIR)))
                .child(
                    col()
                        .grow(1.)
                        .min_h(0.)
                        .scroll(ScrollSpec::default())
                        .px(pad)
                        .pt(if roomy { 18. } else { 10. })
                        .pb(if roomy { 16. } else { 10. })
                        .child(body),
                ),
        )
}

const SIDE_W: f32 = 304.;

fn home(s: &State, roomy: bool) -> El {
    if !roomy {
        return row()
            .w_full()
            .gap(18.)
            .child(col().grow(1.).min_w(0.).child(links()))
            .child(col().grow(1.).min_w(0.).child(connections::shelf(s, roomy)));
    }
    row()
        .w_full()
        .h_full()
        .gap(18.)
        .child(
            col()
                .grow(1.)
                .min_w(210.)
                .min_h(HERO_MIN)
                .child(hero(s)),
        )
        .child(
            col()
                .w(SIDE_W)
                .h_full()
                .gap(14.)
                .child(links())
                .child(spacer())
                .child(el().h(12.))
                .child(rule(c(HAIR)))
                .child(el().h(12.))
                .child(connections::shelf(s, roomy)),
        )
}

fn hero(s: &State) -> El {
    let mut card = col()
        .w_full()
        .h_full()
        .radius(12.)
        .clip_rounded(12.)
        .fill(c(0x121913));

    if let Some(image) = &s.hero {
        card = card.child(
            el()
                .absolute(0., 0.)
                .w_full()
                .h_full()
                .pixels_fit(image, SurfaceFit::Fill),
        );
    }

    card.child(
        el()
            .absolute(0., 0.)
            .w(330.)
            .h_full()
            .linear_gradient(
                FRAC_PI_2,
                [
                    (0.0, ca(0x121913, 0.97)),
                    (0.55, ca(0x121913, 0.72)),
                    (1.0, ca(0x121913, 0.0)),
                ],
            ),
    )
    .child(
        el()
            .absolute(0., 0.)
            .w_full()
            .h_full()
            .linear_gradient(
                PI,
                [
                    (0.0, ca(0x0b100c, 0.55)),
                    (0.35, ca(0x0b100c, 0.0)),
                    (1.0, ca(0x0b100c, 0.6)),
                ],
            ),
    )
    .child(
        el()
            .absolute(0., 0.)
            .w_full()
            .h_full()
            .continuous_corners()
            .border_sides([1., 1., 1., 1.], ca(0x4f7350, 0.22)),
    )
    .child(
        col()
            .w_full()
            .grow(1.)
            .justify_between()
            .px(24.)
            .py(20.)
            .child(
                row()
                    .center_y()
                    .gap(9.)
                    .child(el().size(5., 5.).radius(2.5).fill(c(FERN)))
                    .child(text("01 — YOUR WORKSPACE").font(EYEBROW).color(ca(FERN, 0.9))),
            )
            .child(
                col()
                    .gap(12.)
                    .child(
                        text("A quiet line to every workspace you keep.")
                            .font(TextStyle::new(25., 300.).lh(31.).tracking(-0.3))
                            .color(c(PAPER))
                            .wrap(),
                    )
                    .child(
                        row()
                            .center_y()
                            .gap(14.)
                            .child(
                                primary_paper("OPEN CONNECTIONS")
                                    .on_press(|s: &mut State| s.page = Page::Connections),
                            )
                            .child(text("Local first · nothing leaves this machine").font(SMALL).color(ca(PAPER, 0.62)).truncate()),
                    ),
            ),
    )
}

fn links() -> El {
    col()
        .w_full()
        .gap(9.)
        .child(label("YOUR WORKSPACE", EYEBROW, SLATE))
        .child(el().h(1.))
        .child(shortcut(Page::Workflows, "01", "A route from one service to the next"))
        .child(shortcut(Page::Chat, "02", "Ask the workspace in plain words"))
}

fn shortcut(page: Page, number: &'static str, caption: &'static str) -> El {
    action(row())
        .key(format!("open-{}", page.title()))
        .role("button")
        .label(page.title())
        .w_full()
        .h(LINKS_H)
        .px(14.)
        .center_y()
        .gap(13.)
        .radius(10.)
        .continuous_corners()
        .fill(c(BONE))
        .border(1., c(HAIR))
        .hover_border(c(HAIR_DEEP))
        .on_press(move |s: &mut State| s.page = page)
        .child(index(number, ASH))
        .child(page.icon(c(SLATE)))
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(3.)
                .child(label(page.title(), NAME, INK).truncate())
                .child(label(caption, CAPTION, SLATE).truncate()),
        )
        .child(arrow(c(MOSS)))
}

fn arrow(ink: rune::Color) -> El {
    el().size(9., 9.).shape(
        Shape::new()
            .stroke([[1., 8.], [8., 1.]], 1.3, ink)
            .stroke([[3.2, 1.], [8., 1.], [8., 5.8]], 1.3, ink),
    )
}

fn empty(page: Page, plate_title: &'static str, title: &str, detail: &str, key: &'static str) -> El {
    let art = if page == Page::Chat {
        plate("THREAD", chat_art())
    } else {
        plate("ROUTE", flow_art())
    };
    let state = if page == Page::Chat {
        "AWAITING AN AGENT"
    } else {
        "EMPTY WORKSPACE"
    };
    col()
        .w_full()
        .h_full()
        .radius(12.)
        .fill(c(PAPER))
        .border(1., c(HAIR))
        .child(
            row()
                .w_full()
                .pt(16.)
                .px(18.)
                .center_y()
                .gap(9.)
                .child(dot(MOSS, 4.))
                .child(label(plate_title, EYEBROW, SLATE))
                .child(spacer())
                .child(label(state, EYEBROW, ASH)),
        )
        .child(el().h(14.))
        .child(rule(c(HAIR)))
        .child(
            row()
                .grow(1.)
                .w_full()
                .px(26.)
                .pt(20.)
                .pb(10.)
                .center_y()
                .gap(24.)
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .items_start()
                        .gap(12.)
                        .child(
                            text(title)
                                .font(TextStyle::new(23., 300.).lh(29.).tracking(-0.2))
                                .color(c(INK)),
                        )
                        .child(text(detail).font(BODY).color(c(SLATE)).max_w(340.).wrap())
                        .child(el().h(2.))
                        .child(
                            action(
                                row()
                                    .h(30.)
                                    .px(13.)
                                    .center_y()
                                    .gap(8.)
                                    .radius(6.)
                                    .border(1., c(HAIR_DEEP)),
                            )
                            .key(key)
                            .role("button")
                            .label(key)
                            .child(label(key, SMALL, INK))
                            .child(arrow(c(SLATE))),
                        )
                        .child(spacer())
                        .child(
                            row()
                                .center_y()
                                .gap(8.)
                                .child(dot(ASH, 4.))
                                .child(label(
                                    if page == Page::Chat { "No agent configured" } else { "No workflows yet" },
                                    META,
                                    ASH,
                                )),
                        ),
                )
                .child(art),
        )
}

/// A little plate, the way a map keeps its diagram in the margin.
fn plate(label_text: &'static str, art: El) -> El {
    col()
        .w(208.)
        .radius(10.)
        .fill(c(BONE))
        .border(1., c(HAIR_DEEP))
        .clip_rounded(10.)
        .child(
            row()
                .w_full()
                .h(26.)
                .px(11.)
                .center_y()
                .gap(7.)
                .fill(c(PAPER))
                .child(el().size(4., 4.).radius(2.).fill(c(MOSS)))
                .child(label(label_text, META, ASH)),
        )
        .child(el().h(1.))
        .child(col().w_full().h(146.).center().child(art))
}

/// Two frames and the line between them: the shape of a workflow.
fn flow_art() -> El {
    let art = Shape::new()
        .stroke([[26., 52.], [26., 22.], [76., 22.], [76., 52.], [26., 52.]], 1.2, c(HAIR_DEEP))
        .stroke([[112., 52.], [112., 22.], [162., 22.], [162., 52.], [112., 52.]], 1.2, c(HAIR_DEEP))
        .stroke([[82., 37.], [106., 37.]], 1.2, c(HAIR_DEEP))
        .stroke([[91., 32.], [99., 37.], [91., 42.]], 1.3, c(MOSS))
        .rounded_rect([39., 31., 8., 6.], 1.4, c(HAIR_DEEP))
        .rounded_rect([125., 31., 8., 6.], 1.4, c(HAIR_DEEP))
        .rounded_rect([40., 32., 6., 4.], 1.2, c(MOSS))
        .rounded_rect([126., 32., 6., 4.], 1.2, c(MOSS));
    el().w(188.).h(72.).shape(art)
}

/// Two notes laid over one another: the shape of a thread.
fn chat_art() -> El {
    let art = Shape::new()
        .stroke(
            [[26., 14.], [104., 14.], [120., 30.], [120., 62.], [26., 62.], [26., 14.]],
            1.2,
            c(HAIR_DEEP),
        )
        .rounded_rect([39., 30., 8., 8.], 4., c(HAIR_DEEP))
        .rounded_rect([53., 30., 8., 8.], 4., c(HAIR_DEEP))
        .rounded_rect([67., 30., 8., 8.], 4., c(MOSS))
        .rounded_rect([84., 46., 72., 34.], 8., c(PAPER))
        .stroke(
            [[92., 54.], [140., 54.], [152., 66.], [152., 72.], [92., 72.], [92., 54.]],
            1.2,
            c(HAIR_DEEP),
        )
        .rounded_rect([102., 63., 5., 5.], 2.5, c(MOSS))
        .rounded_rect([111., 63., 5., 5.], 2.5, c(HAIR_DEEP));
    el().w(176.).h(82.).shape(art)
}
