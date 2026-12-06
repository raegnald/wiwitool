//! Reusable confirmation modal dialog helper.

use std::rc::Rc;

use gpui_kit::{
    App, ParentElement, SharedString, Styled, Window,
    component::{Size, WindowExt as _, h_flex},
};

use super::button::{WiwitoolButton, WiwitoolButtonVariant};

/// Options for opening a confirmation modal dialog.
pub struct ConfirmDialogOptions {
    pub title: SharedString,
    pub message: SharedString,
    pub confirm_label: SharedString,
    pub destructive: bool,
}

/// Opens a confirmation modal with Cancel and Confirm/Danger actions.
pub fn open_confirm_dialog(
    window: &mut Window,
    cx: &mut App,
    opts: ConfirmDialogOptions,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
) {
    let title = opts.title;
    let message = opts.message;
    let confirm_label = opts.confirm_label;
    let confirm_variant = if opts.destructive {
        WiwitoolButtonVariant::Destructive
    } else {
        WiwitoolButtonVariant::Primary
    };
    let on_confirm = Rc::new(on_confirm);

    window.open_dialog(cx, move |dialog, _, _| {
        let cb = on_confirm.clone();
        dialog.title(title.clone()).child(message.clone()).footer(
            h_flex()
                .w_full()
                .gap_2()
                .justify_end()
                .child(
                    WiwitoolButton::new("modal-cancel")
                        .variant(WiwitoolButtonVariant::Transparent)
                        .size(Size::Small)
                        .label("Cancel")
                        .on_click(|_, window, cx| {
                            window.close_dialog(cx);
                        }),
                )
                .child(
                    WiwitoolButton::new("modal-confirm")
                        .variant(confirm_variant)
                        .size(Size::Small)
                        .label(confirm_label.clone())
                        .on_click(move |_, window, cx| {
                            cb(window, cx);
                            window.close_dialog(cx);
                        }),
                ),
        )
    });
}
