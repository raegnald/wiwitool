//! Two-column collapsible shell and custom titlebar for Wiwitool.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, BoxShadow, Hsla, Image, ImageFormat, InteractiveElement,
    IntoElement, ParentElement, StatefulInteractiveElement as _, Styled,
    Window,
    assets::IconName,
    base::spring,
    component::{
        ActiveTheme as _, Icon, Sizable as _, TitleBar,
        button::{Button, ButtonVariants as _},
        collapsible::Collapsible,
        h_flex,
        scroll::ScrollableElement as _,
        v_flex,
    },
    div, hsla, img, point,
    prelude::FluentBuilder as _,
    px,
};

use crate::theme::WiwitoolTheme;

const LOGO_PNG: &[u8] = include_bytes!("../assets/wiwi-icon-128.png");

/// Navigation filter for the component showcase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShowcaseSection {
    #[default]
    All,
    Buttons,
    Inputs,
    Feedback,
    Containers,
    Domain,
}

impl ShowcaseSection {
    /// All sections in sidebar display order.
    pub fn all() -> &'static [Self] {
        &[
            Self::All,
            Self::Buttons,
            Self::Inputs,
            Self::Feedback,
            Self::Containers,
            Self::Domain,
        ]
    }

    /// Display label for the sidebar navigation item.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All Components",
            Self::Buttons => "01 · Buttons & Icons",
            Self::Inputs => "02 · Inputs & Sliders",
            Self::Feedback => "03 · Pills, Toasts & Menus",
            Self::Containers => "04 · DropZone, Cards & Modals",
            Self::Domain => "05 · Wiwitool Domain",
        }
    }
}

/// Renders the custom titlebar over the `#FFFF80` (or themed) canvas.
pub fn render_titlebar(
    theme: &WiwitoolTheme,
    sidebar_open: bool,
    on_toggle_sidebar: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_theme: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let canvas_bg = theme.canvas_bg;
    let text_primary = theme.text_primary;
    let theme_label = theme.id.label();

    TitleBar::new().bg(canvas_bg).border_0().child(
        h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .pr_2()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .when(!sidebar_open, |this| {
                        this.child(
                            Button::new("expand-sidebar-btn")
                                .ghost()
                                .xsmall()
                                .icon(IconName::PanelLeftOpen)
                                .on_click(move |_, window, cx| {
                                    on_toggle_sidebar(window, cx);
                                }),
                        )
                    })
                    .child(render_mini_app_icon())
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(text_primary)
                            .child("Wiwitool — Component Showcase"),
                    ),
            )
            .child(
                h_flex().gap_2().items_center().child(
                    Button::new("theme-switch-btn")
                        .secondary()
                        .xsmall()
                        .label(theme_label)
                        .on_click(move |_, window, cx| {
                            on_toggle_theme(window, cx);
                        }),
                ),
            ),
    )
}

/// State passed into the two-column shell.
pub struct ShellProps {
    pub sidebar_open: bool,
    pub active_section: ShowcaseSection,
    pub tree_expanded: [bool; 4],
}

/// Callbacks wired from `WiwitoolApp` into the shell.
pub struct ShellCallbacks<F1, F2, F3> {
    pub on_toggle_sidebar: F1,
    pub on_select_section: F2,
    pub on_toggle_tree_group: F3,
}

