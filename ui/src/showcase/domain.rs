//! Section 05: Wiwitool domain controls with live Allium.JPG preview.

use std::sync::Arc;

use gpui_kit::{
    App, AppContext as _, Entity, Hsla, Image, ImageFormat, InteractiveElement,
    IntoElement, ParentElement, StatefulInteractiveElement as _, Styled,
    Subscription, Window,
    assets::IconName,
    component::{
        Sizable as _, Size,
        color_picker::{ColorPicker, ColorPickerState},
        h_flex,
        select::{Select, SelectState},
        v_flex,
    },
    div, img, px, rgb,
};
use wiwitool_engine::Image as EngineImage;

use crate::{
    components::{
        button::{WiwitoolButton, WiwitoolButtonVariant},
        disjoint_selector::DisjointSelector,
        image_ramp::{ImageRampConfig, ImageRampEvent, ImageRampState},
        range_slider::{RangeSliderConfig, RangeSliderEvent, RangeSliderState},
        section_card::SectionCard,
        waveform::WaveformView,
    },
    theme::WiwitoolTheme,
};

use super::ShowcaseState;

const ALLIUM_JPG: &[u8] = include_bytes!("../../assets/Allium.JPG");

const RESOLUTIONS: [&str; 8] = [
    "4px", "8px", "16px", "32px", "64px", "128px", "256px", "Custom +",
];

const RAMP_TILES: usize = 5;

const WAVEFORM_BARS: [f32; 28] = [
    14.0, 22.0, 30.0, 18.0, 38.0, 44.0, 28.0, 20.0, 36.0, 48.0, 42.0, 26.0,
    34.0, 46.0, 32.0, 24.0, 40.0, 36.0, 20.0, 28.0, 44.0, 38.0, 24.0, 18.0,
    30.0, 22.0, 16.0, 12.0,
];

/// Undoable snapshot of the live image adjustments.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSnapshot {
    pub brightness: f32,
    pub contrast: f32,
    pub pixels_per_block: f32,
}

/// Interactive state for the reactive image inspector & undo history.
pub struct DomainInspectorState {
    base_preview: Option<EngineImage>,
    base_thumb: Option<EngineImage>,
    pub brightness_ramp: Entity<ImageRampState>,
    pub contrast_ramp: Entity<ImageRampState>,
    pub pixelation_slider: Entity<RangeSliderState>,
    pub frame_select: Entity<SelectState<Vec<&'static str>>>,
    pub frame_color: Entity<ColorPickerState>,
    pub live_preview: Option<Arc<Image>>,
    undo_stack: Vec<ImageSnapshot>,
    redo_stack: Vec<ImageSnapshot>,
    gesture_start: Option<ImageSnapshot>,
    _subscriptions: Vec<Subscription>,
}

impl DomainInspectorState {
    /// Initializes reactive ramp/slider entities and decodes `Allium.JPG`.
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let cropped = EngineImage::from_bytes(ALLIUM_JPG)
            .ok()
            .and_then(|im| im.crop_aspect(1, 1).ok());
        let base_preview = cropped
            .as_ref()
            .and_then(|im| im.scale_nearest(256, 256).ok());
        let base_thumb = cropped
            .as_ref()
            .and_then(|im| im.scale_nearest(80, 80).ok());

        let brightness_ramp = cx.new(|_| {
            ImageRampState::new(ImageRampConfig {
                title: "Brightness".into(),
                min: -60.0,
                max: 60.0,
                default_value: 0.0,
                format_value: format_brightness,
            })
        });
        let contrast_ramp = cx.new(|_| {
            ImageRampState::new(ImageRampConfig {
                title: "Contrast".into(),
                min: 0.4,
                max: 1.8,
                default_value: 1.0,
                format_value: format_contrast,
            })
        });
        let pixelation_slider = cx.new(|_| {
            RangeSliderState::new(RangeSliderConfig {
                id: "pixelation-slider".into(),
                label: "Pixelation".into(),
                min: 4.0,
                max: 64.0,
                default_value: 64.0,
                step: Some(2.0),
                format_value: format_pixels,
            })
        });

        let (frame_select, frame_color) = init_frame_controls(window, cx);

