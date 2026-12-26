use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::Input,
    kbd::Kbd,
    progress::Progress,
    radio::RadioGroup,
    switch::Switch,
};
use gpui_kit::*;

use crate::app::StillApp;
use crate::ui;

impl StillApp {
    pub(crate) fn render_components(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();

        v_flex()
            .id("components-scroll")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .child(ui::page_header(
                &theme,
                "COMPONENTS · GPUI KIT 1.0",
                "A small kit, composed well.",
                "Every control below is live. Change the theme and watch the same components follow.",
                ui::pill("Rust + GPUI Kit", theme.primary),
            ))
            .child(
                h_flex()
                    .gap_4()
                    .items_start()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap_4()
                            .child(buttons_card(self, &theme, cx))
                            .child(input_card(self, &theme, cx))
                            .child(progress_card(&theme)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap_4()
                            .child(choices_card(self, &theme, cx))
                            .child(overlays_card(&theme, cx))
                            .child(colors_card(&theme)),
                    ),
            )
            .into_any_element()
    }
}

fn kit_card(
    theme: &Theme,
    title: &'static str,
    hint: &'static str,
    body: impl IntoElement,
) -> AnyElement {
    ui::card(theme)
        .p(px(22.))
        .child(
            v_flex()
                .gap_3()
                .child(div().text_size(px(19.)).font_semibold().child(title))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(hint),
                )
                .child(body),
        )
        .into_any_element()
}

fn buttons_card(app: &StillApp, theme: &Theme, cx: &mut Context<StillApp>) -> AnyElement {
    let body = v_flex()
        .gap_2()
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .items_center()
                .child(
                    Button::new("kit-primary")
                        .primary()
                        .label("Primary")
                        .icon(IconName::Check)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.last_action = "Primary · the clear next step".into();
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("kit-secondary")
                        .label("Secondary")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.last_action = "Secondary · a supporting action".into();
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("kit-outline")
                        .outline()
                        .label("Outline")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.last_action = "Outline · a quieter choice".into();
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("kit-ghost")
                        .ghost()
                        .label("Ghost")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.last_action = "Ghost · present, not loud".into();
                            cx.notify();
                        })),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .pt_1()
                .child(div().size(px(6.)).rounded_full().bg(theme.primary))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!("Last action · {}", app.last_action)),
                ),
        );

    kit_card(
        theme,
        "Buttons",
        "Quiet by default; confident when it matters.",
        body,
    )
}

fn input_card(app: &StillApp, theme: &Theme, cx: &mut Context<StillApp>) -> AnyElement {
    let preview = if app.playground_text.is_empty() {
        "Nothing typed yet — try it.".to_string()
    } else {
        format!("“{}”", app.playground_text)
    };
    let count = app.playground_text.chars().count();
    let body = v_flex()
        .gap_2()
        .child(
            Input::new(&app.playground_input)
                .cleanable(true)
                .prefix(Icon::new(IconName::Asterisk).size(px(14.)))
                .w_full(),
        )
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(preview),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!("{count} chars")),
                )
                .child(
                    Button::new("kit-clear-input")
                        .ghost()
                        .xsmall()
                        .label("Clear")
                        .on_click(cx.listener(|this, _, window, cx| {
                            let input = this.playground_input.clone();
                            input.update(cx, |state, cx| state.set_value("", window, cx));
                            this.playground_text = "".into();
                            cx.notify();
                        })),
                ),
        );
    kit_card(
        theme,
        "Text input",
        "Controlled by an entity, with change events flowing back to the view.",
        body,
    )
}

fn progress_card(theme: &Theme) -> AnyElement {
    let body = v_flex()
        .gap_3()
        .child(meter(theme, "Weekly intention", 72., theme.primary))
        .child(meter(theme, "Wind-down routine", 38., theme.chart_2))
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .items_center()
                .child(ui::pill("Design", theme.chart_1))
                .child(ui::pill("In progress", theme.chart_2))
                .child(ui::pill("Shipped", theme.success))
                .child(ui::pill("Backlog", theme.muted_foreground))
                .child(ui::pill("Urgent", theme.danger)),
        );
    kit_card(
        theme,
        "Progress & status",
        "A little color, used only where it means something.",
        body,
    )
}

fn meter(theme: &Theme, label: &'static str, value: f32, color: Hsla) -> AnyElement {
    v_flex()
        .gap_1()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(div().text_xs().child(label))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!("{value:.0}%")),
                ),
        )
        .child(
            Progress::new(if label == "Weekly intention" {
                "kit-progress-weekly"
            } else {
                "kit-progress-winddown"
            })
            .value(value)
            .small()
            .color(color)
            .w_full(),
        )
        .into_any_element()
}

