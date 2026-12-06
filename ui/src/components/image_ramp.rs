//! Apple Photos-style continuous image-ramp scrubber component.

use std::{cell::Cell, rc::Rc, sync::Arc};

use gpui_kit::{
    Bounds, BoxShadow, Context, EventEmitter, Hsla, Image, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    Pixels, Render, SharedString, StatefulInteractiveElement as _, Styled,
    Window,
    assets::IconName,
    canvas,
    component::{Icon, Sizable as _, h_flex, v_flex},
    div, hsla, img, point, px,
};

use crate::theme::WiwitoolTheme;

/// Events emitted by [`ImageRampState`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImageRampEvent {
    BeginDrag,
    Change(f32),
    EndDrag,
}

/// Configuration for creating an [`ImageRampState`].
pub struct ImageRampConfig {
    pub title: SharedString,
    pub min: f32,
    pub max: f32,
    pub default_value: f32,
    pub format_value: fn(f32) -> String,
}

/// Reactive GPUI entity holding the state of an image ramp scrubber.
pub struct ImageRampState {
    title: SharedString,
    value: f32,
    min: f32,
    max: f32,
    default_value: f32,
    thumbnails: Vec<Option<Arc<Image>>>,
    format_value: fn(f32) -> String,
    hovered: bool,
    dragging: bool,
    track_bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<ImageRampEvent> for ImageRampState {}

impl ImageRampState {
    /// Creates a new image ramp entity initialized to `cfg.default_value`.
    pub fn new(cfg: ImageRampConfig) -> Self {
        Self {
            title: cfg.title,
            value: cfg.default_value.clamp(cfg.min, cfg.max),
            min: cfg.min,
            max: cfg.max,
            default_value: cfg.default_value.clamp(cfg.min, cfg.max),
            thumbnails: Vec::new(),
            format_value: cfg.format_value,
            hovered: false,
            dragging: false,
            track_bounds: Rc::new(Cell::new(Bounds::default())),
        }
    }

    /// Returns the current value.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Sets the value programmatically without emitting events.
    pub fn set_value(&mut self, value: f32, cx: &mut Context<Self>) {
        self.value = value.clamp(self.min, self.max);
        cx.notify();
    }

    /// Replaces the preview strip thumbnails.
    pub fn set_thumbnails(
        &mut self,
        thumbnails: Vec<Option<Arc<Image>>>,
        cx: &mut Context<Self>,
    ) {
        self.thumbnails = thumbnails;
        cx.notify();
    }

    fn ratio(&self) -> f32 {
        let span = self.max - self.min;
        if span.abs() < f32::EPSILON {
            return 0.0;
        }
        ((self.value - self.min) / span).clamp(0.0, 1.0)
    }

    fn update_from_x(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let bounds = self.track_bounds.get();
        let width = f32::from(bounds.size.width);
        if width <= 1.0 {
            return;
        }

        let rel = (f32::from(x - bounds.left()) / width).clamp(0.0, 1.0);
        let next = self.min + rel * (self.max - self.min);
        if (next - self.value).abs() > 1e-4 {
            self.value = next;
            cx.emit(ImageRampEvent::Change(next));
            cx.notify();
        }
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        if (self.value - self.default_value).abs() > 1e-4 {
            cx.emit(ImageRampEvent::BeginDrag);
            self.value = self.default_value;
            cx.emit(ImageRampEvent::Change(self.value));
            cx.emit(ImageRampEvent::EndDrag);
            cx.notify();
        }
    }
}

impl Render for ImageRampState {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>().clone();
        let value_text = (self.format_value)(self.value);
        let is_modified = (self.value - self.default_value).abs() > 1e-3;

        v_flex()
            .w_full()
            .gap(px(8.0))
            .child(render_header(
                &theme,
                self.title.clone(),
                value_text,
                is_modified,
                cx,
            ))
            .child(render_filmstrip(
                &theme,
                &self.thumbnails,
                self.ratio(),
                self.hovered || self.dragging,
                self.track_bounds.clone(),
                cx,
            ))
    }
}

