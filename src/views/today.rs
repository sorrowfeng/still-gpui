use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    chart::BarChart,
    checkbox::Checkbox,
    progress::{Progress, ProgressCircle},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{FocusPhase, StillApp, TaskItem};
use crate::ui;

impl StillApp {
    pub(crate) fn render_today(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let pending = self.tasks.iter().filter(|task| !task.done).count();
        let header_action = h_flex()
            .gap_2()
            .items_center()
            .child(ui::pill("⌘ K", theme.muted_foreground))
            .child(
                Button::new("today-new-task")
                    .primary()
                    .icon(IconName::Plus)
                    .label("New task")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_add_task_dialog(window, cx)),
                    ),
            );

        v_flex()
            .id("today-scroll")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .child(ui::page_header(
                &theme,
                "TODAY · A QUIET START",
                "Make room for what matters.",
                if pending == 0 {
                    "Your list is clear. Enjoy the breathing room."
                } else {
                    "A calm plan for a focused day. Choose one thing and begin."
                },
                header_action,
            ))
            .child(
                h_flex()
                    .gap_4()
                    .items_start()
                    .child(focus_card(self, &theme, cx))
                    .child(tasks_card(self, &theme, cx)),
            )
            .child(stat_row(self, &theme))
            .child(rhythm_card(self, &theme))
            .into_any_element()
    }
}

fn focus_card(app: &StillApp, theme: &Theme, cx: &mut Context<StillApp>) -> AnyElement {
    let foreground = theme.primary_foreground;
    let phase = app.focus.phase;
    let just_completed = app.focus.just_completed;
    let running = phase == FocusPhase::Running;
    let idle = phase == FocusPhase::Idle;
    let progress = app.focus.progress();
    let time = app.focus.label();
    let minutes = app.preset_minutes;

    let (title, description, ring_caption, button_label, button_icon) = match phase {
        FocusPhase::Running => (
            "In the quiet.",
            "The world can wait. Stay with the one thing in front of you.",
            "in flow",
            "Pause",
            IconName::Pause,
        ),
        FocusPhase::Paused => (
            "Paused. No rush.",
            "Breathe, stretch, and return when it feels right.",
            "paused",
            "Resume",
            IconName::Play,
        ),
        FocusPhase::Idle if just_completed => (
            "A clear win.",
            "Session logged. Notice how it feels to finish what you started.",
            "complete",
            "Begin again",
            IconName::Play,
        ),
        FocusPhase::Idle => (
            "Ready when you are.",
            "One {minutes}-minute block. One intention. No noise.",
            "ready",
            "Begin focus",
            IconName::Play,
        ),
    };
    let description = description.replace("{minutes}", &minutes.to_string());
    let description: SharedString = description.into();

    let presets = [25_u32, 50_u32].into_iter().map(|candidate| {
        Button::new(("focus-preset", candidate))
            .small()
            .label(format!("{candidate} min"))
            .when(candidate == minutes, |button| button.primary())
            .when(candidate != minutes, |button| {
                button.ghost().text_color(foreground.opacity(0.82))
            })
            .disabled(!idle)
            .on_click(cx.listener(move |this, _, _, cx| this.choose_preset(candidate, cx)))
            .into_any_element()
    });

    let fill = linear_gradient(
        128.,
        linear_color_stop(theme.primary, 0.),
        linear_color_stop(theme.chart_5, 1.),
    );

    v_flex()
        .relative()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(372.))
        .overflow_hidden()
        .rounded(theme.radius_lg)
        .bg(fill)
        .text_color(foreground)
        .child(
            div()
                .absolute()
                .top(px(-118.))
                .right(px(-92.))
                .size(px(328.))
                .rounded_full()
                .border_1()
                .border_color(foreground.opacity(0.10)),
        )
        .child(
            div()
                .absolute()
                .bottom(px(-150.))
                .left(px(140.))
                .size(px(280.))
                .rounded_full()
                .bg(foreground.opacity(0.045)),
        )
        .child(
            v_flex()
                .relative()
                .size_full()
                .p(px(24.))
                .gap(px(16.))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(div().size(px(8.)).rounded_full().bg(if running {
                                    foreground
                                } else {
                                    foreground.opacity(0.45)
                                }))
                                .child(div().text_xs().font_semibold().child(if just_completed {
                                    "SESSION COMPLETE"
                                } else {
                                    "FOCUS SESSION"
                                })),
                        )
                        .child(
                            div()
                                .rounded_full()
                                .px(px(12.))
                                .py(px(6.))
                                .bg(foreground.opacity(0.12))
                                .text_xs()
                                .font_medium()
                                .child(format!("{minutes} min block")),
                        ),
                )
                .child(
                    h_flex()
                        .flex_1()
                        .min_h(px(0.))
                        .gap(px(20.))
                        .items_center()
                        .child(
                            ProgressCircle::new("today-focus-ring")
                                .value(progress)
                                .size(px(204.))
                                .color(foreground)
                                .rounded_full()
                                .bg(foreground.opacity(0.055))
                                .flex_shrink_0()
                                .child(
                                    v_flex()
                                        .gap_1()
                                        .items_center()
                                        .justify_center()
                                        .child(div().text_size(px(42.)).font_semibold().child(time))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(foreground.opacity(0.66))
                                                .child(ring_caption),
                                        ),
                                ),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .gap_2()
                                .items_start()
                                .child(div().text_size(px(24.)).font_semibold().child(title))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(foreground.opacity(0.74))
                                        .child(description),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .pt_1()
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(foreground.opacity(0.58))
                                                .child("LENGTH"),
                                        )
                                        .children(presets),
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    Button::new("focus-toggle")
                                        .primary()
                                        .icon(button_icon)
                                        .label(button_label)
                                        .bg(foreground)
                                        .text_color(theme.primary)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.toggle_focus(cx)),
                                        ),
                                )
                                .when(phase != FocusPhase::Idle, |this| {
                                    this.child(
                                        Button::new("focus-reset")
                                            .ghost()
                                            .small()
                                            .icon(IconName::RotateCw)
                                            .tooltip("Reset timer")
                                            .text_color(foreground.opacity(0.82))
                                            .on_click(
                                                cx.listener(|this, _, _, cx| this.reset_focus(cx)),
                                            ),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(foreground.opacity(0.62))
                                .child(format!("{} sessions logged today", app.sessions_today)),
                        ),
                ),
        )
        .into_any_element()
}

