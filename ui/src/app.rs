//! Root application view connecting shell, theme switching, and showcase.

use gpui_kit::{
    App, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window, component::v_flex,
};

use crate::{
    Redo, Undo,
    shell::{
        ShellCallbacks, ShellProps, ShowcaseSection, render_shell,
        render_titlebar,
    },
    showcase::{ShowcaseState, render_showcase},
    theme::{ThemeId, WiwitoolTheme, apply_theme},
};

/// Top-level Wiwitool UI view.
pub struct WiwitoolApp {
    focus_handle: FocusHandle,
    sidebar_open: bool,
    active_section: ShowcaseSection,
    tree_expanded: [bool; 4],
    showcase: Entity<ShowcaseState>,
}

impl WiwitoolApp {
    /// Creates a new `WiwitoolApp` with default Light theme and open sidebar.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let showcase = ShowcaseState::new_entity(window, cx);

        Self {
            focus_handle,
            sidebar_open: true,
            active_section: ShowcaseSection::All,
            tree_expanded: [true, false, false, false],
            showcase,
        }
    }

    fn toggle_sidebar(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = cx.global::<WiwitoolTheme>().id.toggled();
        apply_theme(next, Some(window), cx);
        cx.notify();
    }

    fn select_section(
        &mut self,
        section: ShowcaseSection,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_section = section;
        cx.notify();
    }

    fn toggle_tree_group(
        &mut self,
        idx: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(flag) = self.tree_expanded.get_mut(idx) {
            *flag = !*flag;
            cx.notify();
        }
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        self.showcase.update(cx, |s, cx| {
            s.inspector.undo(cx);
            cx.notify();
        });
        cx.notify();
    }

    fn redo(&mut self, cx: &mut Context<Self>) {
        self.showcase.update(cx, |s, cx| {
            s.inspector.redo(cx);
            cx.notify();
        });
        cx.notify();
    }
}

impl Render for WiwitoolApp {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.global::<WiwitoolTheme>().clone();
        let on_toggle_sidebar_tb =
            cx.listener(|this, _, w, cx| this.toggle_sidebar(w, cx));
        let on_toggle_sidebar_sb =
            cx.listener(|this, _, w, cx| this.toggle_sidebar(w, cx));
        let on_toggle_theme =
            cx.listener(|this, _, w, cx| this.toggle_theme(w, cx));

        let nav_entity = cx.entity();
        let on_select_section =
            move |section: ShowcaseSection, w: &mut Window, cx: &mut App| {
                nav_entity.update(cx, |this, cx| {
                    this.select_section(section, w, cx);
                });
            };

        let tree_entity = cx.entity();
        let on_toggle_tree_group =
            move |idx: usize, w: &mut Window, cx: &mut App| {
                tree_entity.update(cx, |this, cx| {
                    this.toggle_tree_group(idx, w, cx);
                });
            };

        let main_content =
            render_showcase(&theme, self.active_section, &self.showcase, cx)
                .into_any_element();

        v_flex()
            .size_full()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.undo(cx)))
            .on_action(cx.listener(|this, _: &Redo, _, cx| this.redo(cx)))
            .bg(theme.canvas_bg)
            .child(render_titlebar(
                &theme,
                self.sidebar_open,
                move |w, cx| on_toggle_sidebar_tb(&(), w, cx),
                move |w, cx| on_toggle_theme(&(), w, cx),
            ))
            .child(render_shell(
                &theme,
                ShellProps {
                    sidebar_open: self.sidebar_open,
                    active_section: self.active_section,
                    tree_expanded: self.tree_expanded,
                },
                ShellCallbacks {
                    on_toggle_sidebar: move |w: &mut Window, cx: &mut App| {
                        on_toggle_sidebar_sb(&(), w, cx);
                    },
                    on_select_section,
                    on_toggle_tree_group,
                },
                main_content,
                window,
                cx,
            ))
    }
}

/// Initializes the default Wiwitool theme on app startup.
pub fn init_app_theme(cx: &mut App) {
    apply_theme(ThemeId::WiwitoolLight, None, cx);
}
