//! Section 03: Pills, notification toasts, and dropdown menu preview.

use gpui_kit::{
    IntoElement, ParentElement, Styled,
    assets::IconName,
    component::{
        Icon, Sizable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        notification::Notification,
        v_flex,
    },
    div, px,
};

use crate::theme::WiwitoolTheme;

use super::section_card;

/// Renders Section 03 (Pills, Toasts & Dropdown Menu).
pub fn render(theme: &WiwitoolTheme) -> impl IntoElement {
    section_card(
        theme,
        "03 · Pills, Toasts & Dropdown Menu",
        "Ratio/format badges (.pill), notification toasts (Info / Warning / Error), \
         and ButtonListOptions dropdown menu",
        v_flex()
            .gap_5()
            .child(render_pills_row(theme))
            .child(render_toast_triggers(theme))
            .child(
                h_flex()
                    .gap_6()
                    .items_start()
                    .child(render_static_toasts(theme))
                    .child(render_dropdown_preview(theme)),
            ),
    )
}

fn render_pills_row(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(sub_label(theme, "RATIO & FORMAT PILLS"))
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .child(pill(theme, "1x1", PillKind::Active))
                .child(pill(theme, "2x2", PillKind::Inactive))
                .child(pill(theme, "4x3", PillKind::Inactive))
                .child(pill(theme, "PNG", PillKind::Light))
                .child(pill(theme, "JPEG", PillKind::Light))
                .child(pill(theme, "MP3", PillKind::Dark))
                .child(pill(theme, "FLAC", PillKind::Dark)),
        )
}

fn render_toast_triggers(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(sub_label(theme, "TOAST TRIGGERS (LIVE NOTIFICATIONS)"))
        .child(
            h_flex()
                .gap_3()
                .child(
                    Button::new("toast-info-btn")
                        .secondary()
                        .small()
                        .label("Push Info Toast")
                        .on_click(|_, window, cx| {
                            window.push_notification(
                                Notification::info("Pack preview updated."),
                                cx,
                            );
                        }),
                )
                .child(
                    Button::new("toast-warn-btn")
                        .warning()
                        .small()
                        .label("Push Warning Toast")
                        .on_click(|_, window, cx| {
                            window.push_notification(
                                Notification::warning(
                                    "Audio track exceeds 4 minutes.",
                                ),
                                cx,
                            );
                        }),
                )
                .child(
                    Button::new("toast-err-btn")
                        .danger()
                        .small()
                        .label("Push Error Toast")
                        .on_click(|_, window, cx| {
                            window.push_notification(
                                Notification::error("Unsupported file format."),
                                cx,
                            );
                        }),
                ),
        )
}

#[derive(Clone, Copy)]
enum PillKind {
    Active,
    Inactive,
    Light,
    Dark,
}

fn pill(
    theme: &WiwitoolTheme,
    text: &'static str,
    kind: PillKind,
) -> impl IntoElement {
    let (bg, border, fg) = match kind {
        PillKind::Active => {
            (theme.accent_select, theme.accent_primary, theme.accent_deep)
        }
        PillKind::Inactive => {
            (theme.control_bg, theme.border_default, theme.text_secondary)
        }
        PillKind::Light => (
            theme.surface_subtle,
            theme.border_subtle,
            theme.text_primary,
        ),
        PillKind::Dark => {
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
        .child(text)
}

fn render_static_toasts(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .w(px(280.0))
        .child(sub_label(theme, "TOAST VARIANTS"))
        .child(toast_card(
            theme.info_bg,
            theme.accent_primary,
            theme.text_primary,
            "Info: 3 paintings queued for export",
        ))
        .child(toast_card(
            theme.warning_bg,
            theme.warning_solid,
            theme.text_primary,
            "Warning: Stereo disc won't attenuate",
        ))
        .child(toast_card(
            theme.danger_bg,
            theme.danger_solid,
            theme.danger_text,
            "Error: Invalid namespace character",
        ))
}

fn toast_card(
    bg: gpui_kit::Hsla,
    border: gpui_kit::Hsla,
    fg: gpui_kit::Hsla,
    message: &'static str,
) -> impl IntoElement {
    div()
        .w_full()
        .px(px(12.0))
        .py(px(9.0))
        .rounded(px(8.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(fg)
        .child(message)
}

fn render_dropdown_preview(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(sub_label(theme, "DROPDOWN MENU (BUTTONLISTOPTIONS)"))
        .child(
            v_flex()
                .w(px(210.0))
                .p(px(4.0))
                .gap(px(2.0))
                .rounded(px(8.0))
                .bg(theme.main_bg)
                .border_1()
                .border_color(theme.border_default)
                .child(menu_row(
                    theme.main_bg,
                    theme.text_primary,
                    "Select",
                    IconName::Check,
                ))
                .child(
                    div()
                        .px(px(10.0))
                        .pt(px(6.0))
                        .pb(px(3.0))
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted)
                        .child("PAINTING OPTIONS"),
                )
                .child(menu_row(
                    theme.accent_select,
                    theme.accent_primary,
                    "Duplicate",
                    IconName::Copy,
                ))
                .child(menu_row(
                    theme.main_bg,
                    theme.danger_solid,
                    "Delete",
                    IconName::Trash,
                )),
        )
}

fn menu_row(
    bg: gpui_kit::Hsla,
    fg: gpui_kit::Hsla,
    label: &'static str,
    icon: IconName,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(6.0))
        .bg(bg)
        .items_center()
        .justify_between()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(fg)
        .child(label)
        .child(Icon::new(icon).small().text_color(fg))
}

fn sub_label(theme: &WiwitoolTheme, text: &'static str) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(theme.text_secondary)
        .child(text)
}