        let mut state = Self {
            base_preview,
            base_thumb,
            brightness_ramp,
            contrast_ramp,
            pixelation_slider,
            frame_select,
            frame_color,
            live_preview: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            gesture_start: None,
            _subscriptions: Vec::new(),
        };
        state.rebuild_all(cx);
        state
    }

    /// Subscribes `ShowcaseState` to reactive events from ramps and slider.
    pub fn subscribe(
        showcase: &Entity<ShowcaseState>,
        cx: &mut App,
    ) -> Vec<Subscription> {
        let state = &showcase.read(cx).inspector;
        let b_ramp = state.brightness_ramp.clone();
        let c_ramp = state.contrast_ramp.clone();
        let p_slider = state.pixelation_slider.clone();

        let s1 = showcase.clone();
        let sub_b = cx.subscribe(&b_ramp, move |_, ev, cx| {
            s1.update(cx, |sc, cx| sc.inspector.on_ramp_event(*ev, cx));
        });

        let s2 = showcase.clone();
        let sub_c = cx.subscribe(&c_ramp, move |_, ev, cx| {
            s2.update(cx, |sc, cx| sc.inspector.on_ramp_event(*ev, cx));
        });

        let s3 = showcase.clone();
        let sub_p = cx.subscribe(&p_slider, move |_, ev, cx| {
            s3.update(cx, |sc, cx| sc.inspector.on_slider_event(*ev, cx));
        });

        vec![sub_b, sub_c, sub_p]
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Reverts the last committed adjustment gesture.
    pub fn undo(&mut self, cx: &mut App) {
        let Some(prev) = self.undo_stack.pop() else {
            return;
        };
        self.redo_stack.push(self.snapshot(cx));
        self.apply_snapshot(prev, cx);
    }

    /// Re-applies the last undone adjustment gesture.
    pub fn redo(&mut self, cx: &mut App) {
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        self.undo_stack.push(self.snapshot(cx));
        self.apply_snapshot(next, cx);
    }

    fn snapshot(&self, cx: &App) -> ImageSnapshot {
        ImageSnapshot {
            brightness: self.brightness_ramp.read(cx).value(),
            contrast: self.contrast_ramp.read(cx).value(),
            pixels_per_block: self.pixelation_slider.read(cx).value(),
        }
    }

    fn apply_snapshot(&mut self, snap: ImageSnapshot, cx: &mut App) {
        self.brightness_ramp
            .update(cx, |r, cx| r.set_value(snap.brightness, cx));
        self.contrast_ramp
            .update(cx, |r, cx| r.set_value(snap.contrast, cx));
        self.pixelation_slider
            .update(cx, |s, cx| s.set_value(snap.pixels_per_block, cx));
        self.rebuild_all(cx);
    }

    fn on_ramp_event(&mut self, ev: ImageRampEvent, cx: &mut App) {
        match ev {
            ImageRampEvent::BeginDrag => {
                self.gesture_start = Some(self.snapshot(cx));
            }
            ImageRampEvent::Change(_) => self.rebuild_live_preview(cx),
            ImageRampEvent::EndDrag => self.commit_gesture(cx),
        }
    }

    fn on_slider_event(&mut self, ev: RangeSliderEvent, cx: &mut App) {
        match ev {
            RangeSliderEvent::BeginDrag => {
                self.gesture_start = Some(self.snapshot(cx));
            }
            RangeSliderEvent::Change(_) => self.rebuild_live_preview(cx),
            RangeSliderEvent::EndDrag => self.commit_gesture(cx),
        }
    }

    fn commit_gesture(&mut self, cx: &App) {
        let Some(start) = self.gesture_start.take() else {
            return;
        };
        let end = self.snapshot(cx);
        if start != end {
            self.undo_stack.push(start);
            self.redo_stack.clear();
        }
    }

    fn rebuild_all(&mut self, cx: &mut App) {
        self.rebuild_brightness_strip(cx);
        self.rebuild_contrast_strip(cx);
        self.rebuild_live_preview(cx);
    }

    fn rebuild_brightness_strip(&mut self, cx: &mut App) {
        let thumbs = (0..RAMP_TILES)
            .map(|i| {
                let t = i as f32 / (RAMP_TILES - 1) as f32;
                let brightness = (-60.0 + t * 120.0).round() as i32;
                encode_thumb(self.base_thumb.as_ref()?, 1.0, brightness)
            })
            .collect();
        self.brightness_ramp
            .update(cx, |r, cx| r.set_thumbnails(thumbs, cx));
    }

    fn rebuild_contrast_strip(&mut self, cx: &mut App) {
        let thumbs = (0..RAMP_TILES)
            .map(|i| {
                let t = i as f32 / (RAMP_TILES - 1) as f32;
                let contrast = 0.4 + t * 1.4;
                encode_thumb(self.base_thumb.as_ref()?, contrast, 0)
            })
            .collect();
        self.contrast_ramp
            .update(cx, |r, cx| r.set_thumbnails(thumbs, cx));
    }

    fn rebuild_live_preview(&mut self, cx: &App) {
        let snap = self.snapshot(cx);
        self.live_preview = self.base_preview.as_ref().and_then(|base| {
            let ppb = (snap.pixels_per_block.round() as u32).clamp(4, 64);
            let pixelated = if ppb < 64 {
                base.scale_nearest(ppb, ppb)
                    .ok()?
                    .scale_nearest(256, 256)
                    .ok()?
            } else {
                base.clone()
            };
            let adjusted = pixelated.adjust_contrast_brightness(
                snap.contrast,
                snap.brightness.round() as i32,
            );
            let png = adjusted.encode_png().ok()?;
            Some(Arc::new(Image::from_bytes(ImageFormat::Png, png)))
        });
    }
}