/// Renders the two-column floating card layout with animated sidebar fold.
pub fn render_shell<F1, F2, F3>(
    theme: &WiwitoolTheme,
    props: ShellProps,
    callbacks: ShellCallbacks<F1, F2, F3>,
    main_content: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement
where
    F1: Fn(&mut Window, &mut App) + 'static,
    F2: Fn(ShowcaseSection, &mut Window, &mut App) + Clone + 'static,
    F3: Fn(usize, &mut Window, &mut App) + Clone + 'static,
{
    let shadow = panel_shadow();
    let target = if props.sidebar_open { 1.0 } else { 0.0 };
    let progress = spring(
        "sidebar-fold",
        target,
        cx.theme().motion_tokens().spring_control,
        window,
        cx,
    )
    .clamp(0.0, 1.0);

    h_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .gap(px(16.0 * progress))
        .px(px(16.0))
        .pb(px(16.0))
        .pt(px(4.0))
        .when(progress > 0.005, |this| {
            this.child(render_sidebar(
                theme,
                &props,
                progress,
                shadow.clone(),
                callbacks,
            ))
        })
        .child(
            div()
                .flex_1()
                .h_full()
                .min_w_0()
                .min_h_0()
                .bg(theme.main_bg)
                .border_1()
                .border_color(theme.panel_border)
                .rounded(theme.panel_radius)
                .shadow(vec![shadow])
                .overflow_hidden()
                .child(main_content),
        )
}

fn render_sidebar<F1, F2, F3>(
    theme: &WiwitoolTheme,
    props: &ShellProps,
    progress: f32,
    shadow: BoxShadow,
    callbacks: ShellCallbacks<F1, F2, F3>,
) -> impl IntoElement
where
    F1: Fn(&mut Window, &mut App) + 'static,
    F2: Fn(ShowcaseSection, &mut Window, &mut App) + Clone + 'static,
    F3: Fn(usize, &mut Window, &mut App) + Clone + 'static,
{
    let on_toggle_sidebar = callbacks.on_toggle_sidebar;
    let on_select_section = callbacks.on_select_section;
    let on_toggle_tree_group = callbacks.on_toggle_tree_group;
    let active_section = props.active_section;
    let tree_expanded = props.tree_expanded;

    div()
        .w(px(268.0 * progress))
        .h_full()
        .flex_shrink_0()
        .overflow_hidden()
        .opacity(progress)
        .child(
            v_flex()
                .w(px(268.0))
                .h_full()
                .bg(theme.sidebar_bg)
                .border_1()
                .border_color(theme.panel_border)
                .rounded(theme.panel_radius)
                .shadow(vec![shadow])
                .py(px(14.0))
                .gap(px(10.0))
                .child(sidebar_top_content(
                    theme,
                    active_section,
                    on_toggle_sidebar,
                    on_select_section,
                ))
                .child(render_project_tree_preview(
                    theme,
                    tree_expanded,
                    on_toggle_tree_group,
                ))
                .child(div().px(px(14.0)).child(sidebar_footer(theme))),
        )
}

fn sidebar_top_content<F1, F2>(
    theme: &WiwitoolTheme,
    active_section: ShowcaseSection,
    on_toggle_sidebar: F1,
    on_select_section: F2,
) -> impl IntoElement
where
    F1: Fn(&mut Window, &mut App) + 'static,
    F2: Fn(ShowcaseSection, &mut Window, &mut App) + Clone + 'static,
{
    v_flex()
        .w_full()
        .px(px(14.0))
        .gap(px(14.0))
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    Button::new("collapse-sidebar-btn")
                        .secondary()
                        .small()
                        .icon(IconName::PanelLeftClose)
                        .on_click(move |_, window, cx| {
                            on_toggle_sidebar(window, cx);
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted)
                        .child("SHOWCASE"),
                ),
        )
        .child(render_section_nav(theme, active_section, on_select_section))
        .child(div().h(px(1.0)).w_full().bg(theme.border_subtle))
        .child(
            div()
                .px(px(6.0))
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.text_muted)
                .child("PROJECT TREE"),
        )
}

fn sidebar_footer(theme: &WiwitoolTheme) -> impl IntoElement {
    div()
        .px(px(10.0))
        .py(px(8.0))
        .rounded(theme.control_radius)
        .bg(theme.surface_subtle)
        .border_1()
        .border_color(theme.border_subtle)
        .text_xs()
        .text_color(theme.text_secondary)
        .child("Theme & layout ready for engine integration.")
}

