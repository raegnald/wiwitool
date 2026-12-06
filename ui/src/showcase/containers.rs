//! Section 04: DropZone, cards, modal dialog, and carousel preview.

use gpui_kit::{
    App, Entity, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled,
    assets::IconName,
    component::{
        Icon, Sizable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        h_flex, v_flex,
    },
    div, px,
};

use crate::theme::WiwitoolTheme;

use super::{ShowcaseState, section_card};

const CAROUSEL_ITEMS: [&str; 3] = [
    "1 / 3 · R2 - beach (2×2 · Oak Frame)",
    "2 / 3 · R2 - eating (1×1 · Borderless)",
    "3 / 3 · R2 - baby KFD (3×2 · Dark Oak)",
];

/// Renders Section 04 (DropZone, SelectableCard, Modal Dialog & Carousel).
pub fn render(
    theme: &WiwitoolTheme,
    state_entity: &Entity<ShowcaseState>,
    cx: &App,
) -> impl IntoElement {
    let state = state_entity.read(cx);
    let selected_card = state.selected_card;
    let carousel_index = state.carousel_index;

    section_card(
        theme,
        "04 · DropZone, Cards, Modal Dialog & Carousel",
        "Drag-and-drop file zone states, SelectableCard, InstructionsBox, \
         Modal Dialog, and Carousel",
        v_flex()
            .gap_5()
            .child(render_dropzones(theme))
            .child(render_cards_row(theme, selected_card, state_entity))
            .child(render_carousel_and_modal(
                theme,
                carousel_index,
                state_entity,
            )),
    )
}

fn render_dropzones(theme: &WiwitoolTheme) -> impl IntoElement {
    h_flex()
        .gap_4()
        .items_stretch()
        .child(dropzone_box(
            theme,
            "Drop images here (.png, .jpg, .webp)",
            "Default state",
            theme.surface_subtle,
            theme.border_default,
        ))
        .child(dropzone_box(
            theme,
            "Release to import 4 paintings",
            "Drag-hover state",
            theme.accent_select,
            theme.accent_primary,
        ))
}

fn render_cards_row(
    theme: &WiwitoolTheme,
    selected_card: usize,
    state_entity: &Entity<ShowcaseState>,
) -> impl IntoElement {
    h_flex()
        .gap_4()
        .items_stretch()
        .child(selectable_card(
            theme,
            0,
            selected_card == 0,
            "Paintings Pack",
            "Custom ratios & procedural frames",
            state_entity.clone(),
        ))
        .child(selectable_card(
            theme,
            1,
            selected_card == 1,
            "Music Discs",
            "Auto-encoded OGG Vorbis tracks",
            state_entity.clone(),
        ))
        .child(instructions_box(theme))
}

fn render_carousel_and_modal(
    theme: &WiwitoolTheme,
    carousel_index: usize,
    state_entity: &Entity<ShowcaseState>,
) -> impl IntoElement {
    let prev_entity = state_entity.clone();
    let next_entity = state_entity.clone();

    h_flex()
        .gap_4()
        .items_center()
        .justify_between()
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(
                    Button::new("carousel-prev")
                        .secondary()
                        .small()
                        .icon(IconName::ChevronLeft)
                        .on_click(move |_, _, cx| {
                            step_carousel(&prev_entity, -1, cx);
                        }),
                )
                .child(
                    div()
                        .px(px(14.0))
                        .py(px(7.0))
                        .rounded(px(8.0))
                        .bg(theme.surface_subtle)
                        .border_1()
                        .border_color(theme.border_subtle)
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(theme.text_primary)
                        .child(
                            CAROUSEL_ITEMS
                                [carousel_index % CAROUSEL_ITEMS.len()],
                        ),
                )
                .child(
                    Button::new("carousel-next")
                        .secondary()
                        .small()
                        .icon(IconName::ChevronRight)
                        .on_click(move |_, _, cx| {
                            step_carousel(&next_entity, 1, cx);
                        }),
                ),
        )
        .child(
            Button::new("open-modal-btn")
                .danger()
                .small()
                .label("Open Confirm Modal")
                .on_click(|_, window, cx| {
                    open_confirm_modal(window, cx);
                }),
        )
}

fn step_carousel(
    state_entity: &Entity<ShowcaseState>,
    delta: isize,
    cx: &mut App,
) {
    state_entity.update(cx, |state, cx| {
        let cur = state.carousel_index as isize;
        let len = CAROUSEL_ITEMS.len() as isize;
        state.carousel_index = (cur + delta).rem_euclid(len) as usize;
        cx.notify();
    });
}

fn open_confirm_modal(window: &mut gpui_kit::Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, _| {
        dialog
            .title("Remove this painting?")
            .child(
                "All customizations you have made to this painting will be lost.",
            )
            .footer(
                h_flex()
                    .w_full()
                    .gap_2()
                    .justify_end()
                    .child(
                        Button::new("modal-cancel")
                            .ghost()
                            .small()
                            .label("Cancel")
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        Button::new("modal-confirm")
                            .danger()
                            .small()
                            .label("Remove painting")
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}

fn dropzone_box(
    theme: &WiwitoolTheme,
    title: &'static str,
    subtitle: &'static str,
    bg: Hsla,
    border: Hsla,
) -> impl IntoElement {
    v_flex()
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
        .child(Icon::new(IconName::Upload).size_6().text_color(border))
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(title),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_secondary)
                .child(subtitle),
        )
}

fn selectable_card(
    theme: &WiwitoolTheme,
    id: usize,
    selected: bool,
    title: &'static str,
    subtitle: &'static str,
    state_entity: Entity<ShowcaseState>,
) -> impl IntoElement {
    let bg = if selected {
        theme.accent_select
    } else {
        theme.surface_subtle
    };
    let border = if selected {
        theme.accent_primary
    } else {
        theme.border_subtle
    };

    v_flex()
        .id(("selectable-card", id))
        .flex_1()
        .p(px(14.0))
        .gap(px(4.0))
        .rounded(px(10.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            state_entity.update(cx, |state, cx| {
                state.selected_card = id;
                cx.notify();
            });
        })
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(title),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_secondary)
                .child(subtitle),
        )
}

fn instructions_box(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .flex_1()
        .p(px(14.0))
        .gap(px(4.0))
        .rounded(px(10.0))
        .bg(theme.info_bg)
        .border_1()
        .border_color(theme.accent_active)
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.accent_deep)
                .child("HOW TO INSTALL"),
        )
        .child(div().text_xs().text_color(theme.text_primary).child(
            "Drop respack.zip into resourcepacks/ and datapack.zip \
                     into your world datapacks/ folder.",
        ))
}