fn render_header(
    theme: &WiwitoolTheme,
    title: SharedString,
    value_text: String,
    is_modified: bool,
    cx: &mut Context<ImageRampState>,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(title),
        )
        .child(
            h_flex()
                .gap(px(6.0))
                .items_center()
                .child(reset_button(theme, is_modified, cx))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded_full()
                        .bg(theme.surface_subtle)
                        .border_1()
                        .border_color(theme.border_default)
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .child(value_text),
                ),
        )
}

fn reset_button(
    theme: &WiwitoolTheme,
    visible: bool,
    cx: &mut Context<ImageRampState>,
) -> impl IntoElement {
    let color = if visible {
        theme.text_secondary
    } else {
        Hsla::transparent_black()
    };

    div()
        .id(("reset", cx.entity_id()))
        .p(px(3.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| this.reset(cx)))
        .child(Icon::new(IconName::Undo).small().text_color(color))
}

fn render_filmstrip(
    theme: &WiwitoolTheme,
    thumbnails: &[Option<Arc<Image>>],
    ratio: f32,
    active: bool,
    bounds_cell: Rc<Cell<Bounds<Pixels>>>,
    cx: &mut Context<ImageRampState>,
) -> impl IntoElement {
    let track_width = f32::from(bounds_cell.get().size.width);

    div()
        .id(("filmstrip", cx.entity_id()))
        .relative()
        .w_full()
        .h(px(46.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(theme.border_default)
        .overflow_hidden()
        .cursor_ew_resize()
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            this.hovered = *hovered;
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                this.dragging = true;
                cx.emit(ImageRampEvent::BeginDrag);
                this.update_from_x(ev.position.x, cx);
            }),
        )
        .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
            if this.dragging {
                this.update_from_x(ev.position.x, cx);
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                if this.dragging {
                    this.dragging = false;
                    cx.emit(ImageRampEvent::EndDrag);
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                if this.dragging {
                    this.dragging = false;
                    cx.emit(ImageRampEvent::EndDrag);
                }
            }),
        )
        .child(filmstrip_tiles(thumbnails))
        .child(scrubber_bar(theme, ratio, active, track_width))
        .child(
            canvas(
                move |bounds, _, _| bounds_cell.set(bounds),
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
}

fn filmstrip_tiles(thumbnails: &[Option<Arc<Image>>]) -> impl IntoElement {
    let len = thumbnails.len();

    h_flex()
        .size_full()
        .children(thumbnails.iter().enumerate().map(|(idx, thumb)| {
            let mut slot = div().flex_1().h_full().overflow_hidden();
            if idx == 0 {
                slot = slot.rounded_l(px(7.0));
            }
            if idx + 1 == len {
                slot = slot.rounded_r(px(7.0));
            }
            if let Some(image) = thumb {
                let mut im = img(image.clone()).size_full();
                if idx == 0 {
                    im = im.rounded_l(px(7.0));
                }
                if idx + 1 == len {
                    im = im.rounded_r(px(7.0));
                }
                slot = slot.child(im);
            }
            slot
        }))
}

fn scrubber_bar(
    theme: &WiwitoolTheme,
    ratio: f32,
    active: bool,
    track_width: f32,
) -> impl IntoElement {
    let scrubber_shadow = BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0.45),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(4.0),
        spread_radius: px(0.0),
        inset: false,
    };
    let border_color = if active {
        theme.accent_primary
    } else {
        hsla(0.0, 0.0, 0.0, 0.78)
    };
    let x_pos = if track_width > 8.0 {
        px(4.0 + ratio * (track_width - 8.0) - 2.0)
    } else {
        px(2.0)
    };

    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(x_pos)
        .w(px(4.0))
        .rounded_full()
        .border_1()
        .border_color(border_color)
        .bg(gpui_kit::rgb(0xFFFFFF))
        .shadow(vec![scrubber_shadow])
}
