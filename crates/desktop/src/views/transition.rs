//! A short fade when the theme changes, so switching between light and dark is smooth instead
//! of a sudden flash.

use eframe::egui::{Color32, Context, Id, LayerId, Order, Theme};

use super::theme;

/// How long the fade lasts, in seconds.
const DURATION: f64 = 0.22;

/// Remembers the theme shown last and fades from it when it changes.
#[derive(Debug, Default)]
pub struct ThemeFade {
    /// Theme of the previous frame.
    shown: Option<Theme>,
    /// The theme faded from, and when the fade started.
    fading: Option<(Theme, f64)>,
}

impl ThemeFade {
    /// Call once per frame, after everything else is drawn: covers the window with the old
    /// theme's page color, more transparent at each frame until the new theme shows fully.
    pub fn show(&mut self, ctx: &Context) {
        let theme = ctx.theme();
        let now = ctx.input(|input| input.time);
        if let Some(previous) = self.shown.replace(theme)
            && previous != theme
        {
            self.fading = Some((previous, now));
        }
        let Some((from, started)) = self.fading else {
            return;
        };
        let Some(opacity) = opacity(now - started) else {
            self.fading = None;
            return;
        };
        let color = theme::palette(from).background;
        let veil = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), opacity);
        let layer = LayerId::new(Order::Tooltip, Id::unique("theme_fade"));
        ctx.layer_painter(layer)
            .rect_filled(ctx.content_rect(), 0.0, veil);
        ctx.request_repaint();
    }
}

/// Opacity of the old theme's veil `elapsed` seconds into the fade, or `None` once it is over.
/// Eases out: fast at first, gentle at the end.
fn opacity(elapsed: f64) -> Option<u8> {
    if !(0.0..DURATION).contains(&elapsed) {
        return None;
    }
    let remaining = 1.0 - elapsed / DURATION;
    Some((remaining * remaining * 255.0).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veil_fades_out_and_ends() {
        assert_eq!(opacity(0.0), Some(255));
        let half = opacity(DURATION / 2.0).unwrap_or_default();
        assert!(half > 0 && half < 128, "{half}");
        assert_eq!(opacity(DURATION), None);
        assert_eq!(opacity(-1.0), None);
    }
}
