//! Selectable surface card component (`SelectableCard`).

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window,
    component::v_flex, div, px,
};

use crate::theme::WiwitoolTheme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Interactive card with highlighted active selection state.
#[derive(IntoElement)]
pub struct SelectableCard {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl SelectableCard {
    /// Creates a new `SelectableCard` with `id`, `title`, and `subtitle`.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            selected: false,
            on_click: None,
        }
    }

    /// Marks the card as selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Registers a click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for SelectableCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let bg = if self.selected {
            theme.accent_select
        } else {
            theme.surface_subtle
        };
        let border = if self.selected {
            theme.accent_primary
        } else {
            theme.border_subtle
        };

        let mut card = v_flex()
            .id(self.id)
            .flex_1()
            .p(px(14.0))
            .gap(px(4.0))
            .rounded(px(10.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child(self.title),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.text_secondary)
                    .child(self.subtitle),
            );

        if let Some(handler) = self.on_click {
            card = card.on_click(move |ev, w, cx| handler(ev, w, cx));
        }

        card
    }
}
