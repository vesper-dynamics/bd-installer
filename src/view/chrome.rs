use super::{Page, Wizard};
use bd_gui::{
    Icon, Role, canvas_bg, col, color, divider_h, drag_spacer, icon_button, icon_view,
    keyboard_group, resize_grips, row, titlebar_shell,
};
use gpui::{Context, Window, div, prelude::*, px};

impl gpui::Render for Wizard {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let client = matches!(w.window_decorations(), gpui::Decorations::Client { .. });
        let controls = w.window_controls();
        let maximized = w.is_maximized();
        let chrome = titlebar_shell()
            .child(
                row()
                    .h_full()
                    .gap_2()
                    .px_2()
                    .child(icon_view(Icon::Settings, 18., Role::Accent))
                    .child("Vesper Linux Installer · Development")
                    .when(client, |d| {
                        d.on_mouse_down(gpui::MouseButton::Left, |e, w, _| {
                            if e.click_count == 2 {
                                w.zoom_window()
                            } else {
                                w.start_window_move()
                            }
                        })
                    }),
            )
            .child(drag_spacer(client))
            .when(client, |d| {
                d.when(controls.minimize, |d| {
                    d.child(
                        icon_button("min", Icon::Minimize, "Minimize", false)
                            .on_click(|_, w, _| w.minimize_window()),
                    )
                })
                .when(controls.maximize, |d| {
                    d.child(
                        icon_button(
                            "max",
                            if maximized {
                                Icon::Restore
                            } else {
                                Icon::Maximize
                            },
                            "Maximize or restore",
                            false,
                        )
                        .on_click(|_, w, _| w.zoom_window()),
                    )
                })
                .child(
                    icon_button("close", Icon::Close, "Close", false).on_click(cx.listener(
                        |v, _, w, _| {
                            if !v.busy {
                                w.remove_window();
                            }
                        },
                    )),
                )
            });
        let steps = [
            (Page::Target, "01", "Virtual target"),
            (Page::Configuration, "02", "Configuration"),
            (Page::Review, "03", "Plan & confirm"),
            (Page::Result, "04", "Verification"),
        ];
        let sidebar = col()
            .gap_3()
            .p_4()
            .w(px(218.))
            .flex_none()
            .bg(color(Role::Panel))
            .child(
                div()
                    .text_size(bd_gui::TypeScale::sm())
                    .text_color(color(Role::Muted))
                    .child("DEVELOPMENT INSTALLER"),
            )
            .child(
                div()
                    .text_size(bd_gui::TypeScale::xl())
                    .text_color(color(Role::Accent))
                    .child("Vesper Linux"),
            )
            .children(steps.into_iter().map(|(p, n, name)| {
                row()
                    .gap_2()
                    .p_2()
                    .rounded_md()
                    .when(self.page == p, |d| d.bg(color(Role::Focus)))
                    .child(div().text_color(color(Role::Muted)).child(n))
                    .child(name)
            }))
            .child(
                div()
                    .mt_auto()
                    .text_size(bd_gui::TypeScale::sm())
                    .text_color(color(Role::Muted))
                    .child("Virtual disks only. No partition or bootloader access."),
            );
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
            .child(divider_h())
            .child(
                div().flex().flex_1().min_h(px(0.)).child(sidebar).child(
                    div()
                        .id("content")
                        .flex_1()
                        .min_w(px(0.))
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .p_5()
                        .child(page),
                ),
            )
            .child(divider_h())
            .child(
                row()
                    .p_2()
                    .gap_3()
                    .justify_between()
                    .child(
                        div()
                            .flex_1()
                            .text_color(color(Role::Muted))
                            .text_size(bd_gui::TypeScale::sm())
                            .child(self.status.clone()),
                    )
                    .child(
                        div()
                            .text_color(color(Role::Accent))
                            .text_size(bd_gui::TypeScale::sm())
                            .child("NO HOST INSTALL"),
                    ),
            )
            .children(resize_grips(w))
    }
}
