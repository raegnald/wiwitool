//! Configurable runtime-switchable theme system for Wiwitool UI.

use gpui_kit::{
    Anchor, App, Global, Hsla, Pixels, Window,
    base::Edges,
    component::{Theme, ThemeMode, ThemeToken},
    px, rgb,
};

/// Available built-in themes, extensible with custom themes in the future.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeId {
    #[default]
    WiwitoolLight,
    WiwitoolDark,
}

impl ThemeId {
    /// Human-readable label shown in the theme switcher.
    pub fn label(self) -> &'static str {
        match self {
            Self::WiwitoolLight => "Wiwitool Light",
            Self::WiwitoolDark => "Wiwitool Dark",
        }
    }

    /// Toggles between the built-in Light and Dark themes.
    pub fn toggled(self) -> Self {
        match self {
            Self::WiwitoolLight => Self::WiwitoolDark,
            Self::WiwitoolDark => Self::WiwitoolLight,
        }
    }

    /// Corresponding `gpui-component` mode.
    fn mode(self) -> ThemeMode {
        match self {
            Self::WiwitoolLight => ThemeMode::Light,
            Self::WiwitoolDark => ThemeMode::Dark,
        }
    }
}

/// Wiwitool-specific design tokens stored as a GPUI `Global`.
#[derive(Debug, Clone)]
pub struct WiwitoolTheme {
    pub id: ThemeId,
    pub canvas_bg: Hsla,
    pub sidebar_bg: Hsla,
    pub main_bg: Hsla,
    pub surface_subtle: Hsla,
    pub control_bg: Hsla,
    pub panel_border: Hsla,
    pub border_default: Hsla,
    pub border_subtle: Hsla,
    pub accent_primary: Hsla,
    pub accent_hover: Hsla,
    pub accent_active: Hsla,
    pub accent_select: Hsla,
    pub accent_deep: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub danger_solid: Hsla,
    pub danger_bg: Hsla,
    pub danger_text: Hsla,
    pub warning_solid: Hsla,
    pub warning_bg: Hsla,
    pub info_bg: Hsla,
    pub panel_radius: Pixels,
    pub control_radius: Pixels,
}

impl Global for WiwitoolTheme {}

impl Default for WiwitoolTheme {
    fn default() -> Self {
        Self::for_id(ThemeId::WiwitoolLight)
    }
}

impl WiwitoolTheme {
    /// Builds a theme preset for the given `ThemeId`.
    pub fn for_id(id: ThemeId) -> Self {
        match id {
            ThemeId::WiwitoolLight => Self::light(),
            ThemeId::WiwitoolDark => Self::dark(),
        }
    }

    /// Default Wiwitool Light theme matching Figma `01.2 — Color System`.
    pub fn light() -> Self {
        Self {
            id: ThemeId::WiwitoolLight,
            canvas_bg: hex(0xFFFF80),
            sidebar_bg: hex(0xFFFFFF),
            main_bg: hex(0xFFFFFF),
            surface_subtle: hex(0xFAFAFA),
            control_bg: hex(0xF9F9F9),
            panel_border: hex(0x6366F1),
            border_default: hex(0xCCCCCC),
            border_subtle: hex(0xE3E3E3),
            accent_primary: hex(0x646CFF),
            accent_hover: hex(0x747BFF),
            accent_active: hex(0xA0A5FF),
            accent_select: hex(0xEDEFFF),
            accent_deep: hex(0x1C27FF),
            text_primary: hex(0x213547),
            text_secondary: hex(0x666666),
            text_muted: hex(0x888888),
            danger_solid: hex(0xB91C1C),
            danger_bg: hex(0xFCEDED),
            danger_text: hex(0x662525),
            warning_solid: hex(0xFF9800),
            warning_bg: hex(0xFFF7E6),
            info_bg: hex(0xEDEFFF),
            panel_radius: px(16.0),
            control_radius: px(8.0),
        }
    }

    /// Wiwitool Dark theme for runtime theme-switching validation.
    pub fn dark() -> Self {
        Self {
            id: ThemeId::WiwitoolDark,
            canvas_bg: hex(0x242424),
            sidebar_bg: hex(0x292929),
            main_bg: hex(0x292929),
            surface_subtle: hex(0x303030),
            control_bg: hex(0x363636),
            panel_border: hex(0x6366F1),
            border_default: hex(0x484848),
            border_subtle: hex(0x3C3C3C),
            accent_primary: hex(0x646CFF),
            accent_hover: hex(0x747BFF),
            accent_active: hex(0xA0A5FF),
            accent_select: hex(0x2E3158),
            accent_deep: hex(0xA0A5FF),
            text_primary: hex(0xEEEEEE),
            text_secondary: hex(0xAAAAAA),
            text_muted: hex(0x888888),
            danger_solid: hex(0xB91C1C),
            danger_bg: hex(0x3D1F1F),
            danger_text: hex(0xFCA5A5),
            warning_solid: hex(0xFF9800),
            warning_bg: hex(0x3D2E14),
            info_bg: hex(0x242848),
            panel_radius: px(16.0),
            control_radius: px(8.0),
        }
    }
}

/// Applies `id` to both `WiwitoolTheme` and `gpui_kit::component::Theme`.
pub fn apply_theme(id: ThemeId, window: Option<&mut Window>, cx: &mut App) {
    let wwt = WiwitoolTheme::for_id(id);
    Theme::change(id.mode(), window, cx);

    let kit_theme = Theme::global_mut(cx);
    sync_kit_colors(kit_theme, &wwt);
    sync_kit_layout(kit_theme);

    cx.set_global(wwt);
    cx.refresh_windows();
}

