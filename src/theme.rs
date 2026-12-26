use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeMode, ThemeRegistry};

/// Register the bundled Still palette and start in its dark appearance.
pub fn install(cx: &mut App) {
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(include_str!("../themes/still.json"))
        .expect("the bundled Still theme should be valid");

    let registry = ThemeRegistry::global(cx);
    let light = registry.themes().get("Still Light").cloned();
    let dark = registry.themes().get("Still Dark").cloned();

    Theme::update(cx, |theme| {
        if let Some(light) = light {
            theme.light_theme = light;
        }
        if let Some(dark) = dark {
            theme.dark_theme = dark;
        }
    });
    Theme::change(ThemeMode::Dark, None, cx);
}
