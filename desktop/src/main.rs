#![forbid(unsafe_code)]

mod components;
mod google_connection;
mod view;

use components::sidebar::Page;
use google_connection::GoogleConnection;
use rune::AppSpec;

const WINDOW_SIZE: (f32, f32) = (1000.0, 700.0);
const MIN_WINDOW_SIZE: (f32, f32) = (640.0, 460.0);

#[derive(Default)]
pub struct State {
    page: Page,
    google: GoogleConnection,
    details: bool,
    hero: Option<rune::Pixels>,
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("workflows", |s| s.page = Page::Workflows),
            ("chat", |s| s.page = Page::Chat),
            ("connections", |s| s.page = Page::Connections),
        ],
        setup: Some(|s, _| {
            s.google.auto_connect();
            let bytes = include_bytes!("../assets/threshold.jpg");
            match rune::raster_rgba_contain(bytes, 1536, 1024, rune::ImageLimits::new()) {
                Ok((width, height, rgba)) => {
                    s.hero = Some(rune::Pixels::from_rgba(width, height, rgba));
                }
                Err(error) => eprintln!("Could not load workspace artwork: {error}"),
            }
        }),
        min_size: Some(MIN_WINDOW_SIZE),
        poll: Some(|s, _, tx| s.google.poll(tx)),
        ..AppSpec::new("Conduits", WINDOW_SIZE, State::default, view::view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Chrome, ChromeInsets, Env, Runtime};

    #[test]
    fn sidebar_items_fit_below_window_controls_and_open_each_page() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(State::default(), view::view, MIN_WINDOW_SIZE, env);
        let titlebar_inset = Chrome::DEFAULT.titlebar_inset();
        rt.set_chrome_insets(ChromeInsets::new(titlebar_inset, 0.0, 0.0));
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Homepage);

        let mut bottom = 36.;
        for page in Page::ALL {
            let ([x, y, width, height], _) =
                rt.presented(&format!("nav-{}", page.title())).unwrap();
            assert!(y > bottom);
            assert!(x >= 0. && x + width <= 178.);
            bottom = y + height;
        }
        assert!(bottom < MIN_WINDOW_SIZE.1);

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
            assert_eq!(
                rt.find("google-workspace-connect").is_some(),
                matches!(page, Page::Connections | Page::Homepage)
            );
        }
    }

    #[test]
    fn sidebar_indicator_marks_the_active_page_and_adds_one_on_hover() {
        let mut rt = Runtime::new(
            State::default(),
            view::view,
            MIN_WINDOW_SIZE,
            Env::new(true, 1.0),
        );
        let indicator_count = |rt: &Runtime<State>| {
            rt.instances()
                .iter()
                .filter(|instance| instance.rect[2..] == [3.0, 18.0] && instance.fill[3] > 0.0)
                .count()
        };

        rt.frame(0.0);
        assert_eq!(indicator_count(&rt), 1);

        let (x, y) = rt.find("nav-Workflows").unwrap();
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(indicator_count(&rt), 2);

        rt.pointer_move(400., 120.);
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(indicator_count(&rt), 1);
    }

    #[test]
    fn details_toggle_and_controls_fit_at_tab_breakpoint() {
        for width in [600., 719., 720., 1100.] {
            let mut rt = Runtime::new(
                State::default(),
                view::view,
                (width, 300.),
                Env::new(false, 1.),
            );
            rt.frame(0.);
            for key in ["google-workspace-connect", "nav-Connections"] {
                let ([x, y, w, h], _) = rt.presented(key).unwrap();
                assert!(x >= 0. && y >= 0. && x + w <= width && y + h <= 300.);
            }
            for key in ["nav-Connections", "details", "details"] {
                let (x, y) = rt.find(key).unwrap();
                rt.pointer_down(x, y);
                rt.pointer_up(x, y);
                rt.frame(0.);
                assert_eq!(rt.find("endpoint").is_some(), rt.state.details);
            }
            assert!(!rt.state.details);
        }
    }
}