fn sync_kit_colors(kit: &mut Theme, wwt: &WiwitoolTheme) {
    kit.colors.background = wwt.main_bg;
    kit.colors.foreground = wwt.text_primary;
    kit.colors.border = wwt.border_default;
    kit.colors.input = wwt.border_default;
    kit.colors.ring = wwt.accent_primary;
    kit.colors.primary = wwt.accent_primary;
    kit.colors.primary_hover = wwt.accent_hover;
    kit.colors.primary_active = wwt.accent_deep;
    kit.colors.primary_foreground = hex(0xFFFFFF);
    kit.colors.button_primary = wwt.accent_primary;
    kit.colors.button_primary_hover = wwt.accent_hover;
    kit.colors.button_primary_active = wwt.accent_deep;
    kit.colors.button_primary_foreground = hex(0xFFFFFF);
    kit.colors.secondary = wwt.control_bg;
    kit.colors.secondary_hover = wwt.surface_subtle;
    kit.colors.secondary_foreground = wwt.text_primary;
    kit.colors.button_secondary = wwt.control_bg;
    kit.colors.button_secondary_hover = wwt.surface_subtle;
    kit.colors.button_secondary_foreground = wwt.text_primary;
    kit.colors.danger = wwt.danger_solid;
    kit.colors.danger_hover = hex(0x991B1B);
    kit.colors.danger_active = hex(0x7F1D1D);
    kit.colors.danger_foreground = hex(0xFFFFFF);
    kit.colors.button_danger = wwt.danger_solid;
    kit.colors.button_danger_hover = hex(0x991B1B);
    kit.colors.button_danger_active = hex(0x7F1D1D);
    kit.colors.button_danger_foreground = hex(0xFFFFFF);
    kit.colors.info = wwt.accent_primary;
    kit.colors.info_foreground = hex(0xFFFFFF);
    kit.colors.warning = wwt.warning_solid;
    kit.colors.warning_foreground = hex(0xFFFFFF);
    kit.colors.accent = wwt.accent_select;
    kit.colors.accent_foreground = wwt.text_primary;
    kit.colors.muted = wwt.surface_subtle;
    kit.colors.muted_foreground = wwt.text_muted;
    kit.colors.list = wwt.main_bg;
    kit.colors.list_hover = wwt.surface_subtle;
    kit.colors.list_active = wwt.accent_select;
    kit.colors.list_active_border = wwt.accent_primary;
    kit.colors.sidebar = wwt.sidebar_bg;
    kit.colors.sidebar_border = wwt.panel_border;
    kit.colors.sidebar_foreground = wwt.text_primary;
    kit.colors.title_bar = wwt.canvas_bg;
    kit.colors.title_bar_border = wwt.canvas_bg;
    kit.colors.slider_bar = wwt.accent_primary;
    kit.colors.slider_thumb = hex(0xFFFFFF);
    kit.colors.switch = wwt.accent_primary;
    kit.colors.popover = wwt.main_bg;
    kit.colors.popover_foreground = wwt.text_primary;

    kit.tokens.primary = ThemeToken::from(wwt.accent_primary);
    kit.tokens.button_primary = ThemeToken::from(wwt.accent_primary);
    kit.tokens.button_primary_hover = ThemeToken::from(wwt.accent_hover);
    kit.tokens.button_primary_active = ThemeToken::from(wwt.accent_deep);
    kit.tokens.button_primary_foreground = ThemeToken::from(hex(0xFFFFFF));
    kit.tokens.danger = ThemeToken::from(wwt.danger_solid);
    kit.tokens.button_danger = ThemeToken::from(wwt.danger_solid);
    kit.tokens.button_danger_hover = ThemeToken::from(hex(0x991B1B));
    kit.tokens.button_danger_active = ThemeToken::from(hex(0x7F1D1D));
    kit.tokens.button_danger_foreground = ThemeToken::from(hex(0xFFFFFF));
}

fn sync_kit_layout(kit: &mut Theme) {
    kit.radius = px(8.0);
    kit.radius_lg = px(12.0);
    kit.notification.placement = Anchor::BottomRight;
    kit.notification.margins = Edges {
        top: px(16.0),
        right: px(28.0),
        bottom: px(28.0),
        left: px(16.0),
    };
}

/// Converts a 24-bit RGB hex literal (`0xRRGGBB`) into `Hsla`.
pub fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_id_toggles_between_light_and_dark() {
        assert_eq!(ThemeId::WiwitoolLight.toggled(), ThemeId::WiwitoolDark);
        assert_eq!(ThemeId::WiwitoolDark.toggled(), ThemeId::WiwitoolLight);
    }

    #[test]
    fn light_theme_uses_wiwitool_yellow_canvas_and_indigo_border() {
        let light = WiwitoolTheme::light();
        assert_eq!(light.canvas_bg, hex(0xFFFF80));
        assert_eq!(light.sidebar_bg, hex(0xFFFFFF));
        assert_eq!(light.main_bg, hex(0xFFFFFF));
        assert_eq!(light.panel_border, hex(0x6366F1));
        assert_ne!(light.canvas_bg, light.sidebar_bg);
    }

    #[test]
    fn dark_theme_differs_from_light_theme() {
        let light = WiwitoolTheme::light();
        let dark = WiwitoolTheme::dark();
        assert_ne!(light.canvas_bg, dark.canvas_bg);
        assert_ne!(light.sidebar_bg, dark.sidebar_bg);
        assert_ne!(light.main_bg, dark.main_bg);
    }
}
