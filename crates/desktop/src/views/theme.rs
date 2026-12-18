//! Visual identity: fonts, color palettes, spacing and the light/dark themes.
//!
//! [`install`] is called once at startup. egui keeps one style per theme and switches
//! between them by itself when the system theme (or the user's choice) changes.

use std::sync::Arc;

use rusty_marko_core::models::{AlertKind, Settings};

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin,
    Shadow, Stroke, Style, TextStyle, Theme, ThemePreference, Visuals,
};

/// Font family name of the semibold UI font, used for headings.
pub const SEMIBOLD: &str = "Inter-SemiBold";

/// Font family name of the icon font (see [`super::icons`]).
pub const ICONS: &str = "Phosphor";

const INTER_REGULAR: &[u8] = include_bytes!("../../../../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../../../assets/fonts/Inter-SemiBold.ttf");
const JETBRAINS_MONO: &[u8] = include_bytes!("../../../../assets/fonts/JetBrainsMono-Regular.ttf");

/// Corner radius of buttons and other small widgets.
const WIDGET_RADIUS: u8 = 6;
/// Corner radius of menus and popups.
const MENU_RADIUS: u8 = 8;
/// Corner radius of windows and dialogs.
const WINDOW_RADIUS: u8 = 10;

/// The handful of colors every other color of a theme is derived from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Window and editor background.
    pub background: Color32,
    /// Background of the side panels (file explorer, outline).
    pub sidebar: Color32,
    /// Raised surfaces: menus, popups, dialogs.
    pub surface: Color32,
    /// Hairlines: separators, popup borders.
    pub border: Color32,
    /// Background of a hovered widget.
    pub hover: Color32,
    /// Background of a pressed widget.
    pub pressed: Color32,
    /// Main text.
    pub text: Color32,
    /// Secondary text: status bar, hints, Markdown markers.
    pub text_muted: Color32,
    /// Brand color, frozen azure: cursor, links, list bullets, active buttons.
    pub accent: Color32,
    /// Second brand color, frozen mint: quote bars and the text selection. Decorative only,
    /// never used for text.
    pub accent_soft: Color32,
    /// Background behind inline code and code blocks.
    pub code_background: Color32,
    /// Markdown syntax characters: visible, but quieter than any text.
    pub marker: Color32,
    /// Shadow under floating panels.
    pub shadow: Color32,
    /// GitHub alerts: note, tip, important, warning, caution.
    pub alerts: [Color32; 5],
    /// Behind `==highlighted==` text: a highlighter's soft yellow.
    pub highlight: Color32,
}

impl Palette {
    /// The color of an alert of `kind`: its bar and its title.
    pub fn alert(&self, kind: AlertKind) -> Color32 {
        let index = match kind {
            AlertKind::Note => 0,
            AlertKind::Tip => 1,
            AlertKind::Important => 2,
            AlertKind::Warning => 3,
            AlertKind::Caution => 4,
        };
        self.alerts[index]
    }
}

/// Light theme: white page, soft gray side panels, azure and mint accents.
pub const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    sidebar: Color32::from_rgb(0xF6, 0xF6, 0xF6),
    surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    border: Color32::from_rgb(0xE3, 0xE3, 0xE3),
    hover: Color32::from_rgb(0xEC, 0xEC, 0xEC),
    pressed: Color32::from_rgb(0xE1, 0xE1, 0xE1),
    text: Color32::from_rgb(0x22, 0x22, 0x22),
    text_muted: Color32::from_rgb(0x6A, 0x6A, 0x6A),
    accent: Color32::from_rgb(0x1C, 0x72, 0xAE),
    accent_soft: Color32::from_rgb(0x5C, 0xCB, 0x9F),
    code_background: Color32::from_rgb(0xF5, 0xF5, 0xF5),
    marker: Color32::from_rgb(0xB0, 0xB0, 0xB0),
    shadow: Color32::from_black_alpha(22),
    // The note takes our azure; the others follow GitHub's meaning of each color.
    alerts: [
        Color32::from_rgb(0x1C, 0x72, 0xAE),
        Color32::from_rgb(0x1A, 0x7F, 0x37),
        Color32::from_rgb(0x82, 0x50, 0xDF),
        Color32::from_rgb(0x9A, 0x67, 0x00),
        Color32::from_rgb(0xCF, 0x22, 0x2E),
    ],
    highlight: Color32::from_rgb(0xFC, 0xEE, 0x9E),
};

