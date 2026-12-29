//! Compact window header and centered review flow for the virtual installer.
use super::{Page, Wizard};
use bd_gui::{
    Icon, Role, canvas_bg, color, drag_spacer, header_window_buttons, icon_view, keyboard_group,
    resize_grips, row, titlebar_shell,
};
use gpui::{Context, Window, div, prelude::*, px};

impl gpui::Render for Wizard {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let client = matches!(w.window_decorations(), gpui::Decorations::Client { .. });
        let step = match self.page {
            Page::Target => "1 of 4",
            Page::Configuration => "2 of 4",
            Page::Review => "3 of 4",
            Page::Result => "4 of 4",
        };
        let chrome = titlebar_shell()
            .child(
                row()
                    .h_full()
                    .gap_2()
                    .px_2()
                    .child(icon_view(Icon::Settings, 18., Role::Accent))
                    .child("Vesper Installer · Virtual only")
                    .when(client, |d| {
                        d.on_mouse_down(gpui::MouseButton::Left, |e, w, _| {
                            if e.click_count == 2 {
                                w.zoom_window()
                            } else {
                                w.start_window_move()
                            }
                        })
                        .on_mouse_down(gpui::MouseButton::Right, |e, w, _| {
                            w.show_window_menu(e.position)
                        })
                    }),
            )
            .child(drag_spacer(client))
            .child(div().text_color(color(Role::Muted)).child(step))
            .child(header_window_buttons(
                w,
                cx.listener(|v, _, w, _| {
                    if !v.busy {
                        w.remove_window();
                    }
                }),
            ));
        let page = match self.page {
            Page::Target => self.target_page(cx),
            Page::Configuration => self.config_page(cx),
            Page::Review => self.review_page(cx),
            Page::Result => self.result_page(cx),
        };
        keyboard_group(div().relative())
            .size_full()
            .flex()
            .flex_col()
            .bg(canvas_bg())
            .text_color(color(Role::Body))
            .text_size(bd_gui::TypeScale::md())
            .child(chrome)
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .p_5()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(900.))
                            .mx_auto()
                            .child(
                                div()
                                    .text_size(bd_gui::TypeScale::sm())
                                    .text_color(color(Role::Accent))
                                    .mb_4()
                                    .child(
                                        "Development only. No physical disk or OS installation.",
                                    ),
                            )
                            .child(page),
                    ),
            )
            .child(
                row().px_4().py_2().child(
                    div()
                        .flex_1()
                        .text_color(color(Role::Muted))
                        .text_size(bd_gui::TypeScale::sm())
                        .child(self.status.clone()),
                ),
            )
            .children(resize_grips(w))
    }
}
