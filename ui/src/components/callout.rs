//! Callout, instructions box, and inline status alert components.

use gpui_kit::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    component::v_flex, div, px,
};

use crate::theme::WiwitoolTheme;

/// Semantic kind for a [`Callout`] banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalloutKind {
    #[default]
    Info,
    Warning,
    Error,
}

/// Reusable inline status banner or instructions callout.
#[derive(IntoElement)]
pub struct Callout {
    title: Option<SharedString>,
    message: SharedString,
    kind: CalloutKind,
}

impl Callout {
    /// Creates a new callout with `message`.
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            title: None,
            message: message.into(),
            kind: CalloutKind::Info,
        }
    }

    /// Adds an uppercase heading above the callout body.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the semantic kind (`Info`, `Warning`, `Error`).
    pub fn kind(mut self, kind: CalloutKind) -> Self {
        self.kind = kind;
        self
    }
}

impl RenderOnce for Callout {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let (bg, border, title_fg, body_fg) = match self.kind {
            CalloutKind::Info => (
                theme.info_bg,
                theme.accent_primary,
                theme.accent_deep,
                theme.text_primary,
            ),
            CalloutKind::Warning => (
                theme.warning_bg,
                theme.warning_solid,
                theme.warning_solid,
                theme.text_primary,
            ),
            CalloutKind::Error => (
                theme.danger_bg,
                theme.danger_solid,
                theme.danger_solid,
                theme.danger_text,
            ),
        };

        let mut box_el = v_flex()
            .w_full()
            .px(px(12.0))
            .py(px(10.0))
            .gap(px(4.0))
            .rounded(px(8.0))
            .bg(bg)
            .border_1()
            .border_color(border);

        if let Some(title) = self.title {
            box_el = box_el.child(
                div()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(title_fg)
                    .child(title),
            );
        }

        box_el.child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_color(body_fg)
                .child(self.message),
        )
    }
}