fn init_frame_controls(
    window: &mut Window,
    cx: &mut App,
) -> (
    Entity<SelectState<Vec<&'static str>>>,
    Entity<ColorPickerState>,
) {
    let presets = vec![
        "Procedural oak frame",
        "Procedural dark oak",
        "Procedural spruce",
        "Procedural birch",
        "Borderless (no frame)",
    ];
    let select = cx.new(|cx| {
        SelectState::new(presets, Some(Default::default()), window, cx)
    });
    let color = cx.new(|cx| {
        ColorPickerState::new(window, cx)
            .default_value(Hsla::from(rgb(0x8B5A2B)))
    });
    (select, color)
}

fn encode_thumb(
    base: &EngineImage,
    contrast: f32,
    brightness: i32,
) -> Option<Arc<Image>> {
    let adjusted = base.adjust_contrast_brightness(contrast, brightness);
    let png = adjusted.encode_png().ok()?;
    Some(Arc::new(Image::from_bytes(ImageFormat::Png, png)))
}

fn format_brightness(val: f32) -> String {
    let rounded = val.round() as i32;
    if rounded > 0 {
        format!("+{rounded}")
    } else {
        format!("{rounded}")
    }
}

fn format_contrast(val: f32) -> String {
    format!("{val:.2}×")
}

fn format_pixels(val: f32) -> String {
    format!("{:.0} px", val.round())
}

/// Renders Section 05 (Resolution, Reactive Image Inspector, Frame & Waveform).
pub fn render(
    theme: &WiwitoolTheme,
    state_entity: &Entity<ShowcaseState>,
    cx: &App,
) -> impl IntoElement {
    let state = state_entity.read(cx);
    let selected_res = state.selected_resolution;
    let frame_seed = state.frame_seed;

    SectionCard::new(
        "05 · Wiwitool Domain Controls",
        "DisjointSelector, Reactive ImageRamp & RangeSlider with live \
         Allium.JPG preview (Cmd/Ctrl+Z Undo & Redo), Frame & WaveformView",
    )
    .child(
        v_flex()
            .gap_5()
            .child(render_resolution_selector(
                selected_res,
                state_entity.clone(),
            ))
            .child(render_inspector_and_preview(theme, state_entity, cx))
            .child(render_frame_inspector(
                theme,
                &state.inspector.frame_select,
                &state.inspector.frame_color,
                frame_seed,
                state_entity.clone(),
                cx,
            ))
            .child(render_waveform_and_bulk(theme)),
    )
}

fn render_inspector_and_preview(
    theme: &WiwitoolTheme,
    state_entity: &Entity<ShowcaseState>,
    cx: &App,
) -> impl IntoElement {
    let state = state_entity.read(cx);
    let inspector = &state.inspector;
    let can_undo = inspector.can_undo();
    let can_redo = inspector.can_redo();
    let preview = inspector.live_preview.clone();

    h_flex()
        .w_full()
        .gap_5()
        .flex_wrap()
        .items_start()
        .child(
            v_flex()
                .w(px(340.0))
                .p(px(14.0))
                .gap(px(14.0))
                .rounded(px(12.0))
                .bg(theme.surface_subtle)
                .border_1()
                .border_color(theme.border_subtle)
                .child(inspector.brightness_ramp.clone())
                .child(inspector.contrast_ramp.clone())
                .child(inspector.pixelation_slider.clone()),
        )
        .child(render_live_preview_card(
            theme,
            preview,
            can_undo,
            can_redo,
            state_entity.clone(),
        ))
}

