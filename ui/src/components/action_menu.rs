//! Context/dropdown action menu component (`ButtonListOptions` style).

use gpui_kit::{
    App, ClickEvent, Hsla, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window,
    assets::IconName,
    component::{Icon, Sizable as _, h_flex, v_flex},
    div, px,
};

use crate::theme::WiwitoolTheme;

type ActionHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Entry inside an [`ActionMenu`].
pub enum ActionMenuEntry {
    SectionTitle(SharedString),
    Item {
        label: SharedString,
        icon: IconName,
        highlighted: bool,
        destructive: bool,
        on_click: Option<ActionHandler>,
    },
}

/// Reusable popover-style action menu with section headings and icons.
#[derive(IntoElement)]
pub struct ActionMenu {
    entries: Vec<ActionMenuEntry>,
    width: gpui_kit::Pixels,
}

impl ActionMenu {
    /// Creates an empty action menu with default width (`210px`).
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            width: px(210.0),
        }
    }

    /// Appends a section heading.
    pub fn section(mut self, title: impl Into<SharedString>) -> Self {
        self.entries
            .push(ActionMenuEntry::SectionTitle(title.into()));
        self
    }

    /// Appends an action item.
    pub fn item(
        mut self,
        label: impl Into<SharedString>,
        icon: IconName,
        highlighted: bool,
        destructive: bool,
        on_click: Option<ActionHandler>,
    ) -> Self {
        self.entries.push(ActionMenuEntry::Item {
            label: label.into(),
            icon,
            highlighted,
            destructive,
            on_click,
        });
        self
    }
}

impl RenderOnce for ActionMenu {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();

        v_flex()
            .w(self.width)
            .p(px(4.0))
            .gap(px(2.0))
            .rounded(px(8.0))
            .bg(theme.main_bg)
            .border_1()
            .border_color(theme.border_default)
            .children(
                self.entries
                    .into_iter()
                    .enumerate()
                    .map(|(idx, entry)| render_entry(theme, idx, entry)),
            )
    }
}

fn render_entry(
    theme: &WiwitoolTheme,
    idx: usize,
    entry: ActionMenuEntry,
) -> gpui_kit::AnyElement {
    match entry {
        ActionMenuEntry::SectionTitle(title) => div()
            .px(px(10.0))
            .pt(px(6.0))
            .pb(px(3.0))
            .text_xs()
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .text_color(theme.text_muted)
            .child(title)
            .into_any_element(),
        ActionMenuEntry::Item {
            label,
            icon,
            highlighted,
            destructive,
            on_click,
        } => {
            let (bg, fg) = item_colors(theme, highlighted, destructive);
            let mut row = h_flex()
                .id(("action-menu-item", idx))
                .w_full()
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(6.0))
                .bg(bg)
                .items_center()
                .justify_between()
                .cursor_pointer()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_color(fg)
                .child(label)
                .child(Icon::new(icon).small().text_color(fg));

            if let Some(handler) = on_click {
                row = row.on_click(move |ev, w, cx| handler(ev, w, cx));
            }
            row.into_any_element()
        }
    }
}

fn item_colors(
    theme: &WiwitoolTheme,
    highlighted: bool,
    destructive: bool,
) -> (Hsla, Hsla) {
    if destructive {
        (theme.main_bg, theme.danger_solid)
    } else if highlighted {
        (theme.accent_select, theme.accent_primary)
    } else {
        (theme.main_bg, theme.text_primary)
    }
}
