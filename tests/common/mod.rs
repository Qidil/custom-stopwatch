#![allow(dead_code, reason = "helper dipakai oleh subset suite UI")]

use std::borrow::Cow;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use custom_stopwatch::assets::DataFolder;
use custom_stopwatch::timer::Nanos;
use custom_stopwatch::view::{StopwatchView, TimeSource, bind_keys};
use gpui::{
    AppContext, Bounds, DevicePixels, Focusable, Font, FontId, FontMetrics, FontRun, GlyphId,
    LineLayout, NoopTextSystem, Pixels, PlatformTextSystem, RenderGlyphParams, Size,
    TestAppContext, TextRenderingMode, VisualTestContext, point, px, size,
};

/// Text system uji yang menolak font dengan keluarga `Rejected`, tetapi
/// mendelegasikan perilaku lainnya ke `NoopTextSystem`.
pub struct RejectFonts(NoopTextSystem);

impl RejectFonts {
    pub fn new() -> Self {
        Self(NoopTextSystem::new())
    }
    fn is_rejected(fonts: &[Cow<'static, [u8]>]) -> bool {
        let rejected = "Rejected"
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect::<Vec<_>>();
        fonts.iter().any(|font| {
            font.windows(rejected.len())
                .any(|window| window == rejected.as_slice())
        })
    }
}

impl PlatformTextSystem for RejectFonts {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        if Self::is_rejected(&fonts) {
            return Err(std::io::Error::other("font ditolak GPUI").into());
        }
        self.0.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        self.0.all_font_names()
    }

    fn font_id(&self, descriptor: &Font) -> gpui::Result<FontId> {
        self.0.font_id(descriptor)
    }

    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.0.font_metrics(font_id)
    }

    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> gpui::Result<Bounds<f32>> {
        self.0.typographic_bounds(font_id, glyph_id)
    }

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> gpui::Result<Size<f32>> {
        self.0.advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: FontId, character: char) -> Option<GlyphId> {
        self.0.glyph_for_char(font_id, character)
    }

    fn glyph_raster_bounds(
        &self,
        params: &RenderGlyphParams,
    ) -> gpui::Result<Bounds<DevicePixels>> {
        self.0.glyph_raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> gpui::Result<(Size<DevicePixels>, Vec<u8>)> {
        self.0.rasterize_glyph(params, bounds)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.0.layout_line(text, font_size, runs)
    }

    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font_id, font_size)
    }
}

/// Sumber waktu palsu: waktu hanya berubah ketika tes memajukannya.
pub struct FakeTime(Cell<Nanos>);

impl FakeTime {
    pub fn new(now: Nanos) -> Self {
        Self(Cell::new(now))
    }

    pub fn advance_to(&self, now: Nanos) {
        self.0.set(now);
    }
}

impl TimeSource for FakeTime {
    fn now(&self) -> Nanos {
        self.0.get()
    }
}

pub async fn open_view(
    time: Rc<FakeTime>,
    data: Option<Rc<DataFolder>>,
    focus: bool,
    cx: &mut TestAppContext,
) -> (gpui::Entity<StopwatchView>, VisualTestContext) {
    open_view_sized(time, data, focus, 1000.0, 640.0, cx).await
}

pub async fn open_view_sized(
    time: Rc<FakeTime>,
    data: Option<Rc<DataFolder>>,
    focus: bool,
    width: f32,
    height: f32,
    cx: &mut TestAppContext,
) -> (gpui::Entity<StopwatchView>, VisualTestContext) {
    let window = cx
        .update(|cx| {
            bind_keys(cx);
            cx.open_window(
                gpui::WindowOptions {
                    window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds {
                        origin: point(px(0.0), px(0.0)),
                        size: size(px(width), px(height)),
                    })),
                    ..Default::default()
                },
                move |window, cx| {
                    let view =
                        cx.new(|cx| StopwatchView::with_time_source_and_data(time, data, cx));
                    if focus {
                        view.focus_handle(cx).focus(window, cx);
                    }
                    view
                },
            )
        })
        .await
        .expect("window opens");

    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let view = window.root(&mut visual).expect("root view");
    (view, visual)
}

pub fn click_selector(visual: &mut VisualTestContext, selector: &'static str) {
    let bounds = visual
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("selector {selector} tidak ditemukan"));
    // Hit test memakai posisi pointer terakhir, jadi pindahkan dulu ke target.
    visual.simulate_mouse_move(bounds.center(), None, gpui::Modifiers::none());
    visual.simulate_click(bounds.center(), gpui::Modifiers::none());
}

/// Tekan tombol kiri di pusat `selector`, geser sejauh `(dx, dy)` px, lalu lepas.
pub fn drag_selector(visual: &mut VisualTestContext, selector: &'static str, dx: f32, dy: f32) {
    let bounds = visual
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("selector {selector} tidak ditemukan"));
    let origin = bounds.center();
    let target = point(origin.x + px(dx), origin.y + px(dy));
    visual.simulate_mouse_move(origin, None, gpui::Modifiers::none());
    visual.simulate_mouse_down(origin, gpui::MouseButton::Left, gpui::Modifiers::none());
    visual.simulate_mouse_move(target, gpui::MouseButton::Left, gpui::Modifiers::none());
    visual.simulate_mouse_up(target, gpui::MouseButton::Left, gpui::Modifiers::none());
}

#[cfg(windows)]
pub struct DenyWrite {
    path: PathBuf,
    principal: String,
}

#[cfg(windows)]
impl DenyWrite {
    pub fn new(path: &Path) -> Self {
        let principal = std::env::var("USERNAME").expect("nama user Windows");
        let status = std::process::Command::new("icacls")
            .arg(path)
            .arg("/deny")
            .arg(format!("{principal}:(W)"))
            .status()
            .expect("icacls dijalankan");
        assert!(status.success(), "ACL tulis gagal dipasang");
        Self {
            path: path.to_path_buf(),
            principal,
        }
    }
}

#[cfg(windows)]
impl Drop for DenyWrite {
    fn drop(&mut self) {
        let _ = std::process::Command::new("icacls")
            .arg(&self.path)
            .arg("/remove:d")
            .arg(&self.principal)
            .status();
    }
}