/// Dark theme: neutral charcoal page, slightly lighter side panels, azure and mint accents.
pub const DARK: Palette = Palette {
    background: Color32::from_rgb(0x1E, 0x1E, 0x1E),
    sidebar: Color32::from_rgb(0x26, 0x26, 0x26),
    surface: Color32::from_rgb(0x2A, 0x2A, 0x2A),
    border: Color32::from_rgb(0x36, 0x36, 0x36),
    hover: Color32::from_rgb(0x33, 0x33, 0x33),
    pressed: Color32::from_rgb(0x3D, 0x3D, 0x3D),
    text: Color32::from_rgb(0xDC, 0xDD, 0xDE),
    text_muted: Color32::from_rgb(0x99, 0x99, 0x99),
    accent: Color32::from_rgb(0x6C, 0xC4, 0xF2),
    accent_soft: Color32::from_rgb(0x7F, 0xE0, 0xBE),
    code_background: Color32::from_rgb(0x27, 0x27, 0x27),
    marker: Color32::from_rgb(0x5C, 0x5C, 0x5C),
    shadow: Color32::from_black_alpha(90),
    alerts: [
        Color32::from_rgb(0x6C, 0xC4, 0xF2),
        Color32::from_rgb(0x3F, 0xB9, 0x50),
        Color32::from_rgb(0xAB, 0x7D, 0xF8),
        Color32::from_rgb(0xD2, 0x99, 0x22),
        Color32::from_rgb(0xF8, 0x51, 0x49),
    ],
    highlight: Color32::from_rgb(0x5A, 0x4D, 0x1C),
};

/// Returns the palette of a theme.
pub fn palette(theme: Theme) -> &'static Palette {
    match theme {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}

/// Installs fonts and both themes, and follows the system theme.
pub fn install(ctx: &Context) {
    ctx.set_fonts(fonts());
    ctx.set_style_of(Theme::Light, style(&LIGHT, Visuals::light()));
    ctx.set_style_of(Theme::Dark, style(&DARK, Visuals::dark()));
    ctx.set_theme(ThemePreference::System);
}

/// Sets the width of the text cursor, in both themes.
pub fn set_cursor_width(ctx: &Context, width: f32) {
    ctx.all_styles_mut(|style| style.visuals.text_cursor.stroke.width = width);
}

/// Inter for the interface, JetBrains Mono for code, Phosphor for icons. egui's default fonts
/// stay as fallbacks (e.g. for emoji).
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, data: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(data)));
    };
    add("Inter-Regular", INTER_REGULAR);
    add(SEMIBOLD, INTER_SEMIBOLD);
    add("JetBrainsMono-Regular", JETBRAINS_MONO);

    let fallbacks = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let prepend = |family: &mut Vec<String>, name: &str| family.insert(0, name.to_owned());

    prepend(
        fonts.families.entry(FontFamily::Proportional).or_default(),
        "Inter-Regular",
    );
    prepend(
        fonts.families.entry(FontFamily::Monospace).or_default(),
        "JetBrainsMono-Regular",
    );
    let mut semibold = vec![SEMIBOLD.to_owned()];
    semibold.extend(fallbacks);
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), semibold);

    // Icons get their own family, Phosphor first: Inter uses the same private-use code points
    // for its alternate glyphs, so icons cannot simply be a fallback of the text font.
    let phosphor = egui_phosphor::Variant::Regular.font_bytes();
    let phosphor = FontData::from_static(phosphor).tweak(egui::FontTweak {
        // Centers the icons on the text's line, as egui-phosphor does.
        y_offset_factor: 0.1,
        ..Default::default()
    });
    fonts.font_data.insert(ICONS.to_owned(), Arc::new(phosphor));
    let mut icons = vec![ICONS.to_owned()];
    icons.extend(fonts.families[&FontFamily::Proportional].iter().cloned());
    fonts.families.insert(FontFamily::Name(ICONS.into()), icons);

    fonts
}

/// Builds a complete style from a palette, starting from egui's matching base visuals.
fn style(palette: &Palette, base: Visuals) -> Style {
    let mut style = Style {
        visuals: visuals(palette, base),
        ..Style::default()
    };

    style.text_styles = [
        (TextStyle::Small, FontId::proportional(12.0)),
        (TextStyle::Body, FontId::proportional(14.5)),
        (TextStyle::Button, FontId::proportional(14.0)),
        (TextStyle::Monospace, FontId::monospace(13.5)),
        (
            TextStyle::Heading,
            FontId::new(20.0, FontFamily::Name(SEMIBOLD.into())),
        ),
    ]
    .into();

    let spacing = &mut style.spacing;
    spacing.item_spacing = egui::vec2(8.0, 6.0);
    spacing.button_padding = egui::vec2(10.0, 4.0);
    spacing.menu_margin = Margin::same(6);
    spacing.window_margin = Margin::same(12);
    spacing.menu_width = 220.0;
    spacing.interact_size.y = 24.0;

    style
}

