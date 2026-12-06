//! Section 05: Wiwitool domain controls (Paintings & Music Discs).

use gpui_kit::{
    App, Entity, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled,
    assets::IconName,
    component::{
        Sizable as _,
        button::{Button, ButtonVariants as _},
        h_flex, v_flex,
    },
    div, px, rgb,
};

use crate::theme::WiwitoolTheme;

use super::{ShowcaseState, section_card};

const RESOLUTIONS: [&str; 8] = [
    "4px", "8px", "16px", "32px", "64px", "128px", "256px", "Custom +",
];

const BRIGHTNESS_STEPS: [(i32, u32); 7] = [
    (-30, 0x2C3545),
    (-15, 0x424E63),
    (0, 0x5A6984),
    (12, 0x7486A8),
    (25, 0x90A3C8),
    (40, 0xACC0E6),
    (60, 0xC8DCFF),
];

const WAVEFORM_BARS: [f32; 28] = [
    14.0, 22.0, 30.0, 18.0, 38.0, 44.0, 28.0, 20.0, 36.0, 48.0, 42.0, 26.0,
    34.0, 46.0, 32.0, 24.0, 40.0, 36.0, 20.0, 28.0, 44.0, 38.0, 24.0, 18.0,
    30.0, 22.0, 16.0, 12.0,
];

/// Renders Section 05 (DisjointValueSelector, GranularPercentageSelector,
/// FrameInspector, Waveform & Bulk Tools).
pub fn render(
    theme: &WiwitoolTheme,
    state_entity: &Entity<ShowcaseState>,
    cx: &App,
) -> impl IntoElement {
    let state = state_entity.read(cx);
    let selected_res = state.selected_resolution;
    let brightness_step = state.brightness_step;
    let frame_seed = state.frame_seed;

    section_card(
        theme,
        "05 · Wiwitool Domain Controls",
        "DisjointValueSelector (Resolution), GranularPercentageSelector \
         (Brightness), Frame Inspector, and Music Disc Waveform & Bulk Tools",
        v_flex()
            .gap_5()
            .child(render_resolution_selector(
                theme,
                selected_res,
                state_entity.clone(),
            ))
            .child(
                h_flex()
                    .gap_4()
                    .items_start()
                    .child(render_brightness_ramp(
                        theme,
                        brightness_step,
                        state_entity.clone(),
                    ))
                    .child(render_frame_inspector(
                        theme,
                        frame_seed,
                        state_entity.clone(),
                    )),
            )
            .child(render_waveform_and_bulk(theme)),
    )
}

fn render_resolution_selector(
    theme: &WiwitoolTheme,
    selected: usize,
    state_entity: Entity<ShowcaseState>,
) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(domain_label(theme, "RESOLUTION (DISJOINT VALUE SELECTOR)"))
        .child(
            h_flex()
                .rounded_full()
                .bg(theme.main_bg)
                .border_1()
                .border_color(theme.border_default)
                .overflow_hidden()
                .children(RESOLUTIONS.iter().enumerate().map(
                    |(idx, label)| {
                        let is_active = idx == selected;
                        let entity = state_entity.clone();
                        let bg = if is_active {
                            theme.border_subtle
                        } else {
                            theme.main_bg
                        };
                        let fg = if is_active {
                            theme.text_primary
                        } else {
                            theme.text_secondary
                        };

                        div()
                            .id(("res-pill", idx))
                            .px(px(14.0))
                            .py(px(8.0))
                            .bg(bg)
                            .border_r_1()
                            .border_color(theme.border_subtle)
                            .cursor_pointer()
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(fg)
                            .on_click(move |_, _, cx| {
                                entity.update(cx, |s, cx| {
                                    s.selected_resolution = idx;
                                    cx.notify();
                                });
                            })
                            .child(*label)
                    },
                )),
        )
}

fn render_brightness_ramp(
    theme: &WiwitoolTheme,
    selected_step: usize,
    state_entity: Entity<ShowcaseState>,
) -> impl IntoElement {
    let pct = BRIGHTNESS_STEPS
        .get(selected_step)
        .map(|(v, _)| *v)
        .unwrap_or(0);
    let badge_text = if pct > 0 {
        format!("+{pct}%")
    } else {
        format!("{pct}%")
    };

    v_flex()
        .w(px(380.0))
        .p(px(14.0))
        .gap(px(8.0))
        .rounded(px(10.0))
        .bg(theme.surface_subtle)
        .border_1()
        .border_color(theme.border_subtle)
        .child(
            h_flex()
                .w_full()
                .items_center()
                .justify_between()
                .child(domain_label(theme, "BRIGHTNESS"))
                .child(brightness_badge(theme, badge_text)),
        )
        .child(brightness_strip(theme, selected_step, state_entity))
}

