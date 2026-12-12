use gpui::{prelude::*, *};
use gpui_platform::application;

mod ui;
use ui::ui_primitives::*;

struct Application {
    count: usize,
    background_color: Rgba,
    border_color: Rgba,
}
impl Render for Application {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button1: TextButton = TextButton::new(
            "inc",
            "Increment",
            rgb(0x2563eb),
            rgb(0xffffff),
            rgb(0x1d4ed8),
            rgb(0x1e40af),
        )
        .px_10()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .on_click(cx.listener(|this, _e, _w, cx| {
            this.count += 1;
            cx.notify();
        }))
        .on_mouse_down_left(cx.listener(|_this, _e, _w, cx| {
            println!("HELLO!");
            cx.notify();
        }))
        .on_mouse_up_left(cx.listener(|_this, _e, _w, cx| {
            println!("BYE!");
            cx.notify();
        }));

        let label1 = TextLabel::new(
            "noop",
            self.count.to_string(),
            rgba(0x2563eb00),
            rgba(0x000000ff),
            rgba(0x1d4ed800),
            rgba(0x1e40af00),
        );

        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .bg(self.background_color)
            .border_1()
            .border_color(self.border_color)
            .flex()
            .gap_2()
            .child(button1)
            .child(label1)
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| Application {
                        count: 0,
                        background_color: rgb(0xffffff),
                        border_color: rgb(0xffffff),
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
