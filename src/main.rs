use gpui::{prelude::*, *};
use gpui_platform::application;
use std::rc::Rc;

// TextButton Structure
#[derive(IntoElement)]
struct TextButton {
    id: ElementId,
    text: SharedString, // Basically just a fancy Arc<String> lol.
    background_color: Rgba,
    text_color: Rgba,
    hover_color: Rgba,
    active_color: Rgba,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}
impl TextButton {
    fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        background_color: Rgba,
        text_color: Rgba,
        hover_color: Rgba,
        active_color: Rgba,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            background_color: background_color,
            text_color: text_color,
            hover_color: hover_color,
            active_color: active_color,
            on_click: None,
        }
    }

    fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}
/*
 * bg: rgb(0x2563eb)
 * text_color: rgb(0xffffff)
 * hover: rgb(0x1d4ed8)
 * active: (rgb(0x1e40af)
 */
impl RenderOnce for TextButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .px_4()
            .py_2()
            .rounded_md()
            .bg(self.background_color)
            .text_color(self.text_color)
            .cursor_pointer()
            .hover(|s| s.bg(self.hover_color))
            .active(|s| s.bg(self.active_color))
            .child(self.text)
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}

struct Application {
    count: usize,
    children: Vec<AnyElement>,
    background_color: Rgba,
    border_color: Rgba,
}
/*
 * bg: rgb(0x505050)
 * border_color: rgb(0x0000ff)
 */
impl Render for Application {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(
                TextButton::new(
                    "inc",
                    "Increment",
                    rgb(0x2563eb),
                    rgb(0xffffff),
                    rgb(0x1d4ed8),
                    rgb(0x1e40af),
                )
                .on_click(cx.listener(|this, _e, _w, cx| {
                    this.count += 1;
                    cx.notify();
                })),
            )
            .child(TextButton::new(
                "noop",
                "Does nothing",
                rgb(0x2563eb),
                rgb(0xffffff),
                rgb(0x1d4ed8),
                rgb(0x1e40af),
            ))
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
                        children: Vec::new(),
                        background_color: rgb(0x505050),
                        border_color: rgb(0x0000ff),
                    })
                },
            )
            .detach_and_log_err(cx);
            let button1: TextButton = TextButton::new(
                "inc",
                "Increment",
                rgb(0x2563eb),
                rgb(0xffffff),
                rgb(0x1d4ed8),
                rgb(0x1e40af),
            );
            button1.on_click(cx.listener(|this, _e, _w, cx| {
                this.count += 1;
                cx.notify();
            }));

            cx.activate(true);
        });
}
