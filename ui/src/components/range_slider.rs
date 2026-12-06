//! Apple Photos-style inline filled capsule range slider component.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    Bounds, Context, EventEmitter, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement, Pixels, Render,
    SharedString, StatefulInteractiveElement as _, Styled, Window, canvas,
    component::h_flex, div, prelude::FluentBuilder as _, px,
};

use crate::theme::WiwitoolTheme;

const RULER_TICKS: usize = 31;
const TRACK_INSET: f32 = 6.0;

/// Events emitted by [`RangeSliderState`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RangeSliderEvent {
    BeginDrag,
    Change(f32),
    EndDrag,
}

/// Configuration for creating a [`RangeSliderState`].
pub struct RangeSliderConfig {
    pub id: SharedString,
    pub label: SharedString,
    pub min: f32,
    pub max: f32,
    pub default_value: f32,
    pub step: Option<f32>,
    pub format_value: fn(f32) -> String,
}

/// Reactive GPUI entity holding the state of an inline filled range slider.
pub struct RangeSliderState {
    id: SharedString,
    label: SharedString,
    value: f32,
    min: f32,
    max: f32,
    default_value: f32,
    step: Option<f32>,
    format_value: fn(f32) -> String,
    hovered: bool,
    dragging: bool,
    track_bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<RangeSliderEvent> for RangeSliderState {}

impl RangeSliderState {
    /// Creates a new range slider entity initialized to `cfg.default_value`.
    pub fn new(cfg: RangeSliderConfig) -> Self {
        Self {
            id: cfg.id,
            label: cfg.label,
            value: cfg.default_value.clamp(cfg.min, cfg.max),
            min: cfg.min,
            max: cfg.max,
            default_value: cfg.default_value.clamp(cfg.min, cfg.max),
            step: cfg.step,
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

    /// Resets the slider back to its configured default value.
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        if (self.value - self.default_value).abs() > 1e-4 {
            cx.emit(RangeSliderEvent::BeginDrag);
            self.value = self.default_value;
            cx.emit(RangeSliderEvent::Change(self.value));
            cx.emit(RangeSliderEvent::EndDrag);
            cx.notify();
        }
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
        if width <= 2.0 * TRACK_INSET {
            return;
        }

        let usable = (width - 2.0 * TRACK_INSET).max(1.0);
        let rel = ((f32::from(x - bounds.left()) - TRACK_INSET) / usable)
            .clamp(0.0, 1.0);
        let raw = self.min + rel * (self.max - self.min);
        let snapped = match self.step {
            Some(s) if s > 0.0 => {
                ((raw / s).round() * s).clamp(self.min, self.max)
            }
            _ => raw,
        };

        if (snapped - self.value).abs() > 1e-4 {
            self.value = snapped;
            cx.emit(RangeSliderEvent::Change(snapped));
            cx.notify();
        }
    }
}

impl Render for RangeSliderState {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>().clone();
        let ratio = self.ratio();
        let active = self.hovered || self.dragging;
        let value_text = (self.format_value)(self.value);
        let bounds_cell = self.track_bounds.clone();
        let track_width = f32::from(bounds_cell.get().size.width);

        div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .h(px(34.0))
            .rounded(px(8.0))
            .bg(theme.control_bg)
            .border_1()
            .border_color(theme.border_subtle)
            .overflow_hidden()
            .cursor_ew_resize()
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.hovered = *hovered;
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                    if ev.click_count >= 2 {
                        this.reset(cx);
                        return;
                    }
                    this.dragging = true;
                    cx.emit(RangeSliderEvent::BeginDrag);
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
                        cx.emit(RangeSliderEvent::EndDrag);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.dragging {
                        this.dragging = false;
                        cx.emit(RangeSliderEvent::EndDrag);
                    }
                }),
            )
            .child(slider_fill(&theme, ratio, track_width, active))
            .when(active, |this| {
                this.child(ruler_ticks(&theme)).child(slider_scrubber(
                    &theme,
                    ratio,
                    track_width,
                ))
            })
            .child(slider_labels(&theme, self.label.clone(), value_text))
            .child(bounds_observer(bounds_cell))
    }
}

fn bounds_observer(bounds_cell: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(move |bounds, _, _| bounds_cell.set(bounds), |_, _, _, _| {})
        .absolute()
        .inset_0()
}

fn scale_x(ratio: f32, track_width: f32) -> f32 {
    let usable = (track_width - 2.0 * TRACK_INSET).max(0.0);
    TRACK_INSET + ratio * usable
}

fn slider_fill(
    theme: &WiwitoolTheme,
    ratio: f32,
    track_width: f32,
    active: bool,
) -> impl IntoElement {
    let alpha = if active { 0.32 } else { 0.24 };
    let fill_w = if track_width > 2.0 * TRACK_INSET {
        px(scale_x(ratio, track_width))
    } else {
        px(TRACK_INSET)
    };

    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(fill_w)
        .rounded_l(px(7.0))
        .bg(theme.accent_primary.opacity(alpha))
}

fn ruler_ticks(theme: &WiwitoolTheme) -> impl IntoElement {
    h_flex()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .px(px(TRACK_INSET))
        .items_start()
        .justify_between()
        .children((0..RULER_TICKS).map(|idx| {
            let is_major = idx % 5 == 0;
            let height = if is_major { px(8.0) } else { px(4.0) };
            let color = if is_major {
                theme.text_secondary.opacity(0.75)
            } else {
                theme.text_muted.opacity(0.45)
            };
            div().w(px(1.0)).h(height).bg(color)
        }))
}

fn slider_scrubber(
    theme: &WiwitoolTheme,
    ratio: f32,
    track_width: f32,
) -> impl IntoElement {
    let x_pos = if track_width > 2.0 * TRACK_INSET {
        px(scale_x(ratio, track_width) - 1.5)
    } else {
        px(TRACK_INSET - 1.5)
    };

    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(x_pos)
        .w(px(3.0))
        .rounded_full()
        .bg(theme.accent_primary)
}

fn slider_labels(
    theme: &WiwitoolTheme,
    label: SharedString,
    value_text: String,
) -> impl IntoElement {
    h_flex()
        .relative()
        .size_full()
        .px(px(12.0))
        .pt(px(5.0))
        .items_center()
        .justify_between()
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_color(theme.text_primary)
                .child(label),
        )
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_color(theme.text_secondary)
                .child(value_text),
        )
}
