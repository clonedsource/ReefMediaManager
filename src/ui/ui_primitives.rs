use gpui::{prelude::*, *};
use std::rc::Rc;
// Frame Structure todo!()

// TextButton Structure
#[derive(IntoElement)]
pub struct TextButton {
    base: Div,
    id: ElementId,
    text: SharedString, // Basically just a fancy Arc<String> lol.
    background_color: Rgba,
    text_color: Rgba,
    hover_color: Rgba,
    active_color: Rgba,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    on_hover: Option<Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
    on_mouse_down_left: Option<Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>>,
    on_mouse_up_left: Option<Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App) + 'static>>,
    on_mouse_down_right: Option<Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>>,
    on_mouse_up_right: Option<Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App) + 'static>>,
    on_mouse_down_middle: Option<Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>>,
    on_mouse_up_middle: Option<Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App) + 'static>>,
    on_scroll: Option<Rc<dyn Fn(&ScrollEvent, &mut Window, &mut App) + 'static>>,
    // Add hover
}
#[allow(dead_code)]
impl TextButton {
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        background_color: Rgba,
        text_color: Rgba,
        hover_color: Rgba,
        active_color: Rgba,
    ) -> Self {
        Self {
            base: div(),
            id: id.into(),
            text: text.into(),
            background_color: background_color,
            text_color: text_color,
            hover_color: hover_color,
            active_color: active_color,
            on_click: None,
            on_hover: None,
            on_mouse_down_left: None,
            on_mouse_up_left: None,
            on_mouse_down_right: None,
            on_mouse_up_right: None,
            on_mouse_down_middle: None,
            on_mouse_up_middle: None,
            on_scroll: None,
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(handler));
        self
    }
    pub fn on_mouse_down_left(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down_left = Some(Rc::new(handler));
        self
    }
    pub fn on_mouse_up_left(
        mut self,
        handler: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_up_left = Some(Rc::new(handler));
        self
    }
    pub fn on_mouse_down_middle(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down_middle = Some(Rc::new(handler));
        self
    }
    pub fn on_mouse_up_middle(
        mut self,
        handler: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_up_middle = Some(Rc::new(handler));
        self
    }
    pub fn on_mouse_down_right(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down_right = Some(Rc::new(handler));
        self
    }
    pub fn on_mouse_up_right(
        mut self,
        handler: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_up_right = Some(Rc::new(handler));
        self
    }
    pub fn on_scroll(
        mut self,
        handler: impl Fn(&ScrollEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(handler));
        self
    }
}

impl Styled for TextButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for TextButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.base
            .id(self.id)
            .bg(self.background_color)
            .text_color(self.text_color)
            .hover(|s| s.bg(self.hover_color))
            .active(|s| s.bg(self.active_color))
            .child(self.text)
            // Holy event handling.
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
            .when_some(self.on_hover, |this, handler| {
                this.on_hover(move |event, window, cx| handler(event, window, cx))
            })
            .when_some(self.on_mouse_down_left, |this, handler| {
                this.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    handler(event, window, cx)
                })
            })
            .when_some(self.on_mouse_up_left, |this, handler| {
                this.on_mouse_up(MouseButton::Left, move |event, window, cx| {
                    handler(event, window, cx)
                })
            })
            .when_some(self.on_mouse_down_middle, |this, handler| {
                this.on_mouse_down(MouseButton::Middle, move |event, window, cx| {
                    handler(event, window, cx)
                })
            })
            .when_some(self.on_mouse_up_middle, |this, handler| {
                this.on_mouse_up(MouseButton::Middle, move |event, window, cx| {
                    handler(event, window, cx)
                })
            })
            .when_some(self.on_mouse_down_right, |this, handler| {
                this.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                    handler(event, window, cx)
                })
            })
            .when_some(self.on_mouse_up_right, |this, handler| {
                this.on_mouse_up(MouseButton::Right, move |event, window, cx| {
                    handler(event, window, cx)
                })
            })
            .when_some(self.on_scroll, |this, handler| {
                this.on_scroll(move |event, window, cx| handler(event, window, cx))
            })
    }
}

// TextLabel Structure
#[derive(IntoElement)]
pub struct TextLabel {
    base: Div,
    id: ElementId,
    text: SharedString, // Basically just a fancy Arc<String> lol.
    background_color: Rgba,
    text_color: Rgba,
    hover_color: Rgba,
    active_color: Rgba,
    on_hover: Option<Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
    on_scroll: Option<Rc<dyn Fn(&ScrollEvent, &mut Window, &mut App) + 'static>>,
    // Add hover
}
#[allow(dead_code)]
impl TextLabel {
    pub fn new(
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        background_color: Rgba,
        text_color: Rgba,
        hover_color: Rgba,
        active_color: Rgba,
    ) -> Self {
        Self {
            base: div(),
            id: id.into(),
            text: text.into(),
            background_color: background_color,
            text_color: text_color,
            hover_color: hover_color,
            active_color: active_color,
            on_hover: None,
            on_scroll: None,
        }
    }
    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(handler));
        self
    }
    pub fn on_scroll(
        mut self,
        handler: impl Fn(&ScrollEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(handler));
        self
    }
}

impl Styled for TextLabel {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for TextLabel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.base
            .id(self.id)
            .bg(self.background_color)
            .text_color(self.text_color)
            .hover(|s| s.bg(self.hover_color))
            .active(|s| s.bg(self.active_color))
            .child(self.text)
            // Holy event handling.
            .when_some(self.on_hover, |this, handler| {
                this.on_hover(move |event, window, cx| handler(event, window, cx))
            })
            .when_some(self.on_scroll, |this, handler| {
                this.on_scroll(move |event, window, cx| handler(event, window, cx))
            })
    }
}
