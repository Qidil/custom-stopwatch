//! Token tema gelap netral untuk Custom Stopwatch.

use gpui::{BoxShadow, Hsla, Rgba, px, rgb, rgba};

pub const CANVAS: u32 = 0x0f1115;
pub const SURFACE: u32 = 0x161a20;
pub const BORDER: u32 = 0x2a3038;
pub const PRIMARY: u32 = 0xf2f4f8;
pub const MUTED: u32 = 0x9aa3af;
pub const ACCENT: u32 = 0x38bdf8;

pub const START_BG: u32 = 0x15803d;
pub const PAUSE_BG: u32 = 0xb45309;
pub const RESET_BG: u32 = 0xb91c1c;
pub const CLOSE_HOVER_BG: u32 = 0xb91c1c;

pub const FONT_FAMILY: &str = "JetBrains Mono";

pub const TITLEBAR_HEIGHT: f32 = 36.0;
pub const TITLEBAR_BUTTON: f32 = 36.0;
pub const BUTTON_WIDTH: f32 = 112.0;
pub const BUTTON_HEIGHT: f32 = 44.0;
pub const BUTTON_RADIUS: f32 = 8.0;
pub const TIMER_FONT_SIZE: f32 = 84.0;
pub const BUTTON_FONT_SIZE: f32 = 16.0;
pub const TITLEBAR_FONT_SIZE: f32 = 12.0;
pub const MIN_CLICK_TARGET: f32 = 32.0;
pub const DISABLED_OPACITY: f32 = 0.35;
pub const PRESSED_SHIFT: f32 = 1.0;

pub const WINDOW_WIDTH: f32 = 1000.0;
pub const WINDOW_HEIGHT: f32 = 640.0;
pub const WINDOW_MIN_WIDTH: f32 = 720.0;
pub const WINDOW_MIN_HEIGHT: f32 = 480.0;

/// Default Layout pada client area `1000×640` (docs/spec.md §5).
pub const TIMER_X: f32 = 250.0;
pub const TIMER_Y: f32 = 104.0;
pub const TIMER_WIDTH: f32 = 500.0;
pub const TIMER_HEIGHT: f32 = 110.0;
pub const BUTTON_Y: f32 = 384.0;
pub const BUTTON_X: [f32; 3] = [258.0, 382.0, 506.0];

pub fn canvas() -> Rgba {
    rgb(CANVAS)
}

pub fn surface() -> Rgba {
    rgb(SURFACE)
}

pub fn border() -> Rgba {
    rgb(BORDER)
}

pub fn primary() -> Rgba {
    rgb(PRIMARY)
}

pub fn muted() -> Rgba {
    rgb(MUTED)
}

pub fn accent() -> Rgba {
    rgb(ACCENT)
}

/// Scrim titlebar di atas **Background**: `rgba(15,17,21,0.72)`.
pub fn titlebar_scrim() -> Rgba {
    rgba(0x0f1115b8)
}

/// Border 1 px tombol (`rgba(255,255,255,0.08)`).
pub fn control_border() -> Rgba {
    rgba(0xffffff14)
}

/// Overlay putih 8% di atas `base`.
pub fn hovered(base: Rgba) -> Rgba {
    base.blend(rgba(0xffffff14))
}

/// Overlay hitam 12% di atas `base`.
pub fn pressed(base: Rgba) -> Rgba {
    base.blend(rgba(0x0000001f))
}

