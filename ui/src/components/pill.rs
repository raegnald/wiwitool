//! Uppercase pill badge component for ratios and supported file formats.

use gpui_kit::{
    App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px,
};

use crate::theme::WiwitoolTheme;

/// Visual style for a [`Pill`] badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PillVariant {
    Active,
    #[default]
    Inactive,
    Light,
    Dark,
}

/// Compact rounded badge used for painting ratios and file extensions.
#[derive(IntoElement)]
pub struct Pill {
    label: SharedString,
    variant: PillVariant,
}

impl Pill {
    /// Creates a new pill badge with `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: PillVariant::Inactive,
        }
    }

    /// Sets the pill visual variant.
    pub fn variant(mut self, variant: PillVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Pill {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let (bg, border, fg) = match self.variant {
            PillVariant::Active => {
                (theme.accent_select, theme.accent_primary, theme.accent_deep)
            }
            PillVariant::Inactive => {
                (theme.control_bg, theme.border_default, theme.text_secondary)
            }
            PillVariant::Light => (
                theme.surface_subtle,
                theme.border_subtle,
                theme.text_primary,
            ),
            PillVariant::Dark => {
                (theme.text_primary, theme.text_primary, theme.main_bg)
            }
        };

        div()
            .px(px(9.0))
            .py(px(3.0))
            .rounded_full()
            .bg(bg)
            .border_1()
            .border_color(border)
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(fg)
            .child(self.label)
    }
}