fn render_section_nav(
    theme: &WiwitoolTheme,
    active_section: ShowcaseSection,
    on_select_section: impl Fn(ShowcaseSection, &mut Window, &mut App)
    + Clone
    + 'static,
) -> impl IntoElement {
    v_flex().gap(px(4.0)).children(
        ShowcaseSection::all().iter().copied().enumerate().map(
            |(idx, section)| {
                let is_active = section == active_section;
                let on_select = on_select_section.clone();
                let bg = if is_active {
                    theme.accent_select
                } else {
                    Hsla::transparent_black()
                };
                let border = if is_active {
                    theme.accent_primary
                } else {
                    Hsla::transparent_black()
                };
                let text_color = if is_active {
                    theme.text_primary
                } else {
                    theme.text_secondary
                };

                div()
                    .id(("nav-section", idx))
                    .w_full()
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(theme.control_radius)
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(if is_active {
                        gpui_kit::FontWeight::SEMIBOLD
                    } else {
                        gpui_kit::FontWeight::MEDIUM
                    })
                    .text_color(text_color)
                    .on_click(move |_, window, cx| {
                        on_select(section, window, cx);
                    })
                    .child(section.label())
            },
        ),
    )
}

const TREE_GROUPS: [(&str, &[(&str, bool)]); 4] = [
    (
        "Paintings",
        &[
            ("R2 - beach", true),
            ("R2 - eating", false),
            ("R2 - baby KFD", false),
        ],
    ),
    (
        "Discs",
        &[("cat_remix.ogg", false), ("mellohi_v2.ogg", false)],
    ),
    ("Canvases", &[("Default 1x1", false)]),
    ("Misc", &[("Invisible Item Frames", false)]),
];

fn render_project_tree_preview(
    theme: &WiwitoolTheme,
    tree_expanded: [bool; 4],
    on_toggle_group: impl Fn(usize, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    v_flex()
        .id("project-tree-scroll")
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_y_scrollbar()
        .px(px(14.0))
        .gap(px(4.0))
        .children(TREE_GROUPS.iter().enumerate().map(|(idx, (name, items))| {
            let is_open = tree_expanded[idx];
            let toggle = on_toggle_group.clone();
            render_tree_group(theme, idx, name, items, is_open, toggle)
        }))
}

fn render_tree_group(
    theme: &WiwitoolTheme,
    idx: usize,
    name: &'static str,
    items: &[(&'static str, bool)],
    is_open: bool,
    on_toggle: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let chevron = if is_open {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };
    let text_color = if is_open {
        theme.text_primary
    } else {
        theme.text_secondary
    };

    Collapsible::new()
        .w_full()
        .motion_id(("tree-group-motion", idx))
        .open(is_open)
        .child(
            h_flex()
                .id(("tree-group-toggle", idx))
                .w_full()
                .gap(px(8.0))
                .px(px(6.0))
                .py(px(5.0))
                .rounded(theme.control_radius)
                .cursor_pointer()
                .items_center()
                .on_click(move |_, window, cx| {
                    on_toggle(idx, window, cx);
                })
                .child(
                    Icon::new(chevron).small().text_color(theme.text_secondary),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(text_color)
                        .child(name),
                ),
        )
        .content(
            v_flex().w_full().pl(px(20.0)).gap(px(3.0)).children(
                items.iter().map(|(label, selected)| {
                    tree_leaf(theme, label, *selected)
                }),
            ),
        )
}

fn tree_leaf(
    theme: &WiwitoolTheme,
    label: &'static str,
    selected: bool,
) -> impl IntoElement {
    let bg = if selected {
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
        .child(div().text_xs().text_color(theme.text_primary).child(label))
}

fn render_mini_app_icon() -> impl IntoElement {
    let image =
        Arc::new(Image::from_bytes(ImageFormat::Png, LOGO_PNG.to_vec()));

    img(image).size(px(20.0)).rounded(px(4.0))
}

fn panel_shadow() -> BoxShadow {
    BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0.08),
        offset: point(px(0.0), px(4.0)),
        blur_radius: px(10.0),
        spread_radius: px(0.0),
        inset: false,
    }
}
