//! Previous/next item carousel component (`Carousel`).

use gpui_kit::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window,
    assets::IconName,
    component::{Size, h_flex},
    div, px,
};

use crate::theme::WiwitoolTheme;

use super::button::{WiwitoolButton, WiwitoolButtonVariant};

type StepHandler = Box<dyn Fn(isize, &mut Window, &mut App)>;

/// Compact previous/next carousel with an active item label.
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    label: SharedString,
    on_step: Option<StepHandler>,
}

impl Carousel {
    /// Creates a new `Carousel` displaying `label`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on_step: None,
        }
    }

    /// Registers a step callback receiving `-1` (prev) or `+1` (next).
    pub fn on_step(
        mut self,
        handler: impl Fn(isize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_step = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Carousel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let handler = self.on_step.map(std::rc::Rc::new);
        let prev_h = handler.clone();
        let next_h = handler;

        let mut prev_btn = WiwitoolButton::new((self.id.clone(), "prev"))
            .variant(WiwitoolButtonVariant::Secondary)
            .size(Size::Small)
            .icon(IconName::ChevronLeft);
        if let Some(cb) = prev_h {
            prev_btn = prev_btn.on_click(move |_, w, cx| cb(-1, w, cx));
        }

        let mut next_btn = WiwitoolButton::new((self.id, "next"))
            .variant(WiwitoolButtonVariant::Secondary)
            .size(Size::Small)
            .icon(IconName::ChevronRight);
        if let Some(cb) = next_h {
            next_btn = next_btn.on_click(move |_, w, cx| cb(1, w, cx));
        }

        h_flex()
            .gap_2()
            .items_center()
            .child(prev_btn)
            .child(
                div()
                    .px(px(14.0))
                    .py(px(7.0))
                    .rounded(px(8.0))
                    .bg(theme.surface_subtle)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(self.label),
            )
            .child(next_btn)
    }
}