fn channel_luminance(channel: f32) -> f32 {
    if channel <= 0.03928 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(color: Rgba) -> f32 {
    0.2126 * channel_luminance(color.r)
        + 0.7152 * channel_luminance(color.g)
        + 0.0722 * channel_luminance(color.b)
}

/// Rasio kontras WCAG antara dua warna.
pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

pub const FOCUS_RING_WIDTH: f32 = 2.0;
pub const FOCUS_RING_OFFSET: f32 = 2.0;

/// Focus ring `2 px` accent dengan offset `2 px` (docs/spec.md §6.2).
///
/// GPUI tidak punya `outline`; ring dibangun dari dua lapis box shadow: lapis
/// accent melebar sampai `offset + width`, lalu lapis canvas menutupi `offset`
/// pertama sehingga yang tersisa hanya cincin `2 px` pada jarak `2 px`.
pub fn focus_ring() -> Vec<BoxShadow> {
    let accent = Hsla::from(rgb(ACCENT));
    let gap = Hsla::from(rgb(CANVAS));
    vec![
        BoxShadow::new(px(0.0), px(0.0), accent)
            .blur_radius(px(0.0))
            .spread_radius(px(FOCUS_RING_OFFSET + FOCUS_RING_WIDTH)),
        BoxShadow::new(px(0.0), px(0.0), gap)
            .blur_radius(px(0.0))
            .spread_radius(px(FOCUS_RING_OFFSET)),
    ]
}

/// Teks tombol: hitam atau putih, mana yang kontrasnya lebih tinggi.
pub fn text_on(background: Rgba) -> Rgba {
    let black = rgb(0x000000);
    let white = rgb(0xffffff);
    if contrast_ratio(black, background) > contrast_ratio(white, background) {
        black
    } else {
        white
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = assert!(MIN_CLICK_TARGET >= 32.0);
    const _: () = assert!(TITLEBAR_BUTTON >= MIN_CLICK_TARGET);
    const _: () = assert!(BUTTON_WIDTH >= MIN_CLICK_TARGET);
    const _: () = assert!(BUTTON_HEIGHT >= MIN_CLICK_TARGET);
    const _: () = assert!(BUTTON_X[2] + BUTTON_WIDTH <= WINDOW_WIDTH);
    const _: () = assert!(BUTTON_Y + BUTTON_HEIGHT <= WINDOW_HEIGHT);
    const _: () = assert!(TIMER_X + TIMER_WIDTH <= WINDOW_WIDTH);
    const _: () = assert!(TIMER_Y + TIMER_HEIGHT <= BUTTON_Y);

    #[test]
    fn scrim_keeps_canvas_hue_with_alpha() {
        let scrim = titlebar_scrim();
        assert_eq!(scrim.r, canvas().r);
        assert_eq!(scrim.g, canvas().g);
        assert_eq!(scrim.b, canvas().b);
        // `rgba(15,17,21,0.72)`: 0xB8 / 255 = 0.7216, batas terdekat yang
        // dapat disimpan channel 8-bit.
        assert_eq!(scrim.a, 0xb8 as f32 / 255.0);
    }

    #[test]
    fn overlays_keep_base_hue_instead_of_replacing_it() {
        let base = rgb(START_BG);
        let hover = hovered(base);
        let press = pressed(base);

        assert!(hover.r >= base.r && hover.g >= base.g && hover.b >= base.b);
        assert!(press.r <= base.r && press.g <= base.g && press.b <= base.b);
        assert_eq!(hover.a, base.a);
        assert_eq!(press.a, base.a);
    }

    #[test]
    fn button_text_meets_wcag_aa_on_every_default_fill() {
        for fill in [START_BG, PAUSE_BG, RESET_BG] {
            let background = rgb(fill);
            let ratio = contrast_ratio(text_on(background), background);
            assert!(ratio >= 4.5, "kontras {fill:#x} hanya {ratio:.2}:1");
        }
    }

    #[test]
    fn focus_ring_is_two_px_wide_at_a_two_px_offset() {
        let ring = focus_ring();
        assert_eq!(ring.len(), 2, "ring = lapisan accent + lapisan gap");
        assert_eq!(
            ring[0].spread_radius,
            px(FOCUS_RING_OFFSET + FOCUS_RING_WIDTH)
        );
        assert_eq!(ring[1].spread_radius, px(FOCUS_RING_OFFSET));
        assert_eq!(ring[0].color, Hsla::from(rgb(ACCENT)));
        assert_eq!(ring[1].color, Hsla::from(rgb(CANVAS)));
    }

    #[test]
    fn text_on_picks_the_higher_contrast_candidate() {
        let light = rgb(0xffffff);
        let dark = rgb(0x0f1115);

        assert_eq!(text_on(light), rgb(0x000000));
        assert_eq!(text_on(dark), rgb(0xffffff));
    }
}
