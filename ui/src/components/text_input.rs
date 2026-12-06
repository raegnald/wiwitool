//! Labeled text input component (`Wiwinput`) wrapping `gpui_kit::component::input::Input`.

use gpui_kit::{
    App, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window,
    component::{
        input::{Input, InputState},
        v_flex,
    },
    div, px,
};

use crate::theme::WiwitoolTheme;

/// Labeled text input field with optional validation error message.
#[derive(IntoElement)]
pub struct Wiwinput {
    label: SharedString,
    state: Entity<InputState>,
    error: Option<SharedString>,
    width: Option<gpui_kit::Pixels>,
}

impl Wiwinput {
    /// Creates a new `Wiwinput` bound to `state`.
    pub fn new(
        label: impl Into<SharedString>,
        state: &Entity<InputState>,
    ) -> Self {
        Self {
            label: label.into(),
            state: state.clone(),
            error: None,
            width: None,
        }
    }

    /// Displays an optional validation error below the field.
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Sets an explicit width for the field container.
    pub fn width(mut self, width: gpui_kit::Pixels) -> Self {
        self.width = Some(width);
        self
    }
}

impl RenderOnce for Wiwinput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let mut col = v_flex().gap(px(5.0));

        if let Some(w) = self.width {
            col = col.w(w);
        }

        col = col
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_secondary)
                    .child(self.label),
            )
            .child(Input::new(&self.state));

        if let Some(err) = self.error {
            col = col.child(
                div().text_xs().text_color(theme.danger_solid).child(err),
            );
        }

        col
    }
}
