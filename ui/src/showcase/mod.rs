//! Component showcase modules and shared section container.

pub mod buttons;
pub mod containers;
pub mod domain;
pub mod feedback;
pub mod inputs;

use gpui_kit::{
    App, AppContext as _, Entity, InteractiveElement as _, IntoElement,
    ParentElement, Styled, Subscription, Window,
    component::{scroll::ScrollableElement as _, v_flex},
    div,
    prelude::FluentBuilder as _,
    px,
};

use crate::{shell::ShowcaseSection, theme::WiwitoolTheme};

use domain::DomainInspectorState;
use inputs::InputsState;

/// Interactive state for the entire component showcase page.
pub struct ShowcaseState {
    pub inputs: InputsState,
    pub selected_card: usize,
    pub carousel_index: usize,
    pub selected_resolution: usize,
    pub inspector: DomainInspectorState,
    pub frame_seed: u32,
    _subscriptions: Vec<Subscription>,
}

impl ShowcaseState {
    /// Creates a reactive `Entity<ShowcaseState>` with active subscriptions.
    pub fn new_entity(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let entity = cx.new(|cx| Self {
            inputs: InputsState::new(window, cx),
            selected_card: 0,
            carousel_index: 0,
            selected_resolution: 2,
            inspector: DomainInspectorState::new(cx),
            frame_seed: 42,
            _subscriptions: Vec::new(),
        });
        let subs = DomainInspectorState::subscribe(&entity, cx);
        entity.update(cx, |state, _| {
            state._subscriptions = subs;
        });
        entity
    }
}

/// Shared card wrapper for each showcase section.
pub fn section_card(
    theme: &WiwitoolTheme,
    title: &'static str,
    description: &'static str,
    body: impl IntoElement,
) -> impl IntoElement {
    v_flex()
        .w_full()
        .p(px(24.0))
        .gap(px(16.0))
        .rounded(px(16.0))
        .bg(theme.main_bg)
        .border_1()
        .border_color(theme.border_subtle)
        .child(
            v_flex()
                .gap(px(4.0))
                .child(
                    div()
                        .text_lg()
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_secondary)
                        .child(description),
                ),
        )
        .child(body)
}

/// Renders the scrollable Component Showcase filtered by `section`.
pub fn render_showcase(
    theme: &WiwitoolTheme,
    section: ShowcaseSection,
    state: &Entity<ShowcaseState>,
    cx: &App,
) -> impl IntoElement {
    let show_all = section == ShowcaseSection::All;

    v_flex()
        .id("showcase-scroll")
        .size_full()
        .overflow_y_scrollbar()
        .p(px(20.0))
        .gap(px(16.0))
        .when(show_all || section == ShowcaseSection::Buttons, |this| {
            this.child(buttons::render(theme, cx))
        })
        .when(show_all || section == ShowcaseSection::Inputs, |this| {
            this.child(inputs::render(theme, state, cx))
        })
        .when(show_all || section == ShowcaseSection::Feedback, |this| {
            this.child(feedback::render(theme))
        })
        .when(show_all || section == ShowcaseSection::Containers, |this| {
            this.child(containers::render(theme, state, cx))
        })
        .when(show_all || section == ShowcaseSection::Domain, |this| {
            this.child(domain::render(theme, state, cx))
        })
}
