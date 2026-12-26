use gpui_kit::component::*;
use gpui_kit::component::{
    chart::{AreaChart, PieChart},
    progress::Progress,
};
use gpui_kit::*;

use crate::app::StillApp;
use crate::ui;

#[derive(Clone)]
struct FocusPoint {
    label: SharedString,
    minutes: f64,
}

#[derive(Clone)]
struct FocusShare {
    name: SharedString,
    share: f32,
    color: Hsla,
}

const HEATMAP: [[u8; 7]; 5] = [
    [1, 2, 0, 3, 2, 1, 0],
    [2, 3, 1, 4, 3, 2, 1],
    [0, 2, 3, 2, 4, 3, 2],
    [2, 4, 3, 4, 2, 3, 1],
    [3, 2, 4, 3, 4, 2, 3],
];

const DAY_INITIALS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

impl StillApp {
    pub(crate) fn render_insights(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let total_minutes: u32 = self.weekly.iter().map(|day| day.minutes as u32).sum();
        let total_label = ui::duration(total_minutes);

        let points: Vec<FocusPoint> = [
            ("Mon", 55.),
            ("Tue", 80.),
            ("Wed", 70.),
            ("Thu", 95.),
            ("Fri", 120.),
            ("Sat", 45.),
            ("Sun", 35.),
            ("Mon", 75.),
            ("Tue", 110.),
            ("Wed", 90.),
            ("Thu", 135.),
            ("Fri", 80.),
            ("Sat", 40.),
            ("Today", 115.),
        ]
        .into_iter()
        .map(|(label, minutes)| FocusPoint {
            label: label.into(),
            minutes,
        })
        .collect();

        let area_stroke = theme.chart_1;
        let area_fill = linear_gradient(
            0.,
            linear_color_stop(theme.chart_1.opacity(0.32), 1.),
            linear_color_stop(theme.background.opacity(0.), 0.),
        );
        let area = AreaChart::new(points)
            .x(|point| point.label.clone())
            .y(|point| point.minutes)
            .name("Focus minutes")
            .stroke(area_stroke)
            .fill(area_fill)
            .linear()
            .tick_margin(2)
            .y_axis(true)
            .y_tick_count(4)
            .y_tick_format(|value| format!("{value:.0}m"))
            .grid(true);

        let shares = vec![
            FocusShare {
                name: "Deep work".into(),
                share: 58.,
                color: theme.chart_1,
            },
            FocusShare {
                name: "Learning".into(),
                share: 23.,
                color: theme.chart_3,
            },
            FocusShare {
                name: "Planning".into(),
                share: 12.,
                color: theme.chart_2,
            },
            FocusShare {
                name: "Admin".into(),
                share: 7.,
                color: theme.chart_4,
            },
        ];
        let pie = PieChart::new(shares.clone())
            .value(|share| share.share)
            .color(|share| share.color)
            .outer_radius(68.)
            .inner_radius(46.)
            .pad_angle(0.025)
            .tooltip_name(|share| share.name.clone())
            .tooltip_value(|_, value, _| format!("{value:.0}% of focus time").into());

        let legend = shares.iter().map(|share| {
            h_flex()
                .gap_2()
                .items_center()
                .justify_between()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(div().size(px(8.)).rounded_full().bg(share.color))
                        .child(div().text_xs().child(share.name.clone())),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!("{:.0}%", share.share)),
                )
                .into_any_element()
        });

        v_flex()
            .id("insights-scroll")
            .size_full()
            .overflow_y_scroll()
            .p(px(28.))
            .gap(px(20.))
            .child(ui::page_header(
                &theme,
                "INSIGHTS · LAST 7 DAYS",
                "A gentle look at your attention.",
                "No scores, no guilt. Just the patterns that help you choose the next hour.",
                ui::pill("Saved on this Mac", theme.muted_foreground),
            ))
            .child(
                h_flex()
                    .gap_4()
                    .items_stretch()
                    .child(
                        ui::card(&theme)
                            .flex_1()
                            .min_w(px(0.))
                            .p(px(22.))
                            .child(
                                v_flex()
                                    .gap_3()
                                    .child(
                                        h_flex()
                                            .items_end()
                                            .justify_between()
                                            .gap_4()
                                            .child(
                                                v_flex()
                                                    .gap_1()
                                                    .child(div().text_size(px(19.)).font_semibold().child("Focus over time"))
                                                    .child(div().text_xs().text_color(theme.muted_foreground).child("Daily focused minutes · two weeks at a glance")),
                                            )
                                            .child(
                                                v_flex()
                                                    .items_end()
                                                    .gap_1()
                                                    .child(div().text_size(px(24.)).font_semibold().child(total_label))
                                                    .child(ui::pill("+12% vs last week", theme.success)),
                                            ),
                                    )
                                    .child(div().h(px(232.)).w_full().child(area)),
                            ),
                    )
                    .child(
                        ui::card(&theme)
                            .w(px(332.))
                            .flex_shrink_0()
                            .p(px(22.))
                            .child(
                                v_flex()
                                    .gap_3()
                                    .child(div().text_size(px(19.)).font_semibold().child("Where the time went"))
                                    .child(div().text_xs().text_color(theme.muted_foreground).child("Share of a focused week"))
                                    .child(
                                        h_flex()
                                            .gap_4()
                                            .items_center()
                                            .child(div().size(px(158.)).flex_shrink_0().child(pie))
                                            .child(v_flex().flex_1().gap_2().children(legend)),
                                    )
                                    .child(div().h(px(1.)).w_full().bg(theme.border))
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .child(div().text_xs().text_color(theme.muted_foreground).child("Most focused day"))
                                            .child(div().text_sm().font_medium().child("Thursday · 2h 15m")),
                                    ),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .gap_4()
                    .items_stretch()
                    .child(momentum_card(&theme, total_minutes))
                    .child(wins_card(&theme)),
            )
            .into_any_element()
    }
}

