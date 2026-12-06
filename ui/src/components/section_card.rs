//! Reusable section card container with title and subtitle header.

use gpui_kit::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window, component::v_flex, div, px,
};

use crate::theme::WiwitoolTheme;

/// Card container grouping related controls under a heading and description.
#[derive(IntoElement)]
pub struct SectionCard {
    title: SharedString,
    description: SharedString,
    children: Vec<AnyElement>,
}

impl SectionCard {
    /// Creates a new section card with `title` and `description`.
    pub fn new(
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for SectionCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SectionCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();

        v_flex()
            .w_full()
            .p(px(24.0))
            .gap(px(16.0))
            .rounded(px(16.0))
            .bg(theme.main_bg)
            .border_1()
            .border_color(theme.border_subtle)
            .child(
                v_flex()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(self.title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_secondary)
                            .child(self.description),
                    ),
            )
            .children(self.children)
    }
}
