//! Wiwitool button presets wrapping `gpui_kit::component::button::Button`.

use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Styled,
    Window,
    assets::IconName,
    component::{
        Disableable as _, Sizable as _, Size,
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
    },
    px,
};

use crate::theme::WiwitoolTheme;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Visual variants defined in the Wiwitool design system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WiwitoolButtonVariant {
    #[default]
    Primary,
    Secondary,
    Transparent,
    Active,
    Destructive,
}

/// Reusable button configured with Wiwitool design-system variants.
#[derive(IntoElement)]
pub struct WiwitoolButton {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<IconName>,
    variant: WiwitoolButtonVariant,
    size: Size,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl WiwitoolButton {
    /// Creates a new button with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            variant: WiwitoolButtonVariant::Primary,
            size: Size::Medium,
            disabled: false,
            on_click: None,
        }
    }

    /// Sets the text label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the leading or icon-only icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the Wiwitool visual variant.
    pub fn variant(mut self, variant: WiwitoolButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size (`Small`, `Medium`, `Large`).
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Marks the button as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for WiwitoolButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let is_icon_only = self.label.is_none() && self.icon.is_some();
        let mut btn = Button::new(self.id)
            .with_size(self.size)
            .disabled(self.disabled);

        if self.size == Size::Large {
            btn = if is_icon_only {
                btn.size(px(44.0))
            } else {
                btn.h(px(42.0)).px(px(18.0)).text_sm()
            };
        }

        if let Some(label) = self.label {
            btn = btn.label(label);
        }
        if let Some(icon) = self.icon {
            btn = btn.icon(icon);
        }
        if let Some(handler) = self.on_click {
            btn = btn.on_click(move |ev, window, cx| handler(ev, window, cx));
        }

        match self.variant {
            WiwitoolButtonVariant::Primary => btn.primary(),
            WiwitoolButtonVariant::Secondary => btn.secondary(),
            WiwitoolButtonVariant::Transparent => btn.ghost(),
            WiwitoolButtonVariant::Destructive => btn.danger(),
            WiwitoolButtonVariant::Active => {
                let active_style = ButtonCustomVariant::new(cx)
                    .color(theme.accent_select)
                    .foreground(theme.text_primary)
                    .hover(theme.accent_active.opacity(0.35))
                    .active(theme.accent_active.opacity(0.55));
                btn.custom(active_style)
            }
        }
    }
}