fn choices_card(app: &StillApp, theme: &Theme, cx: &mut Context<StillApp>) -> AnyElement {
    let selected_mood = match app.playground_radio {
        Some(0) => "Soft focus",
        Some(1) => "Deep focus",
        Some(2) => "Silent",
        _ => "Not set",
    };
    let body = v_flex()
        .gap_3()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .gap_4()
                .child(
                    v_flex()
                        .gap_1()
                        .child(div().text_sm().font_medium().child("Gentle reminders"))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("One nudge between deep blocks, never during one."),
                        ),
                )
                .child(
                    Switch::new("kit-reminders")
                        .small()
                        .checked(app.playground_switch)
                        .accessibility_label("Gentle reminders")
                        .on_change(cx.listener(|this, checked, _, cx| {
                            this.playground_switch = *checked;
                            cx.notify();
                        })),
                ),
        )
        .child(
            Checkbox::new("kit-breaks")
                .label("Auto-start breaks after a block")
                .checked(app.playground_check)
                .on_change(cx.listener(|this, checked, _, cx| {
                    this.playground_check = *checked;
                    cx.notify();
                })),
        )
        .child(div().h(px(1.)).w_full().bg(theme.border))
        .child(
            v_flex()
                .gap_2()
                .child(div().text_sm().font_medium().child("Session mood"))
                .child(
                    RadioGroup::new("kit-mood")
                        .children(["Soft focus", "Deep focus", "Silent"])
                        .selected_index(app.playground_radio)
                        .on_change(cx.listener(|this, selected, _, cx| {
                            this.playground_radio = Some(*selected);
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!("Selected · {selected_mood}")),
                ),
        );
    kit_card(
        theme,
        "Choices",
        "Controlled switches, checkboxes and radio groups share one convention: request, update, notify.",
        body,
    )
}

fn overlays_card(theme: &Theme, cx: &mut Context<StillApp>) -> AnyElement {
    let body = v_flex()
        .gap_3()
        .child(
            h_flex()
                .gap_2()
                .flex_wrap()
                .items_center()
                .child(
                    Button::new("kit-dialog-open")
                        .outline()
                        .icon(IconName::Info)
                        .label("Open a dialog")
                        .on_click(|_, window, cx| {
                            window.open_dialog(cx, |dialog, _, _| {
                                dialog
                                    .title("Made with GPUI Kit")
                                    .w(px(430.))
                                    .child("Dialogs, sheets and notifications share one Root, so they stack and restore focus correctly.")
                                    .footer(
                                        h_flex().justify_end().child(
                                            Button::new("kit-dialog-close")
                                                .primary()
                                                .label("Good to know")
                                                .on_click(|_, window, cx| window.close_dialog(cx)),
                                        ),
                                    )
                            });
                        }),
                )
                .child(
                    Button::new("kit-notify")
                        .outline()
                        .icon(IconName::Bell)
                        .label("Send a notification")
                        .on_click(cx.listener(|_, _, window, cx| {
                            window.push_notification("A gentle reminder from Still.", cx);
                        })),
                ),
        )
        .child(div().h(px(1.)).w_full().bg(theme.border))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(Kbd::label("⌘ K") )
                .child(div().text_xs().text_color(theme.muted_foreground).child("Open the command palette from anywhere in the window.")),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(Kbd::label("⌘ B"))
                .child(div().text_xs().text_color(theme.muted_foreground).child("Collapse or expand the sidebar.")),
        );
    kit_card(
        theme,
        "Dialogs & feedback",
        "The overlay layers are mounted once by Root and available to every view.",
        body,
    )
}

fn colors_card(theme: &Theme) -> AnyElement {
    let swatches = [
        ("Chart 1", theme.chart_1),
        ("Chart 2", theme.chart_2),
        ("Chart 3", theme.chart_3),
        ("Chart 4", theme.chart_4),
        ("Chart 5", theme.chart_5),
    ];
    let body = v_flex()
        .gap_3()
        .child(
            h_flex()
                .gap_3()
                .items_center()
                .children(swatches.into_iter().map(|(label, color)| {
                    v_flex()
                        .gap_1()
                        .items_center()
                        .child(div().size(px(40.)).rounded(px(12.)).bg(color))
                        .child(div().text_xs().text_color(theme.muted_foreground).child(label))
                        .into_any_element()
                })),
        )
        .child(div().text_xs().text_color(theme.muted_foreground).child("Data colors come from the active Still theme, so they stay legible in light and dark modes."));
    kit_card(
        theme,
        "Semantic color",
        "A small palette with a job for each role.",
        body,
    )
}