fn visuals(p: &Palette, mut v: Visuals) -> Visuals {
    v.panel_fill = p.background;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.background;
    v.text_edit_bg_color = Some(p.background);
    v.faint_bg_color = p.hover;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.weak_text_color = Some(p.text_muted);
    v.hyperlink_color = p.accent;

    v.selection.bg_fill = p.accent_soft.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.text_cursor.stroke = Stroke::new(Settings::DEFAULT_CURSOR_WIDTH, p.accent);

    v.window_corner_radius = CornerRadius::same(WINDOW_RADIUS);
    v.menu_corner_radius = CornerRadius::same(MENU_RADIUS);
    let shadow_alpha = if v.dark_mode { 96 } else { 28 };
    let shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(shadow_alpha),
    };
    v.popup_shadow = shadow;
    v.window_shadow = shadow;

    let radius = CornerRadius::same(WIDGET_RADIUS);
    let w = &mut v.widgets;

    // Labels, separators and other static content.
    w.noninteractive.bg_fill = p.background;
    w.noninteractive.weak_bg_fill = p.background;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = radius;

    // Buttons at rest are flat: no fill, no border.
    w.inactive.bg_fill = p.hover;
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = radius;

    for (state, fill) in [
        (&mut w.hovered, p.hover),
        (&mut w.open, p.hover),
        (&mut w.active, p.pressed),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::NONE;
        state.fg_stroke = Stroke::new(1.5, p.text);
        state.corner_radius = radius;
        state.expansion = 0.0;
    }

    v
}

/// Relative luminance (WCAG), from 0 (black) to 1 (white).
fn luminance(c: Color32) -> f32 {
    let channel = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// WCAG contrast ratio, from 1 (none) to 21 (black on white).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `color`, moved toward `text` just enough to reach `min` contrast on `background`.
pub fn readable(color: Color32, background: Color32, text: Color32, min: f32) -> Color32 {
    let mut t = 0.0;
    let mut result = color;
    while contrast(result, background) < min && t < 1.0 {
        t += 0.05;
        result = color.lerp_to_gamma(text, t);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG relative luminance of an sRGB color.
    #[test]
    fn main_text_is_highly_readable() {
        for p in [&LIGHT, &DARK] {
            assert!(contrast(p.text, p.background) >= 7.0, "{p:?}");
            assert!(contrast(p.text, p.surface) >= 7.0, "{p:?}");
            assert!(contrast(p.text, p.sidebar) >= 7.0, "{p:?}");
        }
    }

    #[test]
    fn muted_text_and_accent_meet_wcag_aa() {
        for p in [&LIGHT, &DARK] {
            assert!(contrast(p.text_muted, p.background) >= 4.5, "{p:?}");
            assert!(contrast(p.text_muted, p.sidebar) >= 4.5, "{p:?}");
            assert!(contrast(p.accent, p.background) >= 4.5, "{p:?}");
        }
    }

    #[test]
    fn code_stays_readable_on_its_background() {
        for p in [&LIGHT, &DARK] {
            assert!(contrast(p.text, p.code_background) >= 7.0, "{p:?}");
        }
    }

    #[test]
    fn markers_are_visible_but_quieter_than_muted_text() {
        for p in [&LIGHT, &DARK] {
            let marker = contrast(p.marker, p.background);
            assert!(marker >= 1.8, "{p:?}: markers too faint ({marker})");
            assert!(marker < contrast(p.text_muted, p.background), "{p:?}");
        }
    }

    #[test]
    fn side_panels_stand_apart_from_the_page() {
        for p in [&LIGHT, &DARK] {
            assert_ne!(p.sidebar, p.background, "{p:?}");
            assert!(
                contrast(p.hover, p.sidebar) > 1.05,
                "{p:?}: hover invisible on panels"
            );
        }
    }

    #[test]
    fn palette_matches_theme() {
        assert_eq!(palette(Theme::Light), &LIGHT);
        assert_eq!(palette(Theme::Dark), &DARK);
    }

    #[test]
    fn fonts_are_registered_first() {
        let fonts = fonts();
        assert_eq!(
            fonts.families[&FontFamily::Proportional][0],
            "Inter-Regular"
        );
        assert_eq!(
            fonts.families[&FontFamily::Monospace][0],
            "JetBrainsMono-Regular"
        );
        assert_eq!(
            fonts.families[&FontFamily::Name(SEMIBOLD.into())][0],
            SEMIBOLD
        );
    }
}
