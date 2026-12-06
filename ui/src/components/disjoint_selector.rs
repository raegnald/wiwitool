//! Segmented pill selector component (`DisjointSelector`).

use std::rc::Rc;

use gpui_kit::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Window,
    component::{h_flex, v_flex},
    div, px,
};

use crate::theme::WiwitoolTheme;

type SelectHandler = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// Pill-shaped segmented option selector with clean rounded end-caps.
#[derive(IntoElement)]
pub struct DisjointSelector {
    id: ElementId,
    label: Option<SharedString>,
    options: Vec<SharedString>,
    selected: usize,
    on_select: Option<SelectHandler>,
}

impl DisjointSelector {
    /// Creates a new `DisjointSelector` for `options` with `selected` index.
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: None,
            options: options.into_iter().map(Into::into).collect(),
            selected,
            on_select: None,
        }
    }

    /// Sets an uppercase section label above the pill.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Registers a selection callback receiving the clicked option index.
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for DisjointSelector {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>();
        let len = self.options.len();
        let on_select = self.on_select.map(Rc::new);

        let pill = h_flex()
            .rounded_full()
            .bg(theme.main_bg)
            .border_1()
            .border_color(theme.border_default)
            .overflow_hidden()
            .children(self.options.into_iter().enumerate().map(
                |(idx, opt)| {
                    render_option(
                        theme,
                        OptionProps {
                            base_id: &self.id,
                            idx,
                            len,
                            label: opt,
                            is_active: idx == self.selected,
                        },
                        on_select.clone(),
                    )
                },
            ));

        let mut col = v_flex().gap_2();
        if let Some(label) = self.label {
            col = col.child(
                div()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(theme.text_secondary)
                    .child(label),
            );
        }
        col.child(pill)
    }
}

struct OptionProps<'a> {
    base_id: &'a ElementId,
    idx: usize,
    len: usize,
    label: SharedString,
    is_active: bool,
}

fn render_option(
    theme: &WiwitoolTheme,
    props: OptionProps<'_>,
    on_select: Option<Rc<SelectHandler>>,
) -> impl IntoElement {
    let bg = if props.is_active {
        theme.border_subtle
    } else {
        theme.main_bg
    };
    let fg = if props.is_active {
        theme.text_primary
    } else {
        theme.text_secondary
    };

    let idx = props.idx;
    let mut cell = div()
        .id((props.base_id.clone(), format!("{idx}")))
        .px(px(14.0))
        .py(px(8.0))
        .bg(bg)
        .border_r_1()
        .border_color(theme.border_subtle)
        .cursor_pointer()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(fg);

    if idx == 0 {
        cell = cell.rounded_l_full();
    }
    if idx + 1 == props.len {
        cell = cell.rounded_r_full();
    }
    if let Some(cb) = on_select {
        cell = cell.on_click(move |_, w, cx| cb(idx, w, cx));
    }
    cell.child(props.label)
}
