#![forbid(unsafe_code)]

mod components;
mod google_connection;
mod view;

use components::sidebar::Page;
use google_connection::GoogleConnection;
use rune::AppSpec;

const WINDOW_SIZE: (f32, f32) = (640.0, 360.0);
const MIN_WINDOW_SIZE: (f32, f32) = (560.0, 220.0);

#[derive(Default)]
pub struct State {
    pub on: bool,
    page: Page,
    google: GoogleConnection,
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("on", |s| s.on = true),
            ("connections", |s| s.page = Page::Connections),
        ],
        min_size: Some(MIN_WINDOW_SIZE),
        poll: Some(|s, _, tx| s.google.poll(tx)),
        ..AppSpec::new("Desktop", WINDOW_SIZE, State::default, view::view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Chrome, ChromeInsets, Env, Runtime};

    #[test]
    fn tapping_the_switch_springs_the_knob_across() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(State::default(), view::view, WINDOW_SIZE, env);
        rt.frame(0.0);
        let knob_x = |rt: &Runtime<State>| rt.presented("knob").unwrap().0[0];
        let off = knob_x(&rt);

        let (x, y) = rt.find("switch").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..6 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.on);
        let mid = knob_x(&rt);
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
        let on = knob_x(&rt);
        assert!(
            off < mid && mid < on,
            "knob travels: {off} -> {mid} -> {on}"
        );
        assert!((on - off - 16.0).abs() < 0.01);
    }

    #[test]
    fn tabs_fit_alongside_window_controls_and_open_each_page() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(State::default(), view::view, MIN_WINDOW_SIZE, env);
        let titlebar_inset = Chrome::DEFAULT.titlebar_inset();
        rt.set_chrome_insets(ChromeInsets::new(titlebar_inset, 0.0, 0.0));
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Homepage);
        assert!(rt.find("switch").is_some());

        let mut previous_right = titlebar_inset;
        for page in Page::ALL {
            let ([x, y, width, _], _) = rt.presented(&format!("nav-{}", page.title())).unwrap();
            assert_eq!(y, 0.0);
            assert!(x > previous_right);
            previous_right = x + width;
        }
        assert!(previous_right < MIN_WINDOW_SIZE.0);

        for page in [
            Page::Workflows,
            Page::Chat,
            Page::Connections,
            Page::Homepage,
        ] {
            let (x, y) = rt.find(&format!("nav-{}", page.title())).unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);

            assert_eq!(rt.state.page, page);
            assert!(rt.find(page.title()).is_some());
            assert_eq!(rt.find("switch").is_some(), page == Page::Homepage);
            assert_eq!(
                rt.find("google-workspace-connect").is_some(),
                page == Page::Connections
            );
        }
    }

    #[test]
    fn tab_indicator_appears_and_disappears_with_hover() {
        let mut rt = Runtime::new(
            State::default(),
            view::view,
            MIN_WINDOW_SIZE,
            Env::new(true, 1.0),
        );
        let indicator_count = |rt: &Runtime<State>| {
            rt.instances()
                .iter()
                .filter(|instance| instance.rect[2..] == [22.0, 3.0] && instance.fill[3] > 0.0)
                .count()
        };

        rt.frame(0.0);
        assert_eq!(indicator_count(&rt), 0);

        let (x, y) = rt.find("nav-Workflows").unwrap();
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(indicator_count(&rt), 1);

        rt.pointer_move(x, 120.0);
        for _ in 0..15 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(indicator_count(&rt), 0);
    }
}
