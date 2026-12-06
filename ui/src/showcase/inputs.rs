//! Section 02: Wiwinput, Checkbox, Switch, Slider, and Select.

use gpui_kit::{
    App, AppContext as _, Entity, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement as _, Styled, Window,
    component::{
        checkbox::Checkbox,
        h_flex,
        input::InputState,
        select::{Select, SelectState},
        slider::{Slider, SliderState},
        switch::Switch,
        v_flex,
    },
    div, px,
};

use crate::{
    components::{section_card::SectionCard, text_input::Wiwinput},
    theme::WiwitoolTheme,
};

use super::ShowcaseState;

/// Interactive state for Section 02 controls.
pub struct InputsState {
    pub title_input: Entity<InputState>,
    pub namespace_input: Entity<InputState>,
    pub checkbox_normal: bool,
    pub checkbox_small: bool,
    pub switch_frames: bool,
    pub switch_glow: bool,
    pub slider_state: Entity<SliderState>,
    pub ratio_select: Entity<SelectState<Vec<&'static str>>>,
}

impl InputsState {
    /// Initializes GPUI entity states for inputs, slider, and select.
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let title_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Painting title (e.g. R2 - beach)")
        });
        let namespace_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("pack_namespace")
        });
        let slider_state = cx.new(|_| {
            SliderState::new().min(0.0).max(100.0).default_value(64.0)
        });
        let ratios = vec!["1x1", "1x2", "2x1", "2x2", "3x2", "4x3", "4x4"];
        let ratio_select = cx.new(|cx| {
            SelectState::new(ratios, Some(Default::default()), window, cx)
        });

        Self {
            title_input,
            namespace_input,
            checkbox_normal: true,
            checkbox_small: false,
            switch_frames: true,
            switch_glow: false,
            slider_state,
            ratio_select,
        }
    }
}

/// Renders Section 02 (Wiwinput, Checkbox, Switch, Range Slider & Select).
pub fn render(
    theme: &WiwitoolTheme,
    state_entity: &Entity<ShowcaseState>,
    cx: &App,
) -> impl IntoElement {
    let inputs = &state_entity.read(cx).inputs;

    SectionCard::new(
        "02 · Wiwinput, Checkbox, Switch, Slider & Select",
        "Wiwinput fields paired with globally themed gpui-kit Checkbox, \
         Switch, Slider, and Select",
    )
    .child(
        v_flex()
            .gap_5()
            .child(
                h_flex()
                    .gap_4()
                    .items_start()
                    .child(
                        Wiwinput::new("PAINTING TITLE", &inputs.title_input)
                            .width(px(260.0)),
                    )
                    .child(
                        Wiwinput::new("NAMESPACE", &inputs.namespace_input)
                            .width(px(220.0))
                            .error(Some("Only lowercase letters and '_'")),
                    )
                    .child(
                        v_flex()
                            .w(px(160.0))
                            .gap(px(5.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                    .text_color(theme.text_secondary)
                                    .child("ASPECT RATIO"),
                            )
                            .child(Select::new(&inputs.ratio_select)),
                    ),
            )
            .child(render_toggles_row(theme, state_entity, inputs))
            .child(
                v_flex()
                    .w(px(320.0))
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .text_color(theme.text_secondary)
                            .child("FRAME THICKNESS / GPUI-KIT SLIDER"),
                    )
                    .child(Slider::new(&inputs.slider_state)),
            ),
    )
}

fn render_toggles_row(
    theme: &WiwitoolTheme,
    state_entity: &Entity<ShowcaseState>,
    inputs: &InputsState,
) -> impl IntoElement {
    let e1 = state_entity.clone();
    let e2 = state_entity.clone();
    let e3 = state_entity.clone();
    let e4 = state_entity.clone();

    h_flex()
        .gap_6()
        .items_center()
        .child(aligned_checkbox(
            theme,
            "cb-normal",
            "Borderless art",
            inputs.checkbox_normal,
            move |val, cx| {
                e1.update(cx, |s, cx| {
                    s.inputs.checkbox_normal = val;
                    cx.notify();
                });
            },
        ))
        .child(aligned_checkbox(
            theme,
            "cb-small",
            "Stonecutter recipe",
            inputs.checkbox_small,
            move |val, cx| {
                e2.update(cx, |s, cx| {
                    s.inputs.checkbox_small = val;
                    cx.notify();
                });
            },
        ))
        .child(
            Switch::new("sw-frames")
                .checked(inputs.switch_frames)
                .label("Procedural frames")
                .on_click(move |checked, _, cx| {
                    let val = *checked;
                    e3.update(cx, |s, cx| {
                        s.inputs.switch_frames = val;
                        cx.notify();
                    });
                }),
        )
        .child(
            Switch::new("sw-glow")
                .checked(inputs.switch_glow)
                .label("Glowing item frame")
                .on_click(move |checked, _, cx| {
                    let val = *checked;
                    e4.update(cx, |s, cx| {
                        s.inputs.switch_glow = val;
                        cx.notify();
                    });
                }),
        )
}

fn aligned_checkbox(
    theme: &WiwitoolTheme,
    id: &'static str,
    label: &'static str,
    checked: bool,
    on_toggle: impl Fn(bool, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let cb_toggle = on_toggle.clone();
    let lbl_toggle = on_toggle;

    h_flex()
        .gap_2()
        .items_center()
        .child(Checkbox::new(id).checked(checked).on_click(
            move |val, _, cx| {
                cb_toggle(*val, cx);
            },
        ))
        .child(
            div()
                .id((id, 0u32))
                .cursor_pointer()
                .text_sm()
                .text_color(theme.text_primary)
                .on_click(move |_, _, cx| {
                    lbl_toggle(!checked, cx);
                })
                .child(label),
        )
}
