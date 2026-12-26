mod insights;
mod playground;
mod settings;
mod today;

use gpui_kit::component::sidebar::{
    Sidebar, SidebarCollapsible, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu,
    SidebarMenuItem,
};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::{Page, StillApp};

pub(crate) fn render_sidebar(
    app: &StillApp,
    _window: &mut Window,
    cx: &mut Context<StillApp>,
) -> AnyElement {
    let theme = cx.theme().clone();
    let page = app.page;
    let collapsed = app.sidebar_collapsed;
    let pending = app.tasks.iter().filter(|task| !task.done).count();
    // The collapsed sidebar is only 48px wide and the kit adds horizontal
    // padding inside its header/footer. Shrink the badge a little so it fits
    // inside that content box instead of being clipped at the sidebar edge.
    let logo_size = if collapsed { px(30.) } else { px(34.) };
    let avatar_size = if collapsed { px(30.) } else { px(32.) };

    h_flex()
        .h_full()
        .flex_shrink_0()
        .child(
            Sidebar::new("still-sidebar")
                .collapsible(SidebarCollapsible::Icon)
                .collapsed(collapsed)
                .w(px(236.))
                .header(
                    SidebarHeader::new()
                        .when(collapsed, |this| this.p_0().justify_center())
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .size(logo_size)
                                        .flex_shrink_0()
                                        .rounded(px(if collapsed { 10. } else { 11. }))
                                        .bg(theme.primary)
                                        .text_color(theme.primary_foreground)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(Icon::new(IconName::Asterisk).size(px(18.))),
                                )
                                .when(!collapsed, |this| {
                                    this.child(
                                        v_flex()
                                            .gap_0()
                                            .child(div().font_semibold().child("Still"))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground)
                                                    .child("Focus workspace"),
                                            ),
                                    )
                                }),
                        ),
                )
                .child(
                    SidebarGroup::new("Workspace").child(
                        SidebarMenu::new()
                            .child(
                                SidebarMenuItem::new("Today")
                                    .icon(IconName::LayoutDashboard)
                                    .active(page == Page::Today)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.set_page(Page::Today, cx)
                                        }),
                                    ),
                            )
                            .child(
                                SidebarMenuItem::new("Insights")
                                    .icon(IconName::ChartPie)
                                    .active(page == Page::Insights)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_page(Page::Insights, cx)
                                    })),
                            ),
                    ),
                )
                .child(
                    SidebarGroup::new("Explore").child(
                        SidebarMenu::new()
                            .child(
                                SidebarMenuItem::new("Components")
                                    .icon(IconName::GalleryVerticalEnd)
                                    .active(page == Page::Components)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_page(Page::Components, cx)
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new("Settings")
                                    .icon(IconName::Settings)
                                    .active(page == Page::Settings)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_page(Page::Settings, cx)
                                    })),
                            ),
                    ),
                )
                .footer(
                    SidebarFooter::new()
                        .when(collapsed, |this| this.justify_center())
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .size(avatar_size)
                                        .flex_shrink_0()
                                        .rounded_full()
                                        .bg(theme.sidebar_accent)
                                        .text_color(theme.sidebar_accent_foreground)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(Icon::new(IconName::User).size(px(16.))),
                                )
                                .when(!collapsed, |this| {
                                    this.child(
                                        v_flex()
                                            .gap_0()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_medium()
                                                    .child("Local workspace"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.muted_foreground)
                                                    .child(format!(
                                                        "{pending} open · private on this Mac"
                                                    )),
                                            ),
                                    )
                                }),
                        ),
                ),
        )
        .into_any_element()
}