fn render_live_preview_card(
    theme: &WiwitoolTheme,
    preview: Option<Arc<Image>>,
    can_undo: bool,
    can_redo: bool,
    state_entity: Entity<ShowcaseState>,
) -> impl IntoElement {
    let undo_e = state_entity.clone();
    let redo_e = state_entity;

    v_flex()
        .p(px(14.0))
        .gap(px(10.0))
        .rounded(px(12.0))
        .bg(theme.surface_subtle)
        .border_1()
        .border_color(theme.border_subtle)
        .child(
            h_flex()
                .w(px(230.0))
                .items_center()
                .justify_between()
                .child(domain_label(theme, "LIVE PREVIEW"))
                .child(
                    h_flex()
                        .gap_1()
                        .child(
                            WiwitoolButton::new("preview-undo-btn")
                                .variant(WiwitoolButtonVariant::Secondary)
                                .size(Size::XSmall)
                                .disabled(!can_undo)
                                .icon(IconName::Undo)
                                .on_click(move |_, _, cx| {
                                    undo_e.update(cx, |s, cx| {
                                        s.inspector.undo(cx);
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(
                            WiwitoolButton::new("preview-redo-btn")
                                .variant(WiwitoolButtonVariant::Secondary)
                                .size(Size::XSmall)
                                .disabled(!can_redo)
                                .icon(IconName::Redo)
                                .on_click(move |_, _, cx| {
                                    redo_e.update(cx, |s, cx| {
                                        s.inspector.redo(cx);
                                        cx.notify();
                                    });
                                }),
                        ),
                ),
        )
        .child(
            div()
                .size(px(230.0))
                .rounded(px(8.0))
                .overflow_hidden()
                .border_1()
                .border_color(theme.border_default)
                .bg(rgb(0x1E1E1E))
                .children(
                    preview.map(|im| img(im).size_full().rounded(px(7.0))),
                ),
        )
}

fn render_resolution_selector(
    selected: usize,
    state_entity: Entity<ShowcaseState>,
) -> impl IntoElement {
    DisjointSelector::new("resolution-selector", RESOLUTIONS, selected)
        .label("RESOLUTION (DISJOINT VALUE SELECTOR)")
        .on_select(move |idx, _, cx| {
            state_entity.update(cx, |s, cx| {
                s.selected_resolution = idx;
                cx.notify();
            });
        })
}

fn render_frame_inspector(
    theme: &WiwitoolTheme,
    frame_select: &Entity<SelectState<Vec<&'static str>>>,
    frame_color: &Entity<ColorPickerState>,
    seed: u32,
    state_entity: Entity<ShowcaseState>,
    cx: &App,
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
        .child(Select::new(frame_select))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(colour_picker_pill(theme, frame_color, cx))
                .child(
                    WiwitoolButton::new("reroll-seed-btn")
                        .variant(WiwitoolButtonVariant::Secondary)
                        .size(Size::Small)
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

fn colour_picker_pill(
    theme: &WiwitoolTheme,
    frame_color: &Entity<ColorPickerState>,
    cx: &App,
) -> impl IntoElement {
    let hex_label = frame_color
        .read(cx)
        .value()
        .map(|c| {
            let rgba = c.to_rgb();
            format!(
                "#{:02X}{:02X}{:02X}",
                (rgba.r * 255.0).round() as u8,
                (rgba.g * 255.0).round() as u8,
                (rgba.b * 255.0).round() as u8,
            )
        })
        .unwrap_or_else(|| "None".to_owned());

    let click_color = frame_color.clone();

    h_flex()
        .id("frame-color-pill")
        .gap_2()
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(8.0))
        .bg(theme.main_bg)
        .border_1()
        .border_color(theme.border_default)
        .items_center()
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            click_color.update(cx, |s, cx| s.set_open(!s.is_open(), cx));
        })
        .child(
            div()
                .w(px(62.0))
                .text_xs()
                .font_family("Menlo")
                .text_color(theme.text_primary)
                .child(hex_label),
        )
        .child(ColorPicker::new(frame_color).xsmall())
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
                .child(WaveformView::new(WAVEFORM_BARS, 4..=20))
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            WiwitoolButton::new("bulk-mono")
                                .variant(WiwitoolButtonVariant::Secondary)
                                .size(Size::Small)
                                .label("Set All Mono"),
                        )
                        .child(
                            WiwitoolButton::new("bulk-export")
                                .variant(WiwitoolButtonVariant::Primary)
                                .size(Size::Small)
                                .icon(IconName::Download)
                                .label("Export Pack"),
                        ),
                ),
        )
}

fn domain_label(theme: &WiwitoolTheme, text: &'static str) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(theme.text_secondary)
        .child(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allium_thumbnail_encodes_with_engine() {
        let thumb = EngineImage::from_bytes(ALLIUM_JPG)
            .ok()
            .and_then(|im| im.crop_aspect(1, 1).ok())
            .and_then(|im| im.scale_nearest(80, 80).ok())
            .and_then(|im| encode_thumb(&im, 1.25, 20));
        assert!(thumb.is_some());
    }
}