fn tasks_card(app: &StillApp, theme: &Theme, cx: &mut Context<StillApp>) -> AnyElement {
    let total = app.tasks.len();
    let done = app.tasks.iter().filter(|task| task.done).count();
    let percent = if total == 0 {
        0.0
    } else {
        done as f32 / total as f32 * 100.0
    };

    let rows = app.tasks.iter().map(|task| task_row(task, theme, cx));

    ui::card(theme)
        .w(px(332.))
        .flex_shrink_0()
        .min_h(px(372.))
        .p(px(20.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            h_flex()
                .justify_between()
                .items_start()
                .gap_3()
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_semibold()
                                .child("Today's intention"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child("Small steps, finished calmly."),
                        ),
                )
                .child(
                    div()
                        .rounded_full()
                        .px(px(10.))
                        .py(px(5.))
                        .bg(theme.primary.opacity(0.12))
                        .text_color(theme.primary)
                        .text_xs()
                        .font_semibold()
                        .child(format!("{done} / {total}")),
                ),
        )
        .child(
            Progress::new("today-task-progress")
                .value(percent)
                .small()
                .color(theme.primary)
                .w_full(),
        )
        .child(
            v_flex()
                .flex_1()
                .min_h(px(0.))
                .when(app.tasks.is_empty(), |this| {
                    this.child(
                        v_flex()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .text_color(theme.muted_foreground)
                            .child(Icon::new(IconName::CircleCheck).size(px(28.)))
                            .child(div().text_sm().child("A blank page. What feels doable?")),
                    )
                })
                .children(rows),
        )
        .child(
            Button::new("today-add-task")
                .ghost()
                .small()
                .icon(IconName::Plus)
                .label("Add a task")
                .text_color(theme.muted_foreground)
                .on_click(cx.listener(|this, _, window, cx| this.open_add_task_dialog(window, cx))),
        )
        .into_any_element()
}

