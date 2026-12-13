use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    TitlebarOptions, Window, WindowOptions,
    base::StyledExt,
    component::{button::*, input::*, label::*},
    div,
    prelude::*,
    *,
};
use rayon::prelude::*;

use std::path::PathBuf;

mod media;
#[allow(unused_imports)]
use media::*;

pub fn working_dir() -> Result<PathBuf, anyhow::Error> {
    //let path_buf = std::env::current_exe()?.parent().unwrap().to_path_buf(); // Use this for building.
    let path_buf = std::env::current_dir()?; // Use this for debugging.
    return Ok(path_buf);
}

struct Application {
    count: usize,
}

impl Render for Application {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strvec: Vec<String> = (0..self.count)
            .into_par_iter()
            .map(|_| format!("count: {}", self.count))
            .collect();
        let labvec: Vec<AnyElement> = strvec
            .into_iter()
            .enumerate()
            .map(|(i, text)| Label::new(text).id(i).into_any_element())
            .collect();

        div()
            .flex()
            .flex_wrap()
            .justify_center()
            .items_center()
            .gap_2()
            .child(
                Button::new("inc")
                    .primary()
                    .label("Increment")
                    .on_click(cx.listener(|this, _e, _w, cx| {
                        this.count += 1;
                        cx.notify();
                    }))
                    .h_16()
                    .bg(rgb(0xa0a0ff)),
            )
            .children(labvec)
    }
}

struct SetupWizard {
    media_paths: Vec<String>,
    input_state: Option<Entity<InputState>>,
    _subscription: Option<Subscription>,
}

impl Render for SetupWizard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let top_label: Label = Label::new("Setup Wizard")
            .absolute()
            .top(px(12_f32))
            .left_0()
            .right_0()
            .text_center()
            .underline()
            .font_bold()
            .font_family("Consolas")
            .text_size(px(32_f32))
            .self_center();

        // Listens for inputs.
        if self.input_state.is_none() {
            let state = cx.new(|cx| InputState::new(window, cx).placeholder("Type here..."));

            self._subscription = Some(cx.subscribe_in(
                &state,
                window,
                |view, state, event, _window, cx| match event {
                    gpui_kit::component::input::InputEvent::Change => {}
                    gpui_kit::component::input::InputEvent::PressEnter { .. } => {
                        view.media_paths.push(state.read(cx).value().to_string());
                        println!("INPUT FINISHED '{}'!", state.read(cx).value().to_string());
                        view.input_state = None;
                        view._subscription = None;
                    }
                    _ => {}
                },
            ));
            self.input_state = Some(state);
        }
        let state = self.input_state.as_ref().unwrap();
        let path_box = div()
            .absolute()
            .pt(relative(0.02_f32))
            .top(relative(0.02_f32))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(div().w(relative(0.3_f32)).child(Input::new(&state)));
        div().size_full().child(top_label).child(path_box)
    }
}

pub fn setup() {
    let options = WindowOptions {
        // icon only works on linux, for windows you need build.rs and some random shit lol.
        titlebar: Some(TitlebarOptions {
            title: Some("Reef Media Manager [SETUP]".into()),
            ..Default::default()
        }),
        ..Default::default()
    };

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            // The window's root view is a `Root` wrapping the view, which
            // renders dialogs, sheets and notifications above it.
            gpui_kit::open_window(options, cx, |_, cx| {
                cx.new(|_| SetupWizard {
                    media_paths: Vec::new(),
                    input_state: None,
                    _subscription: None,
                })
            })
            .detach_and_log_err(cx);
        });
}

pub fn run() {
    let options = WindowOptions {
        // icon only works on linux, for windows you need build.rs and some random shit lol.
        titlebar: Some(TitlebarOptions {
            title: Some("Reef Media Manager".into()),
            ..Default::default()
        }),
        ..Default::default()
    };

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            // The window's root view is a `Root` wrapping the view, which
            // renders dialogs, sheets and notifications above it.
            gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Application { count: 0 }))
                .detach_and_log_err(cx);
        });
}

fn main() {
    // Maybe instead of building downwards, I should build upwards. Next time I work on this I need to actually just do this starting with directory processing.
    let rmm: MediaManager = MediaManager::new();
    let _ = rmm.initialize(); // Begins the scraping process.
    setup();
}
