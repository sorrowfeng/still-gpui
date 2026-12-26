use std::time::Duration;

use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    command::{Command, CommandItem, CommandState},
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{actions, *};

use crate::views;

pub const APP_CONTEXT: &str = "still_root";

actions!(
    still,
    [
        Quit,
        ToggleTheme,
        ToggleSidebar,
        OpenPalette,
        GoToday,
        GoInsights,
        GoComponents,
        GoSettings,
        NewTask
    ]
);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Today,
    Insights,
    Components,
    Settings,
}

impl Page {
    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Today => "A calm place to begin",
            Page::Insights => "Patterns, not pressure",
            Page::Components => "The building blocks in motion",
            Page::Settings => "Make Still feel like yours",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FocusPhase {
    Idle,
    Running,
    Paused,
}

#[derive(Clone)]
pub struct FocusTimer {
    pub phase: FocusPhase,
    pub total_secs: u32,
    pub remaining_secs: u32,
    pub completed_today: u32,
    pub just_completed: bool,
}

impl FocusTimer {
    pub fn new(minutes: u32) -> Self {
        Self {
            phase: FocusPhase::Idle,
            total_secs: minutes * 60,
            remaining_secs: minutes * 60,
            completed_today: 0,
            just_completed: false,
        }
    }
    pub fn progress(&self) -> f32 {
        if self.total_secs == 0 {
            return 0.0;
        }
        (1.0 - self.remaining_secs as f32 / self.total_secs as f32) * 100.0
    }
    pub fn label(&self) -> String {
        let minutes = self.remaining_secs / 60;
        let seconds = self.remaining_secs % 60;
        format!("{minutes:02}:{seconds:02}")
    }
}

#[derive(Clone)]
pub struct TaskItem {
    pub id: u64,
    pub title: SharedString,
    pub done: bool,
}

#[derive(Clone)]
pub struct FocusDay {
    pub label: SharedString,
    pub minutes: f64,
    pub is_today: bool,
}

pub struct StillApp {
    pub(crate) page: Page,
    pub(crate) dark: bool,
    pub(crate) sidebar_collapsed: bool,
    pub(crate) tasks: Vec<TaskItem>,
    next_task_id: u64,
    pub(crate) new_task_input: Entity<InputState>,
    pub(crate) playground_input: Entity<InputState>,
    pub(crate) playground_text: SharedString,
    pub(crate) playground_switch: bool,
    pub(crate) playground_check: bool,
    pub(crate) playground_radio: Option<usize>,
    pub(crate) last_action: SharedString,
    pub(crate) focus: FocusTimer,
    pub(crate) preset_minutes: u32,
    pub(crate) weekly: Vec<FocusDay>,
    pub(crate) focused_minutes_today: u32,
    pub(crate) sessions_today: u32,
    pub(crate) auto_breaks: bool,
    pub(crate) gentle_reminders: bool,
    pub(crate) sound_on: bool,
    root_focus: FocusHandle,
    _timer_task: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl StillApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root_focus = cx.focus_handle();
        window.focus(&root_focus, cx);
        let new_task_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("What deserves your attention?"));
        let playground_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Type a tiny intention…"));
        let new_task_sub = cx.subscribe_in(
            &new_task_input,
            window,
            |this, input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let title = input.read(cx).value();
                    this.submit_new_task(title, window, cx);
                }
            },
        );
        let playground_sub = cx.subscribe_in(
            &playground_input,
            window,
            |this, input, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.playground_text = input.read(cx).value();
                    cx.notify();
                }
            },
        );
        let timer_task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |this, cx| this.tick_timer(cx)).is_err() {
                    break;
                }
            }
        });
        let tasks = vec![
            TaskItem {
                id: 1,
                title: "Write the launch note".into(),
                done: false,
            },
            TaskItem {
                id: 2,
                title: "Review design tokens".into(),
                done: true,
            },
            TaskItem {
                id: 3,
                title: "Take a ten-minute walk".into(),
                done: false,
            },
            TaskItem {
                id: 4,
                title: "Plan tomorrow's first step".into(),
                done: true,
            },
        ];
        let weekly = [
            ("Mon", 75.0),
            ("Tue", 110.0),
            ("Wed", 90.0),
            ("Thu", 135.0),
            ("Fri", 80.0),
            ("Sat", 40.0),
            ("Today", 115.0),
        ]
        .into_iter()
        .map(|(label, minutes)| FocusDay {
            label: label.into(),
            minutes,
            is_today: label == "Today",
        })
        .collect();
        Self {
            page: Page::Today,
            dark: true,
            sidebar_collapsed: false,
            tasks,
            next_task_id: 5,
            new_task_input,
            playground_input,
            playground_text: "".into(),
            playground_switch: true,
            playground_check: true,
            playground_radio: Some(1),
            last_action: "Everything is ready.".into(),
            focus: FocusTimer::new(25),
            preset_minutes: 25,
            weekly,
            focused_minutes_today: 115,
            sessions_today: 3,
            auto_breaks: true,
            gentle_reminders: true,
            sound_on: false,
            root_focus,
            _timer_task: timer_task,
            _subscriptions: vec![new_task_sub, playground_sub],
        }
    }

    pub(crate) fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }

    pub(crate) fn set_dark(&mut self, dark: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.dark == dark {
            return;
        }
        self.dark = dark;
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        cx.notify();
    }

    pub(crate) fn tick_timer(&mut self, cx: &mut Context<Self>) {
        if self.focus.phase != FocusPhase::Running {
            return;
        }
        self.focus.remaining_secs = self.focus.remaining_secs.saturating_sub(1);
        if self.focus.remaining_secs == 0 {
            self.focus.phase = FocusPhase::Idle;
            self.focus.just_completed = true;
            self.focus.completed_today += 1;
            self.focus.remaining_secs = self.preset_minutes * 60;
            self.focus.total_secs = self.preset_minutes * 60;
            self.sessions_today += 1;
            self.focused_minutes_today += self.preset_minutes;
            if let Some(today) = self.weekly.last_mut() {
                today.minutes += self.preset_minutes as f64;
            }
        }
        cx.notify();
    }

    pub(crate) fn toggle_focus(&mut self, cx: &mut Context<Self>) {
        match self.focus.phase {
            FocusPhase::Idle => {
                self.focus.phase = FocusPhase::Running;
                self.focus.just_completed = false;
            }
            FocusPhase::Running => self.focus.phase = FocusPhase::Paused,
            FocusPhase::Paused => self.focus.phase = FocusPhase::Running,
        }
        cx.notify();
    }

    pub(crate) fn reset_focus(&mut self, cx: &mut Context<Self>) {
        self.focus.phase = FocusPhase::Idle;
        self.focus.remaining_secs = self.preset_minutes * 60;
        self.focus.total_secs = self.preset_minutes * 60;
        self.focus.just_completed = false;
        cx.notify();
    }

    pub(crate) fn choose_preset(&mut self, minutes: u32, cx: &mut Context<Self>) {
        if self.focus.phase != FocusPhase::Idle {
            return;
        }
        self.preset_minutes = minutes;
        self.focus.remaining_secs = minutes * 60;
        self.focus.total_secs = minutes * 60;
        self.focus.just_completed = false;
        cx.notify();
    }

    pub(crate) fn set_task_done(&mut self, id: u64, done: bool, cx: &mut Context<Self>) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
            task.done = done;
            cx.notify();
        }
    }

    pub(crate) fn remove_task(&mut self, id: u64, cx: &mut Context<Self>) {
        self.tasks.retain(|task| task.id != id);
        cx.notify();
    }

    pub(crate) fn submit_new_task(
        &mut self,
        title: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = title.trim().to_string();
        if title.is_empty() {
            window.push_notification("Give the task a short name first.", cx);
            return;
        }
        self.tasks.push(TaskItem {
            id: self.next_task_id,
            title: title.into(),
            done: false,
        });
        self.next_task_id += 1;
        self.page = Page::Today;
        let input = self.new_task_input.clone();
        input.update(cx, |state, cx| state.set_value("", window, cx));
        window.close_dialog(cx);
        cx.notify();
    }

    pub(crate) fn open_add_task_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.new_task_input.clone();
        input.update(cx, |state, cx| state.set_value("", window, cx));
        let weak = cx.entity().downgrade();
        let first_focus = std::rc::Rc::new(std::cell::Cell::new(true));
        window.open_dialog(cx, move |dialog, window, cx| {
            if first_focus.replace(false) {
                input.focus_handle(cx).focus(window, cx);
            }
            let field = input.clone();
            let ok_input = input.clone();
            let ok_weak = weak.clone();
            dialog
                .title("Add a task")
                .w(px(460.))
                .child(
                    v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("Keep it small enough to start right now."),
                        )
                        .child(Input::new(&field))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child("Enter")
                                .child("adds it to Today"),
                        ),
                )
                .footer(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("new-task-cancel")
                                .outline()
                                .label("Cancel")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("new-task-add")
                                .primary()
                                .icon(IconName::Plus)
                                .label("Add to Today")
                                .on_click(move |_, window, cx| {
                                    let title = ok_input.read(cx).value();
                                    let _ = ok_weak.update(cx, |this, cx| {
                                        this.submit_new_task(title, window, cx)
                                    });
                                }),
                        ),
                )
        });
    }

    pub(crate) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| CommandState::new(window, cx));
        let weak = cx.entity().downgrade();
        let dark = self.dark;
        let running = self.focus.phase == FocusPhase::Running;
        window.open_dialog(cx, move |dialog, _, _| {
            let state = state.clone();
            let weak = weak.clone();
            dialog
                .close_button(false)
                .p_0()
                .w(px(600.))
                .content(move |content, _, _| {
                    let confirm_weak = weak.clone();
                    content.child(
                        Command::new(&state)
                            .large()
                            .bordered(false)
                            .w_full()
                            .placeholder("Search Still…")
                            .items([
                                CommandItem::new()
                                    .label("Go to Today")
                                    .icon(IconName::LayoutDashboard),
                                CommandItem::new()
                                    .label("Go to Insights")
                                    .icon(IconName::ChartPie),
                                CommandItem::new()
                                    .label("Open Components")
                                    .icon(IconName::GalleryVerticalEnd),
                                CommandItem::new()
                                    .label("Open Settings")
                                    .icon(IconName::Settings),
                                CommandItem::new()
                                    .label(if running {
                                        "Pause focus timer"
                                    } else {
                                        "Start focus timer"
                                    })
                                    .icon(if running {
                                        IconName::Pause
                                    } else {
                                        IconName::Play
                                    }),
                                CommandItem::new().label("Add a task").icon(IconName::Plus),
                                CommandItem::new()
                                    .label(if dark {
                                        "Switch to light mode"
                                    } else {
                                        "Switch to dark mode"
                                    })
                                    .icon(if dark { IconName::Sun } else { IconName::Moon }),
                            ])
                            .on_confirm(move |index, window, cx| {
                                window.close_dialog(cx);
                                let _ = confirm_weak.update(cx, |this, cx| {
                                    this.run_palette_command(index.row, window, cx)
                                });
                            })
                            .footer(|_, _, cx| {
                                h_flex()
                                    .gap_4()
                                    .px_4()
                                    .py_2()
                                    .border_t_1()
                                    .border_color(cx.theme().border)
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("↑↓  Navigate")
                                    .child("↵  Run")
                                    .child("Esc  Close")
                            }),
                    )
                })
        });
    }

    fn run_palette_command(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        match row {
            0 => self.set_page(Page::Today, cx),
            1 => self.set_page(Page::Insights, cx),
            2 => self.set_page(Page::Components, cx),
            3 => self.set_page(Page::Settings, cx),
            4 => {
                self.set_page(Page::Today, cx);
                self.toggle_focus(cx);
            }
            5 => {
                self.set_page(Page::Today, cx);
                self.open_add_task_dialog(window, cx);
            }
            6 => {
                let dark = !self.dark;
                self.set_dark(dark, window, cx);
            }
            _ => {}
        }
    }

    pub(crate) fn open_reset_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, _, _| {
            let weak = weak.clone();
            dialog.title("Reset the sample workspace?").w(px(460.))
                .child("This restores the original tasks, timer and sample numbers, and cannot be undone.")
                .footer(h_flex().justify_end().gap_2()
                    .child(Button::new("reset-cancel").outline().label("Keep my changes").on_click(|_, window, cx| window.close_dialog(cx)))
                    .child(Button::new("reset-confirm").danger().label("Reset sample data").on_click(move |_, window, cx| {
                        window.close_dialog(cx);
                        let _ = weak.update(cx, |this, cx| this.reset_demo(window, cx));
                    })))
        });
    }

    pub(crate) fn reset_demo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Today;
        self.tasks = vec![
            TaskItem {
                id: 1,
                title: "Write the launch note".into(),
                done: false,
            },
            TaskItem {
                id: 2,
                title: "Review design tokens".into(),
                done: true,
            },
            TaskItem {
                id: 3,
                title: "Take a ten-minute walk".into(),
                done: false,
            },
            TaskItem {
                id: 4,
                title: "Plan tomorrow's first step".into(),
                done: true,
            },
        ];
        self.next_task_id = 5;
        self.preset_minutes = 25;
        self.focus = FocusTimer::new(25);
        self.focused_minutes_today = 115;
        self.sessions_today = 3;
        self.weekly = [
            ("Mon", 75.0),
            ("Tue", 110.0),
            ("Wed", 90.0),
            ("Thu", 135.0),
            ("Fri", 80.0),
            ("Sat", 40.0),
            ("Today", 115.0),
        ]
        .into_iter()
        .map(|(label, minutes)| FocusDay {
            label: label.into(),
            minutes,
            is_today: label == "Today",
        })
        .collect();
        self.playground_text = "".into();
        self.playground_switch = true;
        self.playground_check = true;
        self.playground_radio = Some(1);
        self.last_action = "Everything is ready.".into();
        self.auto_breaks = true;
        self.gentle_reminders = true;
        self.sound_on = false;
        let input = self.playground_input.clone();
        input.update(cx, |state, cx| state.set_value("", window, cx));
        window.push_notification("Sample data reset.", cx);
        cx.notify();
    }

    fn on_quit(&mut self, _: &Quit, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }
    fn on_toggle_theme(&mut self, _: &ToggleTheme, window: &mut Window, cx: &mut Context<Self>) {
        let dark = !self.dark;
        self.set_dark(dark, window, cx);
    }
    fn on_toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_sidebar(cx);
    }
    fn on_open_palette(&mut self, _: &OpenPalette, window: &mut Window, cx: &mut Context<Self>) {
        self.open_palette(window, cx);
    }
    fn on_go_today(&mut self, _: &GoToday, _window: &mut Window, cx: &mut Context<Self>) {
        self.set_page(Page::Today, cx);
    }
    fn on_go_insights(&mut self, _: &GoInsights, _window: &mut Window, cx: &mut Context<Self>) {
        self.set_page(Page::Insights, cx);
    }
    fn on_go_components(&mut self, _: &GoComponents, _window: &mut Window, cx: &mut Context<Self>) {
        self.set_page(Page::Components, cx);
    }
    fn on_go_settings(&mut self, _: &GoSettings, _window: &mut Window, cx: &mut Context<Self>) {
        self.set_page(Page::Settings, cx);
    }
    fn on_new_task(&mut self, _: &NewTask, window: &mut Window, cx: &mut Context<Self>) {
        self.open_add_task_dialog(window, cx);
    }

    fn render_title_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        TitleBar::new()
            .h(px(50.))
            .bg(cx.theme().background)
            .border_b_0()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Button::new("toggle-sidebar-button")
                            .ghost()
                            .small()
                            .icon(IconName::PanelLeft)
                            .tooltip("Toggle sidebar (⌘ B)")
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
                    )
                    .child(div().text_sm().font_semibold().child("Still"))
                    .child(div().w(px(1.)).h_4().bg(cx.theme().border))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.page.subtitle()),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    // Match the page's horizontal padding so the right-hand
                    // controls line up with the content instead of sitting
                    // flush against the window edge.
                    .pr(px(28.))
                    .child(
                        Button::new("open-palette")
                            .ghost()
                            .small()
                            .icon(IconName::Search)
                            .label("Jump to…")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_palette(window, cx)),
                            ),
                    )
                    .child(
                        Button::new("toggle-theme")
                            .ghost()
                            .small()
                            .icon(if self.dark {
                                IconName::Sun
                            } else {
                                IconName::Moon
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                let dark = !this.dark;
                                this.set_dark(dark, window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }
}

impl Render for StillApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .track_focus(&self.root_focus)
            .key_context(APP_CONTEXT)
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(Self::on_toggle_theme))
            .on_action(cx.listener(Self::on_toggle_sidebar))
            .on_action(cx.listener(Self::on_open_palette))
            .on_action(cx.listener(Self::on_go_today))
            .on_action(cx.listener(Self::on_go_insights))
            .on_action(cx.listener(Self::on_go_components))
            .on_action(cx.listener(Self::on_go_settings))
            .on_action(cx.listener(Self::on_new_task))
            .child(self.render_title_bar(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h(px(0.))
                    .min_w(px(0.))
                    .child(views::render_sidebar(self, window, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .h_full()
                            .child(match self.page {
                                Page::Today => self.render_today(cx),
                                Page::Insights => self.render_insights(cx),
                                Page::Components => self.render_components(cx),
                                Page::Settings => self.render_settings(cx),
                            }),
                    ),
            )
    }
}

#[cfg(test)]
mod timer_tests {
    use super::FocusTimer;

    #[test]
    fn formats_the_remaining_time_as_minutes_and_seconds() {
        let mut timer = FocusTimer::new(25);
        assert_eq!(timer.label(), "25:00");
        timer.remaining_secs = 65;
        assert_eq!(timer.label(), "01:05");
    }

    #[test]
    fn progress_moves_from_zero_to_complete() {
        let mut timer = FocusTimer::new(50);
        assert_eq!(timer.progress(), 0.0);
        timer.remaining_secs = 1500;
        assert_eq!(timer.progress(), 50.0);
        timer.remaining_secs = 0;
        assert_eq!(timer.progress(), 100.0);
    }
}
