//! Section 04: DropZone, SelectableCard, Callout, Carousel, and ConfirmDialog.

use gpui_kit::{
    App, Entity, IntoElement, ParentElement, Styled,
    component::{
        Size, WindowExt as _, h_flex, notification::Notification, v_flex,
    },
};

use crate::components::{
    button::{WiwitoolButton, WiwitoolButtonVariant},
    callout::{Callout, CalloutKind},
    carousel::Carousel,
    confirm_dialog::{ConfirmDialogOptions, open_confirm_dialog},
    drop_zone::{DropZone, DropZoneState},
    section_card::SectionCard,
    selectable_card::SelectableCard,
};

use super::ShowcaseState;

const CAROUSEL_ITEMS: [&str; 3] = [
    "1 / 3 · R2 - beach (2×2 · Oak Frame)",
    "2 / 3 · R2 - eating (1×1 · Borderless)",
    "3 / 3 · R2 - baby KFD (3×2 · Dark Oak)",
];

/// Renders Section 04 (DropZone, SelectableCard, ConfirmDialog & Carousel).
pub fn render(
    state_entity: &Entity<ShowcaseState>,
    cx: &App,
) -> impl IntoElement {
    let state = state_entity.read(cx);
    let selected_card = state.selected_card;
    let carousel_index = state.carousel_index;

    SectionCard::new(
        "04 · DropZone, Cards, Modal Dialog & Carousel",
        "Reusable DropZone, SelectableCard, Callout, Carousel, \
         and ConfirmDialog components",
    )
    .child(
        v_flex()
            .gap_5()
            .child(
                h_flex()
                    .gap_4()
                    .items_stretch()
                    .child(
                        DropZone::new(
                            "dz-default",
                            "Drop images here (.png, .jpg, .webp)",
                            "Default state (click to test)",
                        )
                        .state(DropZoneState::Default)
                        .on_click(|_, window, cx| {
                            window.push_notification(
                                Notification::info("DropZone clicked"),
                                cx,
                            );
                        }),
                    )
                    .child(
                        DropZone::new(
                            "dz-hover",
                            "Release to import 4 paintings",
                            "Drag-hover state",
                        )
                        .state(DropZoneState::Hover),
                    )
                    .child(
                        DropZone::new(
                            "dz-processing",
                            "Decoding images…",
                            "Processing state",
                        )
                        .state(DropZoneState::Processing),
                    ),
            )
            .child(render_cards_row(selected_card, state_entity))
            .child(render_carousel_and_modal(carousel_index, state_entity)),
    )
}

fn render_cards_row(
    selected_card: usize,
    state_entity: &Entity<ShowcaseState>,
) -> impl IntoElement {
    let e0 = state_entity.clone();
    let e1 = state_entity.clone();

    h_flex()
        .gap_4()
        .items_stretch()
        .child(
            SelectableCard::new(
                "card-paintings",
                "Paintings Pack",
                "Custom ratios & procedural frames",
            )
            .selected(selected_card == 0)
            .on_click(move |_, _, cx| {
                e0.update(cx, |s, cx| {
                    s.selected_card = 0;
                    cx.notify();
                });
            }),
        )
        .child(
            SelectableCard::new(
                "card-discs",
                "Music Discs",
                "Auto-encoded OGG Vorbis tracks",
            )
            .selected(selected_card == 1)
            .on_click(move |_, _, cx| {
                e1.update(cx, |s, cx| {
                    s.selected_card = 1;
                    cx.notify();
                });
            }),
        )
        .child(
            Callout::new(
                "Drop respack.zip into resourcepacks/ and datapack.zip \
                 into your world datapacks/ folder.",
            )
            .title("HOW TO INSTALL")
            .kind(CalloutKind::Info),
        )
}

fn render_carousel_and_modal(
    carousel_index: usize,
    state_entity: &Entity<ShowcaseState>,
) -> impl IntoElement {
    let e = state_entity.clone();
    let label = CAROUSEL_ITEMS[carousel_index % CAROUSEL_ITEMS.len()];

    h_flex()
        .gap_4()
        .items_center()
        .justify_between()
        .child(Carousel::new("painting-carousel", label).on_step(
            move |delta, _, cx| {
                e.update(cx, |s, cx| {
                    let cur = s.carousel_index as isize;
                    let len = CAROUSEL_ITEMS.len() as isize;
                    s.carousel_index = (cur + delta).rem_euclid(len) as usize;
                    cx.notify();
                });
            },
        ))
        .child(
            WiwitoolButton::new("open-modal-btn")
                .variant(WiwitoolButtonVariant::Destructive)
                .size(Size::Small)
                .label("Open Confirm Modal")
                .on_click(|_, window, cx| {
                    open_confirm_dialog(
                        window,
                        cx,
                        ConfirmDialogOptions {
                            title: "Remove this painting?".into(),
                            message: "All customizations you have made to \
                                      this painting will be lost."
                                .into(),
                            confirm_label: "Remove painting".into(),
                            destructive: true,
                        },
                        |_, _| {},
                    );
                }),
        )
}
