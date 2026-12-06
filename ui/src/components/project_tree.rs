//! Animated collapsible project tree component (`ProjectTree`).

use std::rc::Rc;

use gpui_kit::{
    App, Hsla, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window,
    assets::IconName,
    component::{Icon, Sizable as _, collapsible::Collapsible, h_flex, v_flex},
    div, px,
};

use crate::theme::WiwitoolTheme;

type ToggleHandler = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// Leaf item inside a [`TreeGroup`].
#[derive(Clone)]
pub struct TreeLeaf {
    pub label: SharedString,
    pub selected: bool,
}

/// Collapsible category inside a [`ProjectTree`].
#[derive(Clone)]
pub struct TreeGroup {
    pub name: SharedString,
    pub expanded: bool,
    pub items: Vec<TreeLeaf>,
}

/// Scrollable project tree with spring-animated collapsible groups.
#[derive(IntoElement)]
pub struct ProjectTree {
    groups: Vec<TreeGroup>,
    on_toggle: Option<ToggleHandler>,
}

impl ProjectTree {
    /// Creates a new `ProjectTree` from `groups`.
    pub fn new(groups: Vec<TreeGroup>) -> Self {
        Self {
            groups,
            on_toggle: None,
        }
    }

    /// Registers a toggle callback receiving the clicked group index.
    pub fn on_toggle(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ProjectTree {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let on_toggle = self.on_toggle.map(Rc::new);

        v_flex().w_full().gap(px(4.0)).children(
            self.groups.into_iter().enumerate().map(|(idx, group)| {
                render_group(theme, idx, group, on_toggle.clone())
            }),
        )
    }
}

fn render_group(
    theme: &WiwitoolTheme,
    idx: usize,
    group: TreeGroup,
    on_toggle: Option<Rc<ToggleHandler>>,
) -> impl IntoElement {
    let chevron = if group.expanded {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };
    let text_color = if group.expanded {
        theme.text_primary
    } else {
        theme.text_secondary
    };

    let mut trigger = h_flex()
        .id(("tree-group-toggle", idx))
        .w_full()
        .gap(px(8.0))
        .px(px(6.0))
        .py(px(5.0))
        .rounded(theme.control_radius)
        .cursor_pointer()
        .items_center()
        .child(Icon::new(chevron).small().text_color(theme.text_secondary))
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_color(text_color)
                .child(group.name),
        );

    if let Some(cb) = on_toggle {
        trigger = trigger.on_click(move |_, w, cx| cb(idx, w, cx));
    }

    Collapsible::new()
        .w_full()
        .motion_id(("tree-group-motion", idx))
        .open(group.expanded)
        .child(trigger)
        .content(v_flex().w_full().pl(px(20.0)).gap(px(3.0)).children(
            group.items.into_iter().map(|leaf| render_leaf(theme, leaf)),
        ))
}

fn render_leaf(theme: &WiwitoolTheme, leaf: TreeLeaf) -> impl IntoElement {
    let bg = if leaf.selected {
        theme.accent_select
    } else {
        Hsla::transparent_black()
    };

    h_flex()
        .w_full()
        .gap(px(8.0))
        .px(px(8.0))
        .py(px(5.0))
        .rounded(theme.control_radius)
        .bg(bg)
        .items_center()
        .child(
            div()
                .size(px(20.0))
                .rounded(px(4.0))
                .bg(theme.accent_primary.opacity(0.2))
                .border_1()
                .border_color(theme.accent_primary.opacity(0.5)),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_primary)
                .child(leaf.label),
        )
}