fn task_row(task: &TaskItem, theme: &Theme, cx: &mut Context<StillApp>) -> AnyElement {
    let id = task.id;
    h_flex()
        .gap_1()
        .items_center()
        .py(px(5.))
        .child(
            Checkbox::new(("today-task", id))
                .checked(task.done)
                .accessibility_label(task.title.clone())
                .on_change(cx.listener(move |this, done, _, cx| this.set_task_done(id, *done, cx))),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_sm()
                .when(task.done, |this| {
                    this.text_color(theme.muted_foreground).line_through()
                })
                .child(task.title.clone()),
        )
        .child(
            Button::new(("remove-task", id))
                .ghost()
                .xsmall()
                .icon(IconName::Close)
                .tooltip("Remove task")
                .text_color(theme.muted_foreground.opacity(0.7))
                .on_click(cx.listener(move |this, _, _, cx| this.remove_task(id, cx))),
        )
        .into_any_element()
}

fn stat_row(app: &StillApp, theme: &Theme) -> AnyElement {
    let cards = [
        (
            IconName::CircleCheck,
            theme.primary,
            "Deep work today",
            ui::duration(app.focused_minutes_today),
            "every minute counts",
        ),
        (
            IconName::BookOpen,
            theme.chart_2,
            "Sessions completed",
            format!("{}", app.sessions_today),
            "steady progress",
        ),
        (
            IconName::Star,
            theme.chart_3,
            "Current streak",
            "7 days".to_string(),
            "your rhythm is holding",
        ),
    ];

    h_flex()
        .gap_4()
        .items_stretch()
        .children(cards.into_iter().map(|(icon, color, label, value, note)| {
            ui::card(theme)
                .flex_1()
                .min_w(px(0.))
                .p(px(16.))
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(ui::icon_bubble(icon, color))
                        .child(
                            v_flex()
                                .gap_1()
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(label),
                                )
                                .child(div().text_size(px(22.)).font_semibold().child(value))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(note),
                                ),
                        ),
                )
                .into_any_element()
        }))
        .into_any_element()
}

fn rhythm_card(app: &StillApp, theme: &Theme) -> AnyElement {
    let total = app.weekly.iter().map(|day| day.minutes).sum::<f64>() as u32;
    let active_today = theme.primary;
    let quiet_bar = theme.chart_1.opacity(0.38);
    let data = app.weekly.clone();
    let muted = theme.muted_foreground;

    ui::card(theme)
        .p(px(22.))
        .child(
            v_flex()
                .gap_3()
                .child(
                    h_flex()
                        .items_start()
                        .justify_between()
                        .gap_4()
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(19.))
                                        .font_semibold()
                                        .child("Your weekly rhythm"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("Minutes of focused work · the last seven days"),
                                ),
                        )
                        .child(
                            v_flex()
                                .items_end()
                                .gap_1()
                                .child(ui::pill(
                                    format!("{} total", ui::duration(total)),
                                    theme.primary,
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .child("Gentle consistency beats intensity."),
                                ),
                        ),
                )
                .child(
                    div().h(px(184.)).w_full().child(
                        BarChart::new(data)
                            .band(|day| day.label.clone())
                            .value(|day| day.minutes)
                            .fill(move |day, _, _, _| {
                                if day.is_today {
                                    active_today
                                } else {
                                    quiet_bar
                                }
                            })
                            .label(|day| format!("{:.0}m", day.minutes))
                            .label_color(move |day| if day.is_today { active_today } else { muted })
                            .corner_radii(px(6.))
                            .padding_inner(0.62)
                            .padding_outer(0.18)
                            .min_length(4.)
                            .tick_margin(1)
                            .value_tick_count(4)
                            .grid(false),
                    ),
                ),
        )
        .into_any_element()
}