fn momentum_card(theme: &Theme, total_minutes: u32) -> AnyElement {
    let grid = HEATMAP.into_iter().enumerate().map(|(week, row)| {
        h_flex()
            .gap(px(6.))
            .items_center()
            .child(
                div()
                    .w(px(26.))
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("W{}", week + 1)),
            )
            .children(row.into_iter().map(|level| {
                let color = match level {
                    0 => theme.muted,
                    1 => theme.primary.opacity(0.20),
                    2 => theme.primary.opacity(0.38),
                    3 => theme.primary.opacity(0.64),
                    _ => theme.primary,
                };
                div()
                    .size(px(24.))
                    .rounded(px(7.))
                    .bg(color)
                    .into_any_element()
            }))
            .into_any_element()
    });

    let days = h_flex()
        .gap(px(6.))
        .items_center()
        .child(div().w(px(26.)))
        .children(DAY_INITIALS.into_iter().map(|day| {
            div()
                .w(px(24.))
                .flex()
                .justify_center()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(day)
                .into_any_element()
        }));

    let goal = (total_minutes as f32 / 720.0 * 100.0).min(100.0);
    let goal_label = format!("{} / 12h", ui::duration(total_minutes));

    ui::card(theme)
        .flex_1()
        .min_w(px(0.))
        .min_h(px(232.))
        .p(px(22.))
        .child(
            v_flex()
                .gap_3()
                .child(
                    h_flex()
                        .items_start()
                        .justify_between()
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(19.))
                                        .font_semibold()
                                        .child("Consistency"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Five weeks of showing up, your way"),
                                ),
                        )
                        .child(ui::pill("7-day streak", theme.chart_3)),
                )
                .child(
                    h_flex()
                        .gap(px(24.))
                        .items_center()
                        .child(v_flex().gap_1().child(days).children(grid))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("WEEKLY INTENTION"),
                                )
                                .child(
                                    div()
                                        .text_size(px(26.))
                                        .font_semibold()
                                        .child(format!("{goal:.0}%")),
                                )
                                .child(
                                    Progress::new("insights-goal")
                                        .value(goal)
                                        .small()
                                        .color(theme.primary)
                                        .w_full(),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(goal_label),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("Most focus arrives before noon."),
                                ),
                        ),
                ),
        )
        .into_any_element()
}

fn wins_card(theme: &Theme) -> AnyElement {
    let wins = [
        ("A full 50-minute block", "Tuesday · no interruptions"),
        (
            "Two tasks finished before lunch",
            "Wednesday · done is done",
        ),
        ("Kept the afternoon open", "Yesterday · protected time"),
    ];
    ui::card(theme)
        .w(px(344.))
        .flex_shrink_0()
        .min_h(px(232.))
        .p(px(22.))
        .child(
            v_flex()
                .gap_3()
                .child(div().text_size(px(19.)).font_semibold().child("Small wins"))
                .child(
                    v_flex()
                        .gap_1()
                        .children(wins.into_iter().map(|(title, note)| {
                            h_flex()
                                .gap_2()
                                .items_start()
                                .py(px(5.))
                                .child(
                                    div().mt(px(2.)).flex_shrink_0().child(
                                        Icon::new(IconName::CircleCheck)
                                            .size(px(16.))
                                            .text_color(theme.chart_1),
                                    ),
                                )
                                .child(
                                    v_flex()
                                        .gap_0()
                                        .child(div().text_sm().font_medium().child(title))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child(note),
                                        ),
                                )
                                .into_any_element()
                        })),
                ),
        )
        .into_any_element()
}
