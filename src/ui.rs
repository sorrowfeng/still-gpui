//! Small application-level presentation helpers.
//!
//! These compose GPUI primitives and the semantic colors of the active
//! GPUI Kit theme, so every custom surface follows light and dark modes.

use gpui_kit::component::*;
use gpui_kit::*;

/// The main card surface used across Still.
pub fn card(theme: &Theme) -> Div {
    div()
        .bg(theme.sidebar)
        .border_1()
        .border_color(theme.border)
        .rounded(theme.radius_lg)
}

/// A rounded icon tile with a softly tinted background.
pub fn icon_bubble(icon: IconName, color: Hsla) -> Div {
    div()
        .size(px(38.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .bg(color.opacity(0.12))
        .text_color(color)
        .child(Icon::new(icon).size(px(18.)))
}

/// A small semantic pill; color carries meaning as well as the text.
pub fn pill(label: impl Into<SharedString>, color: Hsla) -> Div {
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .rounded_full()
        .px(px(10.))
        .py(px(4.))
        .bg(color.opacity(0.12))
        .text_color(color)
        .text_xs()
        .font_medium()
        .child(label)
}

/// Shared page heading: an eyebrow, a sentence-case title, and a short brief.
pub fn page_header(
    theme: &Theme,
    eyebrow: &'static str,
    title: &'static str,
    description: &'static str,
    trailing: impl IntoElement,
) -> Div {
    h_flex()
        .justify_between()
        .items_end()
        .gap_4()
        .child(
            v_flex()
                .gap_1()
                .min_w(px(0.))
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.primary)
                        .child(eyebrow),
                )
                .child(
                    div()
                        .text_size(px(30.))
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child(title),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(description),
                ),
        )
        .child(trailing.into_any_element())
}

/// Format whole minutes as a compact, human-readable duration.
pub fn duration(minutes: u32) -> String {
    let hours = minutes / 60;
    let minutes = minutes % 60;
    if hours == 0 {
        format!("{minutes}m")
    } else {
        format!("{hours}h {minutes:02}m")
    }
}

#[cfg(test)]
mod duration_tests {
    use super::duration;

    #[test]
    fn formats_short_and_long_durations() {
        assert_eq!(duration(0), "0m");
        assert_eq!(duration(59), "59m");
        assert_eq!(duration(60), "1h 00m");
        assert_eq!(duration(115), "1h 55m");
    }
}
