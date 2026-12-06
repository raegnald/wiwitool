//! Drag-and-drop file import zone component (`DropZone`).

use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window,
    assets::IconName,
    component::{Icon, v_flex},
    div, px,
};

use crate::theme::WiwitoolTheme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Visual state of a [`DropZone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DropZoneState {
    #[default]
    Default,
    Hover,
    Processing,
}

/// Dashed file drop area supporting default, hover, and processing states.
#[derive(IntoElement)]
pub struct DropZone {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    state: DropZoneState,
    on_click: Option<ClickHandler>,
}

impl DropZone {
    /// Creates a new `DropZone` with `id`, `title`, and `subtitle`.
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            state: DropZoneState::Default,
            on_click: None,
        }
    }

    /// Sets the visual state (`Default`, `Hover`, `Processing`).
    pub fn state(mut self, state: DropZoneState) -> Self {
        self.state = state;
        self
    }

    /// Registers a click handler (e.g. to open a file picker).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for DropZone {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let (bg, border, icon) = match self.state {
            DropZoneState::Default => {
                (theme.surface_subtle, theme.border_default, IconName::Upload)
            }
            DropZoneState::Hover => {
                (theme.accent_select, theme.accent_primary, IconName::Upload)
            }
            DropZoneState::Processing => {
                (theme.info_bg, theme.accent_active, IconName::Loader)
            }
        };

        let mut zone = v_flex()
            .id(self.id)
            .flex_1()
            .py(px(22.0))
            .px(px(16.0))
            .gap(px(6.0))
            .items_center()
            .justify_center()
            .rounded(px(12.0))
            .bg(bg)
            .border_2()
            .border_dashed()
            .border_color(border)
            .cursor_pointer()
            .child(Icon::new(icon).size_6().text_color(border))
            .child(
                div()
                    .text_xs()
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
            zone = zone.on_click(move |ev, w, cx| handler(ev, w, cx));
        }

        zone
    }
}
