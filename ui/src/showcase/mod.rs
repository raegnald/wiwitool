//! Component showcase modules and shared section view.

pub mod buttons;
pub mod containers;
pub mod domain;
pub mod feedback;
pub mod inputs;

use gpui_kit::{
    App, AppContext as _, Entity, InteractiveElement as _, IntoElement,
    ParentElement, Styled, Subscription, Window,
    component::{scroll::ScrollableElement as _, v_flex},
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
            inspector: DomainInspectorState::new(window, cx),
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
            this.child(buttons::render(theme))
        })
        .when(show_all || section == ShowcaseSection::Inputs, |this| {
            this.child(inputs::render(theme, state, cx))
        })
        .when(show_all || section == ShowcaseSection::Feedback, |this| {
            this.child(feedback::render(theme))
        })
        .when(show_all || section == ShowcaseSection::Containers, |this| {
            this.child(containers::render(state, cx))
        })
        .when(show_all || section == ShowcaseSection::Domain, |this| {
            this.child(domain::render(theme, state, cx))
        })
}