fn brightness_badge(
    theme: &WiwitoolTheme,
    badge_text: String,
) -> impl IntoElement {
    div()
        .px(px(8.0))
        .py(px(2.0))
        .rounded_full()
        .bg(theme.accent_select)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(theme.accent_deep)
        .child(badge_text)
}

fn brightness_strip(
    theme: &WiwitoolTheme,
    selected_step: usize,
    state_entity: Entity<ShowcaseState>,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .gap(px(2.0))
        .rounded(px(6.0))
        .bg(rgb(0x222222))
        .p(px(2.0))
        .overflow_hidden()
        .children(BRIGHTNESS_STEPS.iter().enumerate().map(
            |(idx, (_, color_hex))| {
                let entity = state_entity.clone();
                let is_active = idx == selected_step;
                let cell_color: Hsla = rgb(*color_hex).into();
                let border = if is_active {
                    theme.accent_primary
                } else {
                    Hsla::transparent_black()
                };

                div()
                    .id(("brightness-step", idx))
                    .flex_1()
                    .h(px(34.0))
                    .bg(cell_color)
                    .border_2()
                    .border_color(border)
                    .cursor_pointer()
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |s, cx| {
                            s.brightness_step = idx;
                            cx.notify();
                        });
                    })
            },
        ))
}

fn render_frame_inspector(
    theme: &WiwitoolTheme,
    seed: u32,
    state_entity: Entity<ShowcaseState>,
) -> impl IntoElement {
    let seed_label = format!("Seed #{seed}");

    v_flex()
        .w(px(290.0))
        .p(px(14.0))
        .gap(px(10.0))
        .rounded(px(10.0))
        .bg(theme.surface_subtle)
        .border_1()
        .border_color(theme.border_subtle)
        .child(domain_label(theme, "FRAME INSPECTOR"))
        .child(frame_preset_select(theme))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(colour_swatch_pill(theme))
                .child(
                    Button::new("reroll-seed-btn")
                        .secondary()
                        .small()
                        .label(seed_label)
                        .on_click(move |_, _, cx| {
                            state_entity.update(cx, |s, cx| {
                                s.frame_seed = s
                                    .frame_seed
                                    .wrapping_mul(1_664_525)
                                    .wrapping_add(1_013_904_223)
                                    % 10_000;
                                cx.notify();
                            });
                        }),
                ),
        )
}

fn frame_preset_select(theme: &WiwitoolTheme) -> impl IntoElement {
    h_flex()
        .w_full()
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .bg(theme.main_bg)
        .border_1()
        .border_color(theme.border_default)
        .items_center()
        .justify_between()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(theme.text_primary)
        .child("Procedural oak frame")
        .child("▾")
}

fn colour_swatch_pill(theme: &WiwitoolTheme) -> impl IntoElement {
    h_flex()
        .gap_2()
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(8.0))
        .bg(theme.main_bg)
        .border_1()
        .border_color(theme.border_default)
        .items_center()
        .child(
            div()
                .text_xs()
                .text_color(theme.text_primary)
                .child("Colour"),
        )
        .child(
            div()
                .size(px(14.0))
                .rounded_full()
                .bg(rgb(0x8B5A2B))
                .border_1()
                .border_color(theme.border_default),
        )
}

fn render_waveform_and_bulk(theme: &WiwitoolTheme) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(domain_label(theme, "MUSIC DISC WAVEFORM & BULK TOOLS BAR"))
        .child(
            h_flex()
                .w_full()
                .p(px(12.0))
                .gap_4()
                .rounded(px(10.0))
                .bg(theme.surface_subtle)
                .border_1()
                .border_color(theme.border_subtle)
                .items_center()
                .justify_between()
                .child(waveform_bars(theme))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            Button::new("bulk-mono")
                                .secondary()
                                .small()
                                .label("Set All Mono"),
                        )
                        .child(
                            Button::new("bulk-export")
                                .primary()
                                .small()
                                .icon(IconName::Download)
                                .label("Export Pack"),
                        ),
                ),
        )
}

fn waveform_bars(theme: &WiwitoolTheme) -> impl IntoElement {
    h_flex().gap(px(4.0)).h(px(48.0)).items_center().children(
        WAVEFORM_BARS.iter().enumerate().map(|(idx, h)| {
            let active = (4..=20).contains(&idx);
            let color = if active {
                theme.accent_primary
            } else {
                theme.border_default
            };
            div().w(px(5.0)).h(px(*h)).rounded_full().bg(color)
        }),
    )
}

fn domain_label(theme: &WiwitoolTheme, text: &'static str) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(theme.text_secondary)
        .child(text)
}
