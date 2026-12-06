//! Section 01: Button variants, sizes, and icon-only buttons.

use gpui_kit::{
    IntoElement, ParentElement, Styled,
    assets::IconName,
    component::{Size, h_flex, v_flex},
    div, px,
};

use crate::{
    components::{
        button::{WiwitoolButton, WiwitoolButtonVariant},
        section_card::SectionCard,
    },
    theme::WiwitoolTheme,
};

/// Renders Section 01 (Buttons + Icon-Only Buttons).
pub fn render(theme: &WiwitoolTheme) -> impl IntoElement {
    SectionCard::new(
        "01 · Button & Icon Button",
        "Primary, Secondary, Transparent, Destructive, Active (hugeBorder), \
         Disabled × Small / Medium / Large + Icon-Only",
    )
    .child(
        v_flex()
            .gap_4()
            .child(variant_row(
                "Primary",
                "btn-pri",
                WiwitoolButtonVariant::Primary,
                false,
            ))
            .child(variant_row(
                "Secondary",
                "btn-sec",
                WiwitoolButtonVariant::Secondary,
                false,
            ))
            .child(variant_row(
                "Transparent",
                "btn-trn",
                WiwitoolButtonVariant::Transparent,
                false,
            ))
            .child(variant_row(
                "Active (hugeBorder)",
                "btn-act",
                WiwitoolButtonVariant::Active,
                false,
            ))
            .child(variant_row(
                "Destructive",
                "btn-dst",
                WiwitoolButtonVariant::Destructive,
                false,
            ))
            .child(variant_row(
                "Disabled",
                "btn-dis",
                WiwitoolButtonVariant::Primary,
                true,
            ))
            .child(render_icon_buttons(theme)),
    )
}

fn variant_row(
    label: &'static str,
    prefix: &'static str,
    variant: WiwitoolButtonVariant,
    disabled: bool,
) -> impl IntoElement {
    h_flex()
        .gap_3()
        .items_center()
        .child(div().w(px(132.0)).text_xs().child(label))
        .child(
            WiwitoolButton::new((prefix, 0usize))
                .variant(variant)
                .size(Size::Small)
                .disabled(disabled)
                .label("Small"),
        )
        .child(
            WiwitoolButton::new((prefix, 1usize))
                .variant(variant)
                .size(Size::Medium)
                .disabled(disabled)
                .label("Normal"),
        )
        .child(
            WiwitoolButton::new((prefix, 2usize))
                .variant(variant)
                .size(Size::Large)
                .disabled(disabled)
                .label("Large"),
        )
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
                    WiwitoolButton::new("ico-pri-sm")
                        .size(Size::Small)
                        .icon(IconName::Plus),
                )
                .child(WiwitoolButton::new("ico-pri-md").icon(IconName::Plus))
                .child(
                    WiwitoolButton::new("ico-pri-lg")
                        .size(Size::Large)
                        .icon(IconName::Plus),
                )
                .child(
                    WiwitoolButton::new("ico-sec-md")
                        .variant(WiwitoolButtonVariant::Secondary)
                        .icon(IconName::Settings),
                )
                .child(
                    WiwitoolButton::new("ico-gho-md")
                        .variant(WiwitoolButtonVariant::Transparent)
                        .icon(IconName::Copy),
                )
                .child(
                    WiwitoolButton::new("ico-dst-md")
                        .variant(WiwitoolButtonVariant::Destructive)
                        .icon(IconName::Trash),
                ),
        )
}
