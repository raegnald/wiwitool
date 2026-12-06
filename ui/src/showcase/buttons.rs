//! Section 01: Button variants, sizes, and icon-only buttons.

use gpui_kit::{
    App, IntoElement, ParentElement, Styled,
    assets::IconName,
    component::{
        Disableable as _, Sizable as _,
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
        h_flex, v_flex,
    },
    div, px,
};

use crate::theme::WiwitoolTheme;

use super::section_card;

/// Renders Section 01 (Buttons + Icon-Only Buttons).
pub fn render(theme: &WiwitoolTheme, cx: &App) -> impl IntoElement {
    section_card(
        theme,
        "01 · Button & Icon Button",
        "Primary, Secondary, Transparent, Destructive, Active (hugeBorder), \
         Intense CTA × Small / Medium / Large + Icon-Only (36 / 48 / 64px)",
        v_flex()
            .gap_4()
            .child(render_primary_variants(theme, cx))
            .child(render_semantic_variants())
            .child(render_icon_buttons(theme)),
    )
}

fn render_primary_variants(
    theme: &WiwitoolTheme,
    cx: &App,
) -> impl IntoElement {
    let active_style = ButtonCustomVariant::new(cx)
        .color(theme.accent_select)
        .foreground(theme.text_primary)
        .hover(theme.accent_active.opacity(0.35))
        .active(theme.accent_active.opacity(0.55));

    v_flex()
        .gap_3()
        .child(button_row(
            "Primary",
            Button::new("btn-pri-sm").primary().small().label("Small"),
            Button::new("btn-pri-md").primary().label("Normal"),
            Button::new("btn-pri-lg").primary().large().label("Large"),
        ))
        .child(button_row(
            "Secondary",
            Button::new("btn-sec-sm").secondary().small().label("Small"),
            Button::new("btn-sec-md").secondary().label("Normal"),
            Button::new("btn-sec-lg").secondary().large().label("Large"),
        ))
        .child(button_row(
            "Transparent",
            Button::new("btn-trn-sm").ghost().small().label("Small"),
            Button::new("btn-trn-md").ghost().label("Normal"),
            Button::new("btn-trn-lg").ghost().large().label("Large"),
        ))
        .child(button_row(
            "Active (hugeBorder)",
            Button::new("btn-act-sm")
                .custom(active_style)
                .small()
                .label("Small"),
            Button::new("btn-act-md")
                .custom(active_style)
                .label("Normal"),
            Button::new("btn-act-lg")
                .custom(active_style)
                .large()
                .label("Large"),
        ))
}

fn render_semantic_variants() -> impl IntoElement {
    v_flex()
        .gap_3()
        .child(button_row(
            "Destructive",
            Button::new("btn-dst-sm").danger().small().label("Small"),
            Button::new("btn-dst-md").danger().label("Normal"),
            Button::new("btn-dst-lg").danger().large().label("Large"),
        ))
        .child(button_row(
            "Disabled",
            Button::new("btn-dis-sm")
                .primary()
                .small()
                .disabled(true)
                .label("Small"),
            Button::new("btn-dis-md")
                .primary()
                .disabled(true)
                .label("Normal"),
            Button::new("btn-dis-lg")
                .primary()
                .large()
                .disabled(true)
                .label("Large"),
        ))
}

fn render_icon_buttons(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .pt_2()
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.text_secondary)
                .child("ICON-ONLY BUTTONS"),
        )
        .child(
            h_flex()
                .gap_3()
                .items_center()
                .child(
                    Button::new("ico-pri-sm")
                        .primary()
                        .small()
                        .icon(IconName::Plus),
                )
                .child(Button::new("ico-pri-md").primary().icon(IconName::Plus))
                .child(
                    Button::new("ico-pri-lg")
                        .primary()
                        .large()
                        .icon(IconName::Plus),
                )
                .child(
                    Button::new("ico-sec-md")
                        .secondary()
                        .icon(IconName::Settings),
                )
                .child(Button::new("ico-gho-md").ghost().icon(IconName::Copy))
                .child(
                    Button::new("ico-dst-md").danger().icon(IconName::Trash),
                ),
        )
}

fn button_row(
    label: &'static str,
    sm: impl IntoElement,
    md: impl IntoElement,
    lg: impl IntoElement,
) -> impl IntoElement {
    h_flex()
        .gap_3()
        .items_center()
        .child(div().w(px(132.0)).text_xs().child(label))
        .child(sm)
        .child(md)
        .child(lg)
}
