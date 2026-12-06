//! Section 03: Pills, Callouts/Toasts, and ActionMenu preview.

use gpui_kit::{
    IntoElement, ParentElement, Styled,
    assets::IconName,
    component::{
        Size, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        notification::Notification,
        v_flex,
    },
    div, px,
};

use crate::{
    components::{
        action_menu::ActionMenu,
        button::{WiwitoolButton, WiwitoolButtonVariant},
        callout::{Callout, CalloutKind},
        pill::{Pill, PillVariant},
        section_card::SectionCard,
    },
    theme::WiwitoolTheme,
};

/// Renders Section 03 (Pills, Toasts & ActionMenu).
pub fn render(theme: &WiwitoolTheme) -> impl IntoElement {
    SectionCard::new(
        "03 · Pills, Toasts & Action Menu",
        "Ratio/format badges (Pill), globally themed Notification toasts, \
         Callout banners, and ActionMenu",
    )
    .child(
        v_flex()
            .gap_5()
            .child(render_pills_row(theme))
            .child(render_toast_triggers(theme))
            .child(
                h_flex()
                    .gap_6()
                    .items_start()
                    .child(render_static_callouts(theme))
                    .child(render_menu_preview(theme)),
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
                .child(Pill::new("1x1").variant(PillVariant::Active))
                .child(Pill::new("2x2").variant(PillVariant::Inactive))
                .child(Pill::new("4x3").variant(PillVariant::Inactive))
                .child(Pill::new("PNG").variant(PillVariant::Light))
                .child(Pill::new("JPEG").variant(PillVariant::Light))
                .child(Pill::new("MP3").variant(PillVariant::Dark))
                .child(Pill::new("FLAC").variant(PillVariant::Dark)),
        )
}

fn render_toast_triggers(theme: &WiwitoolTheme) -> impl IntoElement {
    use gpui_kit::component::Sizable as _;

    v_flex()
        .gap_2()
        .child(sub_label(
            theme,
            "TOAST TRIGGERS (BOTTOM-RIGHT NOTIFICATIONS)",
        ))
        .child(
            h_flex()
                .gap_3()
                .child(
                    WiwitoolButton::new("toast-info-btn")
                        .variant(WiwitoolButtonVariant::Secondary)
                        .size(Size::Small)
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
                    WiwitoolButton::new("toast-err-btn")
                        .variant(WiwitoolButtonVariant::Destructive)
                        .size(Size::Small)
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

fn render_static_callouts(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .w(px(280.0))
        .child(sub_label(theme, "CALLOUT VARIANTS"))
        .child(
            Callout::new("Info: 3 paintings queued for export")
                .kind(CalloutKind::Info),
        )
        .child(
            Callout::new("Warning: Stereo disc won't attenuate")
                .kind(CalloutKind::Warning),
        )
        .child(
            Callout::new("Error: Invalid namespace character")
                .kind(CalloutKind::Error),
        )
}

fn render_menu_preview(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(sub_label(theme, "ACTION MENU (BUTTONLISTOPTIONS)"))
        .child(
            ActionMenu::new()
                .item("Select", IconName::Check, false, false, None)
                .section("PAINTING OPTIONS")
                .item("Duplicate", IconName::Copy, true, false, None)
                .item("Delete", IconName::Trash, false, true, None),
        )
}

fn sub_label(theme: &WiwitoolTheme, text: &'static str) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(theme.text_secondary)
        .child(text)
}
