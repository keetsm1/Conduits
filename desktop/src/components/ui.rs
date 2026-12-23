//! White-forest palette, type scale and the few primitives every page composes.

use rune::{Color, El, Shape, Shadow, el, text, tok::TextStyle, tok::motion};

// Coal and forest: the shell the workspace lives in.
pub const COAL: u32 = 0x111411;
pub const PINE: u32 = 0x161c17;
pub const MOSS: u32 = 0x4f7350;
pub const FERN: u32 = 0x8fae8f;

// Paper and bone: the workspace itself.
pub const PAPER: u32 = 0xf3f1e9;
pub const BONE: u32 = 0xeceade;
pub const INK: u32 = 0x1b211c;
pub const SLATE: u32 = 0x5d665e;
pub const ASH: u32 = 0x969d93;
pub const HAIR: u32 = 0xdedbcd;
pub const HAIR_DEEP: u32 = 0xcac7b7;

// Status. The connections page speaks in these only.
pub const BRASS: u32 = 0xa67c47;
pub const CLAY: u32 = 0xa15642;

pub const HEADLINE: TextStyle = TextStyle::new(20., 500.).lh(25.);
pub const BODY: TextStyle = TextStyle::new(13., 400.).lh(19.);
pub const NAME: TextStyle = TextStyle::new(14., 500.).lh(20.);
pub const SMALL: TextStyle = TextStyle::new(12., 400.).lh(17.);
pub const EYEBROW: TextStyle = TextStyle::new(9.5, 500.).mono().tracking(1.3);
pub const META: TextStyle = TextStyle::new(10.5, 400.).mono().tracking(0.4);
pub const VALUE: TextStyle = TextStyle::new(11., 400.).mono();

pub fn c(hex: u32) -> Color {
    Color::srgb(hex)
}

pub fn ca(hex: u32, alpha: f32) -> Color {
    c(hex).alpha(alpha)
}

pub fn label(value: &'static str, font: TextStyle, ink: u32) -> El {
    text(value).font(font).color(c(ink))
}

/// A sub-pixel divider (`1 px` snapped), the way a page rule is drawn.
pub fn rule(ink: Color) -> El {
    el().h(1.).w_full().fill(ink)
}

pub fn spacer() -> El {
    el().grow(1.)
}

pub fn dot(color: u32, size: f32) -> El {
    el()
        .size(size, size)
        .radius(size / 2.)
        .fill(c(color))
        .shadow(0., 5., ca(color, 0.45))
}

pub fn action(node: El) -> El {
    node.focusable(true)
        .focus_ring(2., 1., c(MOSS))
        .hover_group_pointer()
        .hover_fill(ca(PAPER, 0.035))
        .hover_motion(motion::INSTANT, motion::SETTLE)
}

/// The one primary control: a forest key with paper type.
pub fn primary(title: &'static str) -> El {
    el()
        .role("button")
        .label(title)
        .focusable(true)
        .focus_ring(2., 2., c(MOSS))
        .h(32.)
        .px(14.)
        .center()
        .radius(6.)
        .fill(c(MOSS))
        .border(1., ca(COAL, 0.25))
        .box_shadow(Shadow {
            y: 1.,
            blur: 3.,
            spread: 0.,
            color: ca(COAL, 0.28),
            ..Shadow::default()
        })
        .hover_fill(c(0x5c835d))
        .press_fill(c(0x436244))
        .press_brightness(0.96)
        .child(label(title, META, PAPER))
}

/// The same key, inverted for use on forest or coal surfaces.
pub fn primary_paper(title: &'static str) -> El {
    el()
        .role("button")
        .label(title)
        .focusable(true)
        .focus_ring(2., 2., c(FERN))
        .h(31.)
        .px(14.)
        .center()
        .radius(6.)
        .fill(c(PAPER))
        .hover_fill(c(0xfffdf6))
        .press_fill(c(BONE))
        .press_brightness(0.96)
        .child(label(title, META, COAL))
}

/// The compact mono index used beside sections and cards.
pub fn index(number: &'static str, ink: u32) -> El {
    label(number, META, ink)
}

/// The brand: a conduit opened into three rising channels.
pub fn brand_mark(size: f32) -> El {
    let mark = Shape::new()
        .stroke([[2., 17.], [2., 7.]], 1.7, c(PAPER))
        .stroke([[8., 17.], [8., 11.]], 1.7, c(FERN))
        .stroke([[14., 17.], [14., 2.]], 1.7, c(MOSS))
        .rounded_rect([12.4, 0.4, 3.2, 3.2], 1.6, c(FERN));
    el().size(size, size * 18. / 16.).shape(mark)
}

