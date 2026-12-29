//! Token tema gelap netral untuk Custom Stopwatch.

use gpui::{BoxShadow, Hsla, Rgba, px, rgb, rgba};

pub const CANVAS: u32 = 0x0f1115;
pub const SURFACE: u32 = 0x161a20;
pub const BORDER: u32 = 0x2a3038;
pub const PRIMARY: u32 = 0xf2f4f8;
pub const MUTED: u32 = 0x9aa3af;
pub const ACCENT: u32 = 0x38bdf8;
pub const ERROR: u32 = 0xf87171;

pub const START_BG: u32 = 0x15803d;
pub const PAUSE_BG: u32 = 0xb45309;
pub const RESET_BG: u32 = 0xb91c1c;
pub const SPLIT_BG: u32 = 0x0369a1;
pub const CLOSE_HOVER_BG: u32 = 0xb91c1c;

pub const FONT_FAMILY: &str = "JetBrains Mono";

pub const TITLEBAR_HEIGHT: f32 = 36.0;
pub const TITLEBAR_BUTTON: f32 = 36.0;
pub const BUTTON_RADIUS: f32 = 8.0;
pub const TIMER_FONT_SIZE: f32 = 84.0;
pub const LABEL_FONT_SIZE: f32 = 20.0;
pub const SETTINGS_BODY_FONT_SIZE: f32 = 14.0;
pub const SETTINGS_HEADING_FONT_SIZE: f32 = 16.0;
pub const BUTTON_FONT_SIZE: f32 = 16.0;
pub const TITLEBAR_FONT_SIZE: f32 = 12.0;
pub const SPLIT_FONT_SIZE: f32 = 14.0;
pub const SPLIT_LINE_HEIGHT: f32 = 22.0;
pub const SPLIT_LIST_MAX_HEIGHT: f32 = 132.0;
pub const SPLIT_LIST_GAP: f32 = 12.0;
pub const KEYCAP_SIZE: f32 = 40.0;
pub const KEYCAP_FONT_SIZE: f32 = 14.0;
pub const KEYCAP_RADIUS: f32 = 6.0;
pub const KEYCAP_GAP: f32 = 8.0;
pub const KEYCAP_BOTTOM_MARGIN: f32 = 16.0;
pub const KEYCAP_CAPTION_HEIGHT: f32 = 16.0;
pub const SHORTCUT_NOTE_HEIGHT: f32 = 16.0;
/// Padding horizontal panel shortcut; vertikal nol agar tinggi area tetap.
pub const SHORTCUT_PANEL_PADDING: f32 = 8.0;
pub const RESIZE_HANDLE: f32 = 12.0;
pub const MIN_CLICK_TARGET: f32 = 32.0;
pub const DISABLED_OPACITY: f32 = 0.35;
pub const PRESSED_SHIFT: f32 = 1.0;
pub const DRAWER_WIDTH: f32 = 320.0;
pub const INPUT_HEIGHT: f32 = 36.0;

pub const WINDOW_WIDTH: f32 = 1000.0;
pub const WINDOW_HEIGHT: f32 = 640.0;
pub const WINDOW_MIN_WIDTH: f32 = 720.0;
pub const WINDOW_MIN_HEIGHT: f32 = 480.0;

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

pub fn error() -> Rgba {
    rgb(ERROR)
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

/// Batas atas panel Shortcut Note + Keycap pada client area setinggi `height`.
/// Susunannya dari bawah: margin, caption, gap dalam keycap, keycap, gap antar
/// baris, note. Padding panel hanya horizontal sehingga tinggi tidak bertambah.
pub fn keycap_area_top(height: f32) -> f32 {
    height - KEYCAP_STACK_HEIGHT
}

/// Tinggi seluruh tumpukan Shortcut Note + Keycap dari tepi bawah client area.
pub const KEYCAP_STACK_HEIGHT: f32 = KEYCAP_BOTTOM_MARGIN
    + KEYCAP_CAPTION_HEIGHT
    + KEYCAP_GAP
    + KEYCAP_SIZE
    + KEYCAP_GAP
    + SHORTCUT_NOTE_HEIGHT;

/// Surface panel shortcut ketika scrim digambar di atas `background` polos.
/// Produksi memakai `titlebar_scrim()` langsung karena Background bisa berupa
/// gambar; fungsi ini hanya dipakai untuk membuktikan kontras di atas warna.
#[cfg(test)]
pub fn shortcut_panel_surface(background: Rgba) -> Rgba {
    background.blend(titlebar_scrim())
}

/// Tinggi maksimum **Split List**: enam baris, atau ruang sampai area Keycap.
pub fn split_list_max_height(client_height: f32, top: f32) -> f32 {
    SPLIT_LIST_MAX_HEIGHT.min((keycap_area_top(client_height) - top).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: () = assert!(MIN_CLICK_TARGET >= 32.0);
    const _: () = assert!(TITLEBAR_BUTTON >= MIN_CLICK_TARGET);
    const _: () = assert!(KEYCAP_SIZE >= MIN_CLICK_TARGET);

    #[test]
    fn split_list_keeps_six_rows_at_both_window_sizes() {
        assert_eq!(split_list_max_height(WINDOW_HEIGHT, 226.0), 132.0);
        assert_eq!(split_list_max_height(WINDOW_MIN_HEIGHT, 226.0), 132.0);
    }

    #[test]
    fn keycap_area_reserves_every_vertical_layer() {
        assert_eq!(keycap_area_top(640.0), 640.0 - KEYCAP_STACK_HEIGHT);
        assert_eq!(KEYCAP_STACK_HEIGHT, 104.0);
        assert_eq!(keycap_area_top(WINDOW_MIN_HEIGHT), 376.0);
    }

    #[test]
    fn split_list_never_overlaps_the_shortcut_panel() {
        let top = 226.0;
        let height = split_list_max_height(300.0, top);
        assert_eq!(height, 0.0, "ruang negatif tidak boleh menghasilkan tinggi");
        assert!(keycap_area_top(300.0) <= top);

        let roomy = split_list_max_height(640.0, top);
        assert!(top + roomy <= keycap_area_top(640.0));
    }

    #[test]
    fn shortcut_panel_text_meets_aa_over_the_brightest_background() {
        for background in [rgb(0xffffff), rgb(0xf2f4f8), rgb(0x38bdf8)] {
            let surface = shortcut_panel_surface(background);
            let ratio = contrast_ratio(primary(), surface);
            assert!(ratio >= 4.5, "kontras caption hanya {ratio:.2}:1");
        }
    }

    #[test]
    fn split_list_shrinks_before_reaching_keycaps() {
        assert_eq!(split_list_max_height(300.0, 226.0), 0.0);
    }

    #[test]
    fn button_text_meets_wcag_aa_on_every_default_fill() {
        for fill in [START_BG, PAUSE_BG, RESET_BG, SPLIT_BG] {
            let background = rgb(fill);
            let ratio = contrast_ratio(text_on(background), background);
            assert!(ratio >= 4.5, "kontras {fill:#x} hanya {ratio:.2}:1");
        }
    }

    #[test]
    fn text_on_picks_the_higher_contrast_candidate() {
        assert_eq!(text_on(rgb(0xffffff)), rgb(0x000000));
        assert_eq!(text_on(rgb(CANVAS)), rgb(0xffffff));
    }
}
