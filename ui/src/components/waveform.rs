//! Audio waveform visualizer component (`WaveformView`).

use std::ops::RangeInclusive;

use gpui_kit::{
    App, IntoElement, ParentElement, RenderOnce, Styled, Window,
    component::h_flex, div, px,
};

use crate::theme::WiwitoolTheme;

/// Renders a bar-based audio waveform with an active trim range.
#[derive(IntoElement)]
pub struct WaveformView {
    bars: Vec<f32>,
    active_range: RangeInclusive<usize>,
}

impl WaveformView {
    /// Creates a new `WaveformView` from normalized or pixel bar heights.
    pub fn new(
        bars: impl IntoIterator<Item = f32>,
        active_range: RangeInclusive<usize>,
    ) -> Self {
        Self {
            bars: bars.into_iter().collect(),
            active_range,
        }
    }
}

impl RenderOnce for WaveformView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();

        h_flex().gap(px(4.0)).h(px(48.0)).items_center().children(
            self.bars.into_iter().enumerate().map(|(idx, h)| {
                let active = self.active_range.contains(&idx);
                let color = if active {
                    theme.accent_primary
                } else {
                    theme.border_default
                };
                div().w(px(5.0)).h(px(h)).rounded_full().bg(color)
            }),
        )
    }
}
