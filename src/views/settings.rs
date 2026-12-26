use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    kbd::Kbd,
    switch::Switch,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::StillApp;
use crate::ui;

impl StillApp {
    pub(crate) fn render_settings(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();

        let header_action = ui::pill("Changes apply instantly", theme.primary);

        let appearance = ui::card(&theme)
            .p(px(22.))
            .child(
                v_flex()
                    .gap(px(18.))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_4()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_size(px(19.)).font_semibold().child("Appearance"))
                                    .child(div().text_xs().text_color(theme.muted_foreground).child("The whole window follows the Still palette. No restart needed.")),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Button::new("settings-light")
                                            .outline()
                                            .icon(IconName::Sun)
                                            .label("Light")
                                            .selected(!self.dark)
                                            .on_click(cx.listener(|this, _, window, cx| this.set_dark(false, window, cx))),
                                    )
                                    .child(
                                        Button::new("settings-dark")
                                            .outline()
                                            .icon(IconName::Moon)
                                            .label("Dark")
                                            .selected(self.dark)
                                            .on_click(cx.listener(|this, _, window, cx| this.set_dark(true, window, cx))),
                                    ),
                            ),
                    )
                    .child(div().h(px(1.)).w_full().bg(theme.border))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_4()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().text_sm().font_medium().child("Session length"))
                                    .child(div().text_xs().text_color(theme.muted_foreground).child("Used for the next block. Existing timer progress is kept until you reset it.")),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Button::new("settings-preset-25")
                                            .small()
                                            .label("25 min")
                                            .when(self.preset_minutes == 25, |button| button.primary())
                                            .when(self.preset_minutes != 25, |button| button.outline())
                                            .on_click(cx.listener(|this, _, _, cx| this.choose_preset(25, cx))),
                                    )
                                    .child(
                                        Button::new("settings-preset-50")
                                            .small()
                                            .label("50 min")
                                            .when(self.preset_minutes == 50, |button| button.primary())
                                            .when(self.preset_minutes != 50, |button| button.outline())
                                            .on_click(cx.listener(|this, _, _, cx| this.choose_preset(50, cx))),
                                    ),
                            ),
                    )
                    .child(div().h(px(1.)).w_full().bg(theme.border))
                    .child(setting_switch_row(
                        &theme,
                        "Auto-start breaks",
                        "A five-minute pause lands right after a completed focus block.",
                        Switch::new("settings-auto-breaks")
                            .small()
                            .checked(self.auto_breaks)
                            .accessibility_label("Auto-start breaks")
                            .on_change(cx.listener(|this, checked, _, cx| { this.auto_breaks = *checked; cx.notify(); })),
                    ))
                    .child(setting_switch_row(
                        &theme,
                        "Gentle reminders",
                        "One quiet nudge when a new block is ready. Never during focus.",
                        Switch::new("settings-reminders")
                            .small()
                            .checked(self.gentle_reminders)
                            .accessibility_label("Gentle reminders")
                            .on_change(cx.listener(|this, checked, _, cx| { this.gentle_reminders = *checked; cx.notify(); })),
                    ))
                    .child(setting_switch_row(
                        &theme,
                        "Ambient tick",
                        "A soft sound at the end of a block. Off by default in this demo.",
                        Switch::new("settings-sound")
                            .small()
                            .checked(self.sound_on)
                            .accessibility_label("Ambient tick")
                            .on_change(cx.listener(|this, checked, _, cx| { this.sound_on = *checked; cx.notify(); })),
                    )),
            );

        let shortcuts = ui::card(&theme).p(px(22.)).child(
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_size(px(19.))
                        .font_semibold()
                        .child("Keyboard shortcuts"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child("Small keys, less reaching for the mouse."),
                )
                .child(
                    div()
                        .pt_2()
                        .child(shortcut_row(&theme, "Open the command palette", "⌘ K")),
                )
                .child(shortcut_row(
                    &theme,
                    "Collapse or expand the sidebar",
                    "⌘ B",
                ))
                .child(shortcut_row(&theme, "Switch light and dark", "⌘ ⇧ T"))
                .child(shortcut_row(&theme, "Go to Today", "⌘ 1"))
                .child(shortcut_row(&theme, "Go to Insights", "⌘ 2"))
                .child(shortcut_row(&theme, "Go to Components", "⌘ 3"))
                .child(shortcut_row(&theme, "Go to Settings", "⌘ 4"))
                .child(shortcut_row(&theme, "Add a task", "⌘ N")),
        );

        let fresh = ui::card(&theme)
            .flex_1()
            .min_w(px(0.))
            .p(px(22.))
            .child(
                v_flex()
                    .gap_3()
                    .child(div().text_size(px(19.)).font_semibold().child("Start fresh"))
                    .child(div().text_xs().text_color(theme.muted_foreground).child("Restore the original tasks, timer and sample numbers. Your place in the demo is cleared."))
                    .child(
                        Button::new("settings-reset")
                            .danger()
                            .outline()
                            .small()
                            .icon(IconName::RotateCw)
                            .label("Reset sample data")
                            .on_click(cx.listener(|this, _, window, cx| this.open_reset_dialog(window, cx))),
                    ),
            );

        let about = ui::card(&theme)
            .flex_1()
            .min_w(px(0.))
            .p(px(22.))
            .child(
                h_flex()
                    .gap_3()
                    .items_start()
                    .child(
                        div()
                            .size(px(46.))
                            .flex_shrink_0()
                            .rounded(px(14.))
                            .bg(theme.primary)
                            .text_color(theme.primary_foreground)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Icon::new(IconName::Asterisk).size(px(24.))),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap_1()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(div().text_size(px(19.)).font_semibold().child("Still"))
                                    .child(ui::pill("v0.1.0", theme.muted_foreground)),
                            )
                            .child(div().text_xs().text_color(theme.muted_foreground).child("A local-first GPUI showcase, inspired by the restraint of Linear, Raycast and Zed."))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .pt_1()
                                    .child(Button::new("settings-stack").ghost().xsmall().label("Meet the stack").on_click(|_, window, cx| {
                                        window.open_dialog(cx, |dialog, _, _| {
                                            dialog.title("Under the hood").w(px(480.))
                                                .child(v_flex().gap_2().child("Still is a native desktop app written in Rust.").child("GPUI renders every pixel on the GPU; GPUI Kit adds themed components, motion and overlay behavior.").child("The bundled Still theme stays in the project, so the look is yours to change."))
                                                .footer(h_flex().justify_end().child(Button::new("settings-stack-close").primary().label("Close").on_click(|_, window, cx| window.close_dialog(cx))))
                                        });
                                    }))
                                    .child(div().text_xs().text_color(theme.muted_foreground).child("GPUI 0.3 · GPUI Kit 1.0 · Rust 2024")),
                            ),
                    ),
            );

        v_flex()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .child(ui::page_header(
                &theme,
                "SETTINGS · LOCAL WORKSPACE",
                "Make Still feel like yours.",
                "A few preferences, applied instantly. Everything stays private on this Mac.",
                header_action,
            ))
            .child(appearance)
            .child(shortcuts)
            .child(h_flex().gap_4().items_stretch().child(fresh).child(about))
            .into_any_element()
    }
}

fn setting_switch_row(
    theme: &Theme,
    title: &'static str,
    hint: &'static str,
    control: impl IntoElement,
) -> Div {
    h_flex()
        .justify_between()
        .items_center()
        .gap_4()
        .child(
            v_flex()
                .gap_1()
                .child(div().text_sm().font_medium().child(title))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(hint),
                ),
        )
        .child(control)
}

fn shortcut_row(_theme: &Theme, label: &'static str, keys: &'static str) -> Div {
    h_flex()
        .justify_between()
        .items_center()
        .gap_4()
        .py(px(5.))
        .child(div().text_sm().child(label))
        .child(Kbd::label(keys))
}
