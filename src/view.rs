//! Root view GPUI: window chrome, **Timer**, **Split List**, **Keycap**, **Label**,
//! **Background**, dan **Settings Drawer** empat tab.

use std::borrow::Cow;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyView, App, AppContext, ClickEvent, Context, Div, Entity, FocusHandle, Focusable, Font,
    FontWeight, ImageFormat, InteractiveElement, IntoElement, KeyBinding, MouseButton,
    MouseDownEvent, MouseMoveEvent, ObjectFit, ParentElement, PathPromptOptions, Render, Rgba,
    ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, Styled, StyledImage,
    Subscription, TextRun, Window, WindowControlArea, actions, div, img, px, rgb,
};

use crate::assets::{DataFolder, font_family};
use crate::layout::{Element, Rect};
use crate::settings::Settings;
use crate::text_input::{
    DeleteBackward, DeleteForward, MoveLeft, MoveRight, SelectLeft, SelectRight, TextChanged,
    TextInput,
};
use crate::theme;
use crate::timer::{Action, Nanos, Phase, Stopwatch, format_elapsed};

actions!(
    stopwatch,
    [
        StartTimer,
        PauseTimer,
        ResetTimer,
        SplitTimer,
        ToggleHidden,
        ToggleFullscreen
    ]
);

const SHORTCUT_NOTE: &str = "Q Start · W Pause · R Reset · E Split · T Hide/Unhide";

/// Empat field koordinat yang dapat diketik di panel Layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayoutField {
    X,
    Y,
    Width,
    Height,
}

impl LayoutField {
    const ALL: [LayoutField; 4] = [
        LayoutField::X,
        LayoutField::Y,
        LayoutField::Width,
        LayoutField::Height,
    ];

    fn key(self) -> &'static str {
        match self {
            LayoutField::X => "x",
            LayoutField::Y => "y",
            LayoutField::Width => "width",
            LayoutField::Height => "height",
        }
    }
}

/// Sumber waktu monotonic untuk view; dapat di-override pada tes.
pub trait TimeSource {
    fn now(&self) -> Nanos;
}

/// Sumber waktu berbasis `Instant`; titik referensi dibuat saat start.
pub struct MonotonicTimeSource {
    origin: Instant,
}

impl MonotonicTimeSource {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for MonotonicTimeSource {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeSource for MonotonicTimeSource {
    fn now(&self) -> Nanos {
        Nanos::from_nanos(self.origin.elapsed().as_nanos())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Layout,
    Warna,
    Background,
    Teks,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Layout, Tab::Warna, Tab::Background, Tab::Teks];

    fn key(self) -> &'static str {
        match self {
            Tab::Layout => "layout",
            Tab::Warna => "warna",
            Tab::Background => "background",
            Tab::Teks => "teks",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Tab::Layout => "Layout",
            Tab::Warna => "Warna",
            Tab::Background => "Background",
            Tab::Teks => "Teks",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragMode {
    Move,
    Resize,
}

#[derive(Debug, Clone, Copy)]
struct Drag {
    element: Element,
    mode: DragMode,
    origin: (f32, f32),
    rect: Rect,
}

struct ActionButton {
    id: &'static str,
    label: &'static str,
    shortcut: &'static str,
    rect: Rect,
    fill: u32,
    enabled: bool,
}

#[derive(Default)]
struct SplitList {
    rows: Vec<SharedString>,
}

impl Render for SplitList {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .children(self.rows.iter().cloned().enumerate().map(|(index, text)| {
                div()
                    .id(format!("split-row-{index}"))
                    .debug_selector(move || format!("split-row-{index}"))
                    .role(gpui::accesskit::Role::ListItem)
                    .aria_label(text.clone())
                    .flex()
                    .justify_center()
                    .child(text)
            }))
    }
}

pub struct StopwatchView {
    stopwatch: Stopwatch,
    time: Rc<dyn TimeSource>,
    focus_handle: FocusHandle,
    data: Option<Rc<DataFolder>>,
    settings: Settings,
    drawer_open: bool,
    tab: Tab,
    hidden: bool,
    selected: Element,
    drag: Option<Drag>,
    split_scroll: ScrollHandle,
    split_list: Entity<SplitList>,
    label_input: Entity<TextInput>,
    color_inputs: Vec<Entity<TextInput>>,
    layout_inputs: Vec<Entity<TextInput>>,
    /// Ukuran client area terakhir yang dirender; dipakai untuk memvalidasi
    /// koordinat yang diketik karena event input tidak membawa `Window`.
    client_size: (f32, f32),
    #[expect(
        dead_code,
        reason = "subscription menjaga observer input teks tetap hidup"
    )]
    subscriptions: Vec<Subscription>,
    active_font_family: SharedString,
    fonts: Vec<String>,
    background: Option<Arc<gpui::RenderImage>>,
    data_error: Option<String>,
    font_error: Option<String>,
    background_error: Option<String>,
    color_error: Option<String>,
    layout_error: Option<String>,
}

impl StopwatchView {
    pub fn with_data(data: Rc<DataFolder>, cx: &mut Context<Self>) -> Self {
        Self::with_time_source_and_data(Rc::new(MonotonicTimeSource::new()), Some(data), cx)
    }

    pub fn with_time_source_and_data(
        time: Rc<dyn TimeSource>,
        data: Option<Rc<DataFolder>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut settings = Settings::default();
        let mut data_error = None;
        let mut font_error = None;
        let mut fonts = Vec::new();
        if let Some(folder) = data.as_ref() {
            match folder.load_settings() {
                Ok(loaded) => settings = loaded,
                Err(source) => data_error = Some(source.to_string()),
            }
            match folder.fonts() {
                Ok(list) => fonts = list,
                Err(source) => font_error = Some(source.to_string()),
            }
        }

        let label_input =
            cx.new(|cx| TextInput::new("label-input", "Label", settings.label().to_string(), cx));
        let mut subscriptions = vec![
            cx.subscribe(&label_input, |this, _, event: &TextChanged, cx| {
                this.set_label(&event.0, cx)
            }),
        ];
        let color_inputs = Element::ALL
            .into_iter()
            .map(|element| {
                let input = cx.new(|cx| {
                    TextInput::new(
                        format!("color-{}", element.key()),
                        format!("Warna {}", element.name()),
                        format!("#{:06X}", settings.color(element)),
                        cx,
                    )
                });
                subscriptions.push(cx.subscribe(
                    &input,
                    move |this, _, event: &TextChanged, cx| {
                        this.set_color_from_input(element, &event.0, cx)
                    },
                ));
                input
            })
            .collect::<Vec<_>>();

        let layout_inputs = LayoutField::ALL
            .into_iter()
            .map(|field| {
                let input = cx.new(|cx| {
                    TextInput::new(
                        format!("layout-{}", field.key()),
                        format!("Layout {}", field.key()),
                        String::new(),
                        cx,
                    )
                });
                subscriptions.push(cx.subscribe(
                    &input,
                    move |this, _, event: &TextChanged, cx| {
                        this.set_layout_from_input(field, &event.0, cx)
                    },
                ));
                input
            })
            .collect::<Vec<_>>();

        let mut view = Self {
            stopwatch: Stopwatch::new(),
            time,
            focus_handle: cx.focus_handle(),
            data,
            settings,
            drawer_open: false,
            tab: Tab::default(),
            hidden: false,
            selected: Element::Timer,
            drag: None,
            split_scroll: ScrollHandle::new(),
            split_list: cx.new(|_| SplitList::default()),
            label_input,
            color_inputs,
            layout_inputs,
            client_size: (theme::WINDOW_WIDTH, theme::WINDOW_HEIGHT),
            subscriptions,
            active_font_family: SharedString::from(theme::FONT_FAMILY),
            fonts,
            background: None,
            data_error,
            font_error,
            background_error: None,
            color_error: None,
            layout_error: None,
        };
        if let Some(relative) = view.settings.font().map(str::to_string) {
            match view.load_font(&relative, cx) {
                Ok(family) => view.active_font_family = SharedString::from(family),
                Err(message) => {
                    view.font_error = Some(message);
                    view.settings
                        .set_font(None)
                        .expect("font bawaan tidak memakai path");
                    view.save(cx);
                }
            }
        }
        if let Some(relative) = view.settings.background().map(str::to_string) {
            match view.load_background(&relative, cx) {
                Ok(image) => view.background = Some(image),
                Err(message) => {
                    view.background_error = Some(message);
                    view.settings
                        .set_background(None)
                        .expect("background fallback tidak memakai path");
                    view.save(cx);
                }
            }
        }
        view
    }

    pub fn phase(&self) -> Phase {
        self.stopwatch.phase()
    }

    pub fn elapsed_text(&self) -> String {
        format_elapsed(self.stopwatch.elapsed(self.time.now()))
    }

    pub fn label(&self) -> &str {
        self.settings.label()
    }

    pub fn font_family(&self) -> &str {
        &self.active_font_family
    }

    pub fn hidden(&self) -> bool {
        self.hidden
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    pub fn selected(&self) -> Element {
        self.selected
    }

    pub fn color(&self, element: Element) -> u32 {
        self.settings.color(element)
    }

    pub fn background(&self) -> Option<&str> {
        self.settings.background()
    }

    pub fn has_background_image(&self) -> bool {
        self.background.is_some()
    }

    pub fn layout_rect(&self, element: Element) -> Rect {
        self.settings.layout().rect(element)
    }

    pub fn split_texts(&self) -> Vec<String> {
        self.stopwatch
            .splits()
            .iter()
            .enumerate()
            .map(|(index, split)| format!("Split {}  {}", index + 1, format_elapsed(*split)))
            .collect()
    }

    /// Error aktif: font, background, warna, layout, lalu folder data.
    pub fn active_error(&self) -> Option<&str> {
        self.font_error
            .as_deref()
            .or(self.background_error.as_deref())
            .or(self.color_error.as_deref())
            .or(self.layout_error.as_deref())
            .or(self.data_error.as_deref())
    }

    fn tab_error(&self, tab: Tab) -> Option<&str> {
        match tab {
            Tab::Teks => self.font_error.as_deref(),
            Tab::Background => self.background_error.as_deref(),
            Tab::Warna => self.color_error.as_deref(),
            Tab::Layout => self.layout_error.as_deref(),
        }
        .or(self.data_error.as_deref())
    }

    fn layout_mode(&self) -> bool {
        self.drawer_open && self.tab == Tab::Layout
    }

    fn sync_split_list(&mut self, cx: &mut Context<Self>) {
        let rows = self
            .split_texts()
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>();
        let split_list = self.split_list.clone();
        split_list.update(cx, |list, cx| {
            if list.rows != rows {
                list.rows = rows;
                cx.notify();
            }
        });
    }

    fn apply_action(&mut self, action: Action, cx: &mut Context<Self>) {
        self.stopwatch.apply(action, self.time.now());
        if action == Action::Reset {
            self.split_scroll.set_offset(gpui::Point::default());
        }
        self.sync_split_list(cx);
        cx.notify();
    }

    fn input_focused(&self, window: &Window, cx: &mut Context<Self>) -> bool {
        self.label_input.read(cx).is_focused(window)
            || self
                .color_inputs
                .iter()
                .any(|input| input.read(cx).is_focused(window))
    }

    /// Semua shortcut keyboard berhenti selama input teks fokus.
    fn apply_shortcut(&mut self, action: Action, window: &Window, cx: &mut Context<Self>) {
        if !self.input_focused(window, cx) {
            self.apply_action(action, cx);
        }
    }

    fn toggle_hidden(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.input_focused(window, cx) {
            return;
        }
        self.hidden = !self.hidden;
        if self.hidden {
            self.drawer_open = false;
            self.drag = None;
        }
        cx.notify();
    }

    /// Keycap `T` hanya boleh menyembunyikan; unhide wajib lewat keyboard.
    /// Klik Keycap memakai suppression yang sama dengan shortcut keyboard.
    fn hide(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.input_focused(window, cx) {
            return;
        }
        self.hidden = true;
        self.drawer_open = false;
        self.drag = None;
        cx.notify();
    }

    fn set_label(&mut self, label: &str, cx: &mut Context<Self>) {
        self.settings.set_label(label);
        self.save(cx);
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        if let Some(folder) = self.data.as_ref() {
            self.data_error = folder
                .save_settings(&self.settings)
                .err()
                .map(|source| source.to_string());
        }
        cx.notify();
    }

    /// Daftarkan font ke GPUI; pilihan aktif berubah hanya setelah ini berhasil.
    fn register_font(
        &self,
        relative: &str,
        bytes: Vec<u8>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        cx.text_system()
            .add_fonts(vec![Cow::Owned(bytes)])
            .map_err(|error| format!("font {relative} gagal dimuat: {error}"))
    }

    fn load_font(&self, relative: &str, cx: &mut Context<Self>) -> Result<String, String> {
        let folder = self
            .data
            .as_ref()
            .ok_or_else(|| "Folder data tidak tersedia".to_string())?;
        let bytes = folder
            .read_font(relative)
            .map_err(|error| error.to_string())?;
        let family = font_family(&bytes).map_err(|error| error.to_string())?;
        self.register_font(relative, bytes, cx)?;
        Ok(family)
    }

    fn set_active_font(&mut self, family: &str, relative: Option<&str>) {
        self.active_font_family = SharedString::from(family);
        self.settings
            .set_font(relative)
            .expect("path font sudah divalidasi");
    }

    fn select_font(&mut self, relative: Option<&str>, cx: &mut Context<Self>) {
        match relative {
            None => {
                self.set_active_font(theme::FONT_FAMILY, None);
                self.font_error = None;
                self.save(cx);
            }
            Some(relative) => match self.load_font(relative, cx) {
                Ok(family) => {
                    self.set_active_font(&family, Some(relative));
                    self.font_error = None;
                    self.save(cx);
                }
                Err(message) => {
                    self.font_error = Some(message);
                    cx.notify();
                }
            },
        }
    }

    fn import_font(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(folder) = self.data.clone() else {
            self.font_error = Some("Folder data tidak tersedia".to_string());
            cx.notify();
            return;
        };
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Pilih font TTF atau OTF".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| this.import_font_path(&folder, &path, cx))
                .ok();
        })
        .detach();
    }

    fn import_font_path(&mut self, folder: &DataFolder, path: &Path, cx: &mut Context<Self>) {
        let font = match folder.prepare_font(path) {
            Ok(font) => font,
            Err(source) => {
                self.font_error = Some(source.to_string());
                cx.notify();
                return;
            }
        };
        if let Err(message) = self.register_font(&font.relative, font.bytes.clone(), cx) {
            self.font_error = Some(message);
            cx.notify();
            return;
        }
        if let Err(source) = folder.store_font(&font.relative, &font.bytes) {
            self.font_error = Some(source.to_string());
            cx.notify();
            return;
        }
        if !self.fonts.contains(&font.relative) {
            self.fonts.push(font.relative.clone());
            self.fonts.sort();
        }
        self.set_active_font(&font.family, Some(&font.relative));
        self.font_error = None;
        self.save(cx);
    }

    fn load_background(
        &self,
        relative: &str,
        cx: &mut Context<Self>,
    ) -> Result<Arc<gpui::RenderImage>, String> {
        let folder = self
            .data
            .as_ref()
            .ok_or_else(|| "Folder data tidak tersedia".to_string())?;
        let bytes = folder
            .read_background(relative)
            .map_err(|error| error.to_string())?;
        let format = if relative.to_ascii_lowercase().ends_with(".png") {
            ImageFormat::Png
        } else {
            ImageFormat::Jpeg
        };
        gpui::Image::from_bytes(format, bytes)
            .to_image_data(cx.svg_renderer())
            .map_err(|error| format!("background {relative} gagal dimuat: {error}"))
    }

    fn select_background(&mut self, relative: Option<&str>, cx: &mut Context<Self>) {
        match relative {
            None => {
                self.background = None;
                self.settings
                    .set_background(None)
                    .expect("background fallback tidak memakai path");
                self.background_error = None;
                self.save(cx);
            }
            Some(relative) => match self.load_background(relative, cx) {
                Ok(image) => {
                    self.background = Some(image);
                    self.settings
                        .set_background(Some(relative))
                        .expect("path background sudah divalidasi");
                    self.background_error = None;
                    self.save(cx);
                }
                Err(message) => {
                    self.background_error = Some(message);
                    cx.notify();
                }
            },
        }
    }

    fn import_background(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(folder) = self.data.clone() else {
            self.background_error = Some("Folder data tidak tersedia".to_string());
            cx.notify();
            return;
        };
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Pilih gambar PNG atau JPG".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| {
                this.import_background_path(&folder, &path, cx)
            })
            .ok();
        })
        .detach();
    }

    fn import_background_path(&mut self, folder: &DataFolder, path: &Path, cx: &mut Context<Self>) {
        let relative = match folder.import_background(path) {
            Ok(relative) => relative,
            Err(source) => {
                self.background_error = Some(source.to_string());
                cx.notify();
                return;
            }
        };
        self.select_background(Some(&relative), cx);
    }

    fn set_color_from_input(&mut self, element: Element, hex: &str, cx: &mut Context<Self>) {
        match self.settings.set_color(element, hex) {
            Ok(()) => {
                self.color_error = None;
                self.save(cx);
            }
            Err(message) => {
                self.color_error = Some(message.to_string());
                cx.notify();
            }
        }
    }

    fn reset_layout(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.settings.reset_layout();
        self.drag = None;
        self.sync_layout_inputs(cx);
        self.save(cx);
    }

    /// Terapkan satu field koordinat yang diketik. Nilai non-angka ditolak dan
    /// nilai lama dipertahankan; angka valid di-clamp oleh model Layout.
    fn set_layout_from_input(&mut self, field: LayoutField, text: &str, cx: &mut Context<Self>) {
        let value = text
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite());
        let Some(value) = value else {
            self.layout_error = Some(format!("{} harus berupa angka", field.key()));
            cx.notify();
            return;
        };
        let mut rect = self.settings.layout().rect(self.selected);
        match field {
            LayoutField::X => rect.x = value,
            LayoutField::Y => rect.y = value,
            LayoutField::Width => rect.width = value,
            LayoutField::Height => rect.height = value,
        }
        let (width, height) = self.client_size;
        self.settings.layout_mut().set_rect(
            self.selected,
            rect,
            width,
            height,
            theme::keycap_area_top(height),
        );
        self.layout_error = None;
        // Field tidak disinkronkan di sini: menulis ulang saat mengetik akan
        // menempelkan digit berikutnya ke nilai hasil clamp. Sinkronisasi ulang
        // dilakukan saat elemen dipilih, drag selesai, atau layout di-reset.
        self.save(cx);
    }

    /// Tulis ulang isi input koordinat dari model, tanpa memancarkan event.
    fn sync_layout_inputs(&mut self, cx: &mut Context<Self>) {
        let rect = self.settings.layout().rect(self.selected);
        let values = [rect.x, rect.y, rect.width, rect.height];
        for (input, value) in self.layout_inputs.iter().zip(values) {
            let input = input.clone();
            input.update(cx, |input, cx| {
                input.set_content(format!("{}", value.round()), cx);
            });
        }
    }

    fn begin_drag(
        &mut self,
        element: Element,
        mode: DragMode,
        event: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        if !self.layout_mode() {
            return;
        }
        self.selected = element;
        self.drag = Some(Drag {
            element,
            mode,
            origin: (event.position.x.as_f32(), event.position.y.as_f32()),
            rect: self.settings.layout().rect(element),
        });
        self.sync_layout_inputs(cx);
        cx.notify();
    }

    fn drag_to(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag else {
            return;
        };
        let size = window.viewport_size();
        let (width, height) = (size.width.as_f32(), size.height.as_f32());
        let (dx, dy) = (
            event.position.x.as_f32() - drag.origin.0,
            event.position.y.as_f32() - drag.origin.1,
        );
        let layout = self.settings.layout_mut();
        match drag.mode {
            DragMode::Move => layout.move_element(
                drag.element,
                drag.rect.x + dx,
                drag.rect.y + dy,
                width,
                height,
            ),
            DragMode::Resize => layout.resize_element(
                drag.element,
                drag.rect.width + dx,
                drag.rect.height + dy,
                width,
                height,
            ),
        }
        cx.notify();
    }

    fn end_drag(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            self.sync_layout_inputs(cx);
            self.save(cx);
        }
    }

    /// Basis gaya bersama untuk tombol titlebar dan tombol aksi.
    fn control(id: &'static str, width: f32, height: f32, radius: f32) -> Stateful<Div> {
        div()
            .id(id)
            .w(px(width))
            .h(px(height))
            .debug_selector(move || format!("control-{id}"))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius))
    }

    fn titlebar_button(
        &self,
        id: &'static str,
        glyph: &'static str,
        label: &'static str,
        hover: Rgba,
        on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        Self::control(id, theme::TITLEBAR_BUTTON, theme::TITLEBAR_BUTTON, 6.0)
            .text_size(px(theme::TITLEBAR_FONT_SIZE))
            .text_color(theme::primary())
            .role(gpui::accesskit::Role::Button)
            .aria_label(label)
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .focus_visible(|style| style.shadow(theme::focus_ring()))
            .hover(|style| style.bg(hover))
            .active(|style| style.bg(theme::pressed(hover)))
            .tooltip({
                let font_family = self.active_font_family.clone();
                move |_, cx| {
                    AnyView::from(cx.new(|_| TooltipLabel {
                        text: label,
                        font_family: font_family.clone(),
                    }))
                }
            })
            // Tombol titlebar tidak boleh ikut memulai window move.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(on_press)
            .child(glyph)
    }

    fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // GPUI Windows tidak mengimplementasikan `start_window_move()`, jadi area
        // drag memakai `WindowControlArea::Drag` yang dipetakan ke `HTCAPTION`.
        // Area drag dipisah dari grup tombol: hit-test Windows menelan klik pada
        // elemen yang menandai dirinya sebagai area drag, termasuk anak-anaknya.
        div()
            .id("titlebar")
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w_full()
            .h(px(theme::TITLEBAR_HEIGHT))
            .flex()
            .items_center()
            .justify_between()
            .bg(theme::titlebar_scrim())
            .child(
                div()
                    .id("titlebar-drag")
                    .debug_selector(|| "control-titlebar-drag".to_string())
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .px(px(8.0))
                    .window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, |event, window, _| {
                        if event.click_count == 2 {
                            window.zoom_window();
                        }
                    })
                    .child(
                        div()
                            .text_size(px(theme::TITLEBAR_FONT_SIZE))
                            .text_color(theme::muted())
                            .child("Stopwatch"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .when(!self.hidden, |this| {
                        this.child(self.titlebar_button(
                            "gear",
                            "\u{2699}",
                            "Settings",
                            theme::hovered(theme::titlebar_scrim()),
                            cx.listener(|this, _, _, cx| {
                                this.drawer_open = !this.drawer_open;
                                this.drag = None;
                                cx.notify();
                            }),
                        ))
                    })
                    .child(self.titlebar_button(
                        "fullscreen",
                        "\u{26F6}",
                        "Fullscreen",
                        theme::hovered(theme::titlebar_scrim()),
                        |_, window, _| window.toggle_fullscreen(),
                    ))
                    .child(self.titlebar_button(
                        "minimize",
                        "\u{2013}",
                        "Minimize",
                        theme::hovered(theme::titlebar_scrim()),
                        |_, window, _| window.minimize_window(),
                    ))
                    .child(self.titlebar_button(
                        "close",
                        "\u{2715}",
                        "Close",
                        rgb(theme::CLOSE_HOVER_BG),
                        |_, window, _| window.remove_window(),
                    )),
            )
    }

    fn action_button(
        &self,
        spec: ActionButton,
        cx: &mut Context<Self>,
        on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let ActionButton {
            id,
            label,
            shortcut,
            rect,
            fill,
            enabled,
        } = spec;
        let base = rgb(fill);
        let layout_mode = self.layout_mode();

        Self::control(id, rect.width, rect.height, theme::BUTTON_RADIUS)
            .absolute()
            .group(id)
            .left(px(rect.x))
            .top(px(rect.y))
            .border_1()
            .border_color(theme::control_border())
            .bg(base)
            .text_size(px(theme::BUTTON_FONT_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::text_on(base))
            .role(gpui::accesskit::Role::Button)
            .aria_label(label)
            .aria_keyshortcuts(shortcut)
            .when(enabled && !layout_mode, |this| {
                this.focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .focus_visible(|style| style.shadow(theme::focus_ring()))
                    .hover(|style| style.bg(theme::hovered(base)))
                    .active(|style| style.bg(theme::pressed(base)))
            })
            .when(!enabled && !layout_mode, |this| {
                this.opacity(theme::DISABLED_OPACITY).cursor_not_allowed()
            })
            .when(layout_mode, |this| {
                this.cursor(gpui::CursorStyle::OpenHand).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event, _, cx| {
                        this.begin_drag(element_of(id), DragMode::Move, event, cx)
                    }),
                )
            })
            .on_click(move |event, window, cx| {
                if enabled && !layout_mode {
                    on_press(event, window, cx);
                }
            })
            .child(
                div()
                    .id(format!("{id}-label"))
                    // Label bergeser 1 px saat tombol ditekan; hitbox tombol tetap
                    // di tempat sehingga mouse-up tidak pernah meleset.
                    .group_active(id, |style| style.relative().top(px(theme::PRESSED_SHIFT)))
                    .child(label),
            )
    }

    fn render_split_list(&self, timer: Rect, client_height: f32, a11y: bool) -> impl IntoElement {
        let top = timer.y + timer.height + theme::SPLIT_LIST_GAP;
        let content_height = self.stopwatch.splits().len() as f32 * theme::SPLIT_LINE_HEIGHT;
        let height = theme::split_list_max_height(client_height, top).min(content_height);
        let rows = if a11y {
            self.split_list.clone().into_any_element()
        } else {
            self.split_list
                .clone()
                .cached(
                    gpui::StyleRefinement::default()
                        .w(px(timer.width))
                        .h(px(content_height)),
                )
                .into_any_element()
        };

        div()
            .id("split-list")
            .debug_selector(|| "split-list".to_string())
            .absolute()
            .left(px(timer.x))
            .top(px(top))
            .w(px(timer.width))
            .h(px(height))
            .overflow_y_scroll()
            .track_scroll(&self.split_scroll)
            .role(gpui::accesskit::Role::List)
            .aria_label("Split List")
            .text_size(px(theme::SPLIT_FONT_SIZE))
            .line_height(px(theme::SPLIT_LINE_HEIGHT))
            .text_color(rgb(self.settings.color(Element::Timer)))
            .child(rows)
    }

    fn keycap(
        &self,
        id: &'static str,
        shortcut: &'static str,
        caption: &'static str,
        fill: u32,
        enabled: bool,
        on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let base = rgb(fill);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(theme::KEYCAP_GAP))
            .child(
                Self::control(
                    id,
                    theme::KEYCAP_SIZE,
                    theme::KEYCAP_SIZE,
                    theme::KEYCAP_RADIUS,
                )
                .bg(base)
                .text_size(px(theme::KEYCAP_FONT_SIZE))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::text_on(base))
                .shadow(vec![gpui::BoxShadow::new(
                    px(0.0),
                    px(2.0),
                    gpui::Hsla::from(rgb(0x000000)),
                )])
                .role(gpui::accesskit::Role::Button)
                .aria_label(caption)
                .aria_keyshortcuts(shortcut)
                .when(enabled, |this| {
                    this.focusable()
                        .tab_stop(true)
                        .cursor_pointer()
                        .focus_visible(|style| style.shadow(theme::focus_ring()))
                        .hover(|style| style.bg(theme::hovered(base)))
                        .active(|style| style.bg(theme::pressed(base)))
                })
                .when(!enabled, |this| {
                    this.opacity(theme::DISABLED_OPACITY).cursor_not_allowed()
                })
                .on_click(move |event, window, cx| {
                    if enabled {
                        on_press(event, window, cx);
                    }
                })
                // Tanpa ini root view merebut fokus saat mouse-down, sehingga input
                // teks kehilangan fokus dan suppression Keycap tidak berlaku.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(shortcut.to_uppercase()),
            )
            .child(
                div()
                    .h(px(theme::KEYCAP_CAPTION_HEIGHT))
                    .text_size(px(theme::TITLEBAR_FONT_SIZE))
                    .text_color(theme::primary())
                    .child(caption),
            )
    }

    fn render_keycaps(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let running = matches!(self.phase(), Phase::Running);
        // Panel berpusat pada area di kiri drawer supaya tidak pernah terpotong.
        let inset = if self.drawer_open {
            theme::DRAWER_WIDTH
        } else {
            0.0
        };
        div()
            .id("keycaps")
            .debug_selector(|| "control-keycaps".to_string())
            .absolute()
            .left(px(0.0))
            .right(px(inset))
            .bottom(px(theme::KEYCAP_BOTTOM_MARGIN))
            .flex()
            .justify_center()
            .child(
                div()
                    .id("shortcut-panel")
                    .debug_selector(|| "control-shortcut-panel".to_string())
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(theme::KEYCAP_GAP))
                    .px(px(theme::SHORTCUT_PANEL_PADDING))
                    .rounded(px(theme::KEYCAP_RADIUS))
                    .bg(theme::titlebar_scrim())
                    .child(
                        div()
                            .id("shortcut-note")
                            .debug_selector(|| "control-shortcut-note".to_string())
                            .h(px(theme::SHORTCUT_NOTE_HEIGHT))
                            .max_w_full()
                            .truncate()
                            .text_size(px(theme::TITLEBAR_FONT_SIZE))
                            .text_color(theme::primary())
                            .child(SHORTCUT_NOTE),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(theme::KEYCAP_GAP))
                            .child(self.keycap(
                                "keycap-q",
                                "q",
                                "Start",
                                self.settings.color(Element::Start),
                                true,
                                cx.listener(|this, _, window, cx| {
                                    this.apply_shortcut(Action::Start, window, cx)
                                }),
                            ))
                            .child(self.keycap(
                                "keycap-w",
                                "w",
                                "Pause",
                                self.settings.color(Element::Pause),
                                running,
                                cx.listener(|this, _, window, cx| {
                                    this.apply_shortcut(Action::Pause, window, cx)
                                }),
                            ))
                            .child(self.keycap(
                                "keycap-r",
                                "r",
                                "Reset",
                                self.settings.color(Element::Reset),
                                true,
                                cx.listener(|this, _, window, cx| {
                                    this.apply_shortcut(Action::Reset, window, cx)
                                }),
                            ))
                            .child(self.keycap(
                                "keycap-e",
                                "e",
                                "Split",
                                self.settings.color(Element::Split),
                                running,
                                cx.listener(|this, _, window, cx| {
                                    this.apply_shortcut(Action::Split, window, cx)
                                }),
                            ))
                            .child(self.keycap(
                                "keycap-t",
                                "t",
                                "Hide/Unhide",
                                theme::BORDER,
                                true,
                                cx.listener(|this, _, window, cx| this.hide(window, cx)),
                            )),
                    ),
            )
    }

    fn render_canvas(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let layout = self.settings.layout().clamped_with_bottom_limit(
            size.width.as_f32(),
            size.height.as_f32(),
            theme::keycap_area_top(size.height.as_f32()),
        );
        let label = layout.rect(Element::Label);
        let timer = layout.rect(Element::Timer);
        let layout_mode = self.layout_mode();

        div()
            .id("canvas")
            .relative()
            .size_full()
            .bg(theme::canvas())
            .when_some(self.background.clone(), |this, image| {
                this.child(
                    img(image)
                        .id("background")
                        .debug_selector(|| "control-background".to_string())
                        .object_fit(ObjectFit::Cover)
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .w_full()
                        .h_full(),
                )
            })
            .when(!self.settings.label().is_empty(), |this| {
                this.child(
                    div()
                        .id("label")
                        .debug_selector(|| "control-label".to_string())
                        .absolute()
                        .left(px(label.x))
                        .top(px(label.y))
                        .w(px(label.width))
                        .h(px(label.height))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(theme::LABEL_FONT_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(self.settings.color(Element::Label)))
                        // Hanya di Layout Mode: teks satu baris supaya kotak seleksi
                        // bisa mengikuti lebar glyph. Mode normal tetap boleh wrap.
                        .when(layout_mode, gpui::Styled::whitespace_nowrap)
                        .when(layout_mode, |this| {
                            this.cursor(gpui::CursorStyle::OpenHand).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event, _, cx| {
                                    this.begin_drag(Element::Label, DragMode::Move, event, cx)
                                }),
                            )
                        })
                        .child(
                            div()
                                .id("label-text")
                                .debug_selector(|| "control-label-text".to_string())
                                .child(self.settings.label().to_string()),
                        ),
                )
            })
            // Label kosong tetap punya target di Layout Mode tanpa menampilkan teks.
            .when(layout_mode && self.settings.label().is_empty(), |this| {
                this.child(
                    div()
                        .id("label-target")
                        .debug_selector(|| "control-label-target".to_string())
                        .absolute()
                        .left(px(label.x))
                        .top(px(label.y))
                        .w(px(label.width))
                        .h(px(label.height))
                        .border_1()
                        .border_dashed()
                        .border_color(theme::border())
                        .cursor(gpui::CursorStyle::OpenHand)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event, _, cx| {
                                this.begin_drag(Element::Label, DragMode::Move, event, cx)
                            }),
                        ),
                )
            })
            .child(
                div()
                    .id("timer")
                    .debug_selector(|| "control-timer".to_string())
                    .absolute()
                    .left(px(timer.x))
                    .top(px(timer.y))
                    .w(px(timer.width))
                    .h(px(timer.height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(theme::TIMER_FONT_SIZE))
                    .line_height(px(theme::TIMER_FONT_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(self.settings.color(Element::Timer)))
                    .when(layout_mode, |this| {
                        this.cursor(gpui::CursorStyle::OpenHand).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event, _, cx| {
                                this.begin_drag(Element::Timer, DragMode::Move, event, cx)
                            }),
                        )
                    })
                    .child(self.elapsed_text()),
            )
            .when(!self.stopwatch.splits().is_empty(), |this| {
                this.child(self.render_split_list(
                    timer,
                    size.height.as_f32(),
                    window.is_a11y_active(),
                ))
            })
            .when(!self.hidden, |this| {
                this.child(self.action_button(
                    ActionButton {
                        id: "start",
                        label: "Start",
                        shortcut: "Q",
                        rect: layout.rect(Element::Start),
                        fill: self.settings.color(Element::Start),
                        enabled: true,
                    },
                    cx,
                    cx.listener(|this, _, _, cx| this.apply_action(Action::Start, cx)),
                ))
                .child(self.action_button(
                    ActionButton {
                        id: "pause",
                        label: "Pause",
                        shortcut: "W",
                        rect: layout.rect(Element::Pause),
                        fill: self.settings.color(Element::Pause),
                        enabled: matches!(self.phase(), Phase::Running),
                    },
                    cx,
                    cx.listener(|this, _, _, cx| this.apply_action(Action::Pause, cx)),
                ))
                .child(self.action_button(
                    ActionButton {
                        id: "reset",
                        label: "Reset",
                        shortcut: "R",
                        rect: layout.rect(Element::Reset),
                        fill: self.settings.color(Element::Reset),
                        enabled: true,
                    },
                    cx,
                    cx.listener(|this, _, _, cx| this.apply_action(Action::Reset, cx)),
                ))
                .child(self.action_button(
                    ActionButton {
                        id: "split",
                        label: "Split",
                        shortcut: "E",
                        rect: layout.rect(Element::Split),
                        fill: self.settings.color(Element::Split),
                        enabled: matches!(self.phase(), Phase::Running),
                    },
                    cx,
                    cx.listener(|this, _, _, cx| this.apply_action(Action::Split, cx)),
                ))
            })
            .when(layout_mode, |this| {
                this.child(self.render_selection(layout, window, cx))
            })
            .when(!self.hidden, |this| this.child(self.render_keycaps(cx)))
            .on_mouse_move(cx.listener(Self::drag_to))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.end_drag(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.end_drag(cx)),
            )
    }

    /// Lebar teks **Label** yang sebenarnya dirender pada font aktif.
    fn label_text_width(&self, window: &Window) -> f32 {
        let text = self.settings.label();
        if text.is_empty() {
            return 0.0;
        }
        let font = Font {
            family: self.active_font_family.clone(),
            weight: FontWeight::SEMIBOLD,
            ..Font::default()
        };
        window
            .text_system()
            .shape_line(
                SharedString::from(text),
                px(theme::LABEL_FONT_SIZE),
                &[TextRun {
                    len: text.len(),
                    font,
                    color: theme::primary().into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
                None,
            )
            .width()
            .as_f32()
    }

    /// Outline `2 px` accent + handle resize `12×12` untuk elemen terpilih.
    /// Untuk **Label**, kotaknya mengikuti lebar teks yang dirender, bukan lebar
    /// rect tersimpan, sehingga tidak pernah memotong glyph.
    fn render_selection(
        &self,
        layout: crate::layout::Layout,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let rect = layout.rect(self.selected);
        let key = self.selected.key();
        let (minimum_width, _) = self.selected.minimum();
        let (x, width) = if self.selected == Element::Label {
            // Teks Label selalu satu baris, jadi lebar glyph = lebar teks. Kotak
            // dipusatkan pada rect tersimpan dan tidak pernah lebih sempit dari
            // minimum elemen, supaya handle resize tetap terjangkau.
            let text_width = self.label_text_width(window).max(minimum_width);
            (rect.x + (rect.width - text_width) / 2.0, text_width)
        } else {
            (rect.x, rect.width)
        };
        div()
            .id("layout-selection")
            .debug_selector(|| "control-layout-selection".to_string())
            .absolute()
            .left(px(x))
            .top(px(rect.y))
            .w(px(width))
            .h(px(rect.height))
            .border_2()
            .border_color(theme::accent())
            .child(
                div()
                    .id(SharedString::from(format!("resize-{key}")))
                    .debug_selector(move || format!("control-resize-{key}"))
                    .absolute()
                    .right(px(0.0))
                    .bottom(px(0.0))
                    .w(px(theme::RESIZE_HANDLE))
                    .h(px(theme::RESIZE_HANDLE))
                    .bg(theme::accent())
                    .cursor(gpui::CursorStyle::ResizeUpLeftDownRight)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event, _, cx| {
                            this.begin_drag(this.selected, DragMode::Resize, event, cx);
                            // Tanpa ini event bubbling ke elemen induk dan drag
                            // kedua menimpa mode Resize dengan mode Move.
                            cx.stop_propagation();
                        }),
                    ),
            )
    }

    fn font_option(
        &self,
        id: String,
        name: String,
        selected: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> gpui::AnyElement {
        let base = if selected {
            theme::accent()
        } else {
            theme::border()
        };
        let selector = name.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || format!("control-font-{selector}"))
            .role(gpui::accesskit::Role::RadioButton)
            .aria_label(SharedString::from(name.clone()))
            .aria_selected(selected)
            .focusable()
            .tab_stop(true)
            .w_full()
            .h(px(theme::INPUT_HEIGHT))
            .px(px(8.0))
            .flex()
            .items_center()
            .rounded(px(6.0))
            .border_1()
            .border_color(base)
            .bg(theme::canvas())
            .text_size(px(theme::SETTINGS_BODY_FONT_SIZE))
            .text_color(theme::primary())
            .cursor_pointer()
            .focus_visible(|style| style.shadow(theme::focus_ring()))
            .hover(|style| style.bg(theme::hovered(theme::canvas())))
            .active(|style| style.bg(theme::pressed(theme::canvas())))
            .on_click(on_click)
            .child(name)
            .into_any_element()
    }

    fn panel_button(
        id: &'static str,
        label: &'static str,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        Self::control(id, 0.0, theme::INPUT_HEIGHT, 6.0)
            .w_full()
            .role(gpui::accesskit::Role::Button)
            .aria_label(label)
            .border_1()
            .border_color(theme::border())
            .bg(theme::canvas())
            .text_size(px(theme::SETTINGS_BODY_FONT_SIZE))
            .text_color(theme::primary())
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .focus_visible(|style| style.shadow(theme::focus_ring()))
            .hover(|style| style.bg(theme::hovered(theme::canvas())))
            .active(|style| style.bg(theme::pressed(theme::canvas())))
            .on_click(on_click)
            .child(label)
    }

    fn render_tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-tabs")
            .role(gpui::accesskit::Role::TabList)
            .aria_label("Pengaturan")
            .flex()
            .border_b_1()
            .border_color(theme::border())
            .children(Tab::ALL.into_iter().map(|tab| {
                let selected = self.tab == tab;
                div()
                    .id(SharedString::from(format!("tab-{}", tab.key())))
                    .debug_selector(move || format!("control-tab-{}", tab.key()))
                    .role(gpui::accesskit::Role::Tab)
                    .aria_label(tab.name())
                    .aria_selected(selected)
                    .flex_1()
                    .h(px(theme::INPUT_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_b_2()
                    .border_color(if selected {
                        theme::accent()
                    } else {
                        theme::surface()
                    })
                    .text_size(px(theme::SETTINGS_HEADING_FONT_SIZE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if selected {
                        theme::primary()
                    } else {
                        theme::muted()
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab = tab;
                        this.drag = None;
                        cx.notify();
                    }))
                    .child(tab.name())
            }))
    }

    fn render_layout_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-panel-layout")
            .debug_selector(|| "control-panel-layout".to_string())
            .role(gpui::accesskit::Role::TabPanel)
            .aria_label("Layout")
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(Element::ALL.into_iter().map(|element| {
                let selected = self.selected == element;
                div()
                    .id(SharedString::from(format!("layout-row-{}", element.key())))
                    .debug_selector(move || format!("control-layout-row-{}", element.key()))
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(if selected {
                        theme::accent()
                    } else {
                        theme::border()
                    })
                    .text_size(px(theme::SETTINGS_BODY_FONT_SIZE))
                    .text_color(theme::primary())
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = element;
                        this.sync_layout_inputs(cx);
                        cx.notify();
                    }))
                    .child(element.name())
            }))
            .child(
                div()
                    .id("layout-fields")
                    .debug_selector(|| "control-layout-fields".to_string())
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .text_size(px(theme::TITLEBAR_FONT_SIZE))
                    .text_color(theme::muted())
                    .child(self.selected.name())
                    .children(LayoutField::ALL.into_iter().zip(&self.layout_inputs).map(
                        |(field, input)| {
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(div().w(px(64.0)).child(field.key()))
                                .child(div().flex_1().child(input.clone()))
                        },
                    )),
            )
            .child(Self::panel_button(
                "reset-layout",
                "Reset layout",
                cx.listener(Self::reset_layout),
            ))
    }

    fn render_color_panel(&self) -> impl IntoElement {
        div()
            .id("settings-panel-warna")
            .debug_selector(|| "control-panel-warna".to_string())
            .role(gpui::accesskit::Role::TabPanel)
            .aria_label("Warna")
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(Element::ALL.into_iter().map(|element| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(theme::TITLEBAR_FONT_SIZE))
                            .text_color(theme::muted())
                            .child(element.name()),
                    )
                    .child(self.color_inputs[element.index()].clone())
            }))
    }

    fn render_background_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-panel-background")
            .debug_selector(|| "control-panel-background".to_string())
            .role(gpui::accesskit::Role::TabPanel)
            .aria_label("Background")
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .id("background-preview")
                    .debug_selector(|| "control-background-preview".to_string())
                    .w_full()
                    .h(px(120.0))
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(theme::border())
                    .bg(theme::canvas())
                    .when_some(self.background.clone(), |this, image| {
                        this.child(img(image).object_fit(ObjectFit::Cover).w_full().h_full())
                    }),
            )
            .child(
                div()
                    .text_size(px(theme::TITLEBAR_FONT_SIZE))
                    .text_color(theme::muted())
                    .child(
                        self.settings
                            .background()
                            .unwrap_or("Tanpa Background")
                            .to_string(),
                    ),
            )
            .child(Self::panel_button(
                "import-background",
                "Impor gambar PNG/JPG",
                cx.listener(Self::import_background),
            ))
            .child(Self::panel_button(
                "remove-background",
                "Remove",
                cx.listener(|this, _, _, cx| this.select_background(None, cx)),
            ))
    }

    fn render_text_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let builtin = self.settings.font().is_none();
        let mut options = vec![self.font_option(
            "font-builtin".to_string(),
            theme::FONT_FAMILY.to_string(),
            builtin,
            cx.listener(|this, _, _, cx| this.select_font(None, cx)),
        )];
        for relative in &self.fonts {
            let name = relative.rsplit('/').next().unwrap_or(relative).to_string();
            let selected = self.settings.font() == Some(relative.as_str());
            let relative = relative.clone();
            options.push(self.font_option(
                format!("font-{name}"),
                name,
                selected,
                cx.listener(move |this, _, _, cx| this.select_font(Some(relative.as_str()), cx)),
            ));
        }
        div()
            .id("settings-panel-teks")
            .debug_selector(|| "control-panel-teks".to_string())
            .role(gpui::accesskit::Role::TabPanel)
            .aria_label("Teks")
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(theme::TITLEBAR_FONT_SIZE))
                    .text_color(theme::muted())
                    .child("Label"),
            )
            .child(self.label_input.clone())
            .child(
                div()
                    .text_size(px(theme::TITLEBAR_FONT_SIZE))
                    .text_color(theme::muted())
                    .child("Custom Font"),
            )
            .child(
                div()
                    .id("font-options")
                    .debug_selector(|| "control-font-options".to_string())
                    .role(gpui::accesskit::Role::RadioGroup)
                    .aria_label("Custom Font")
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(options),
            )
            .child(Self::panel_button(
                "import-font",
                "Impor font TTF/OTF",
                cx.listener(Self::import_font),
            ))
    }

    fn render_drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-drawer")
            .debug_selector(|| "control-drawer".to_string())
            .absolute()
            .top(px(theme::TITLEBAR_HEIGHT))
            .right(px(0.0))
            .bottom(px(0.0))
            .w(px(theme::DRAWER_WIDTH))
            .border_l_1()
            .border_color(theme::border())
            .bg(theme::surface())
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(16.0))
            .text_color(theme::primary())
            .child(self.render_tabs(cx))
            .child(
                div()
                    .id("settings-body")
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .when_some(self.tab_error(self.tab), |this, message| {
                        this.child(self.render_error(message))
                    })
                    .when(self.tab == Tab::Layout, |this| {
                        this.child(self.render_layout_panel(cx))
                    })
                    .when(self.tab == Tab::Warna, |this| {
                        this.child(self.render_color_panel())
                    })
                    .when(self.tab == Tab::Background, |this| {
                        this.child(self.render_background_panel(cx))
                    })
                    .when(self.tab == Tab::Teks, |this| {
                        this.child(self.render_text_panel(cx))
                    }),
            )
    }

    fn render_error(&self, message: &str) -> impl IntoElement {
        div()
            .id("settings-error")
            .debug_selector(|| "control-settings-error".to_string())
            .role(gpui::accesskit::Role::Label)
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .border_1()
            .border_color(theme::error())
            .text_size(px(theme::TITLEBAR_FONT_SIZE))
            .text_color(theme::error())
            .child(message.to_string())
    }
}

fn element_of(id: &str) -> Element {
    match id {
        "start" => Element::Start,
        "pause" => Element::Pause,
        "reset" => Element::Reset,
        _ => Element::Split,
    }
}

impl Focusable for StopwatchView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for StopwatchView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // **Timer** disegarkan ulang tiap frame selama **Running**; akurasinya
        // tetap berasal dari sumber waktu monotonic, bukan dari jumlah frame.
        if matches!(self.phase(), Phase::Running) {
            window.request_animation_frame();
        }

        // Input koordinat memvalidasi terhadap client area terakhir yang dirender,
        // karena event input teks tidak membawa `Window`.
        let size = window.viewport_size();
        let client_size = (size.width.as_f32(), size.height.as_f32());
        if client_size != self.client_size {
            self.client_size = client_size;
            self.sync_layout_inputs(cx);
        }

        div()
            .relative()
            .size_full()
            .bg(theme::canvas())
            .font_family(self.active_font_family.clone())
            .key_context("Stopwatch")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &StartTimer, window, cx| {
                this.apply_shortcut(Action::Start, window, cx);
            }))
            .on_action(cx.listener(|this, _: &PauseTimer, window, cx| {
                this.apply_shortcut(Action::Pause, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ResetTimer, window, cx| {
                this.apply_shortcut(Action::Reset, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SplitTimer, window, cx| {
                this.apply_shortcut(Action::Split, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleHidden, window, cx| {
                this.toggle_hidden(window, cx);
            }))
            .on_action(cx.listener(|_, _: &ToggleFullscreen, window, _| {
                window.toggle_fullscreen();
            }))
            .child(self.render_canvas(window, cx))
            .child(self.render_titlebar(cx))
            .when(self.drawer_open && !self.hidden, |this| {
                this.child(self.render_drawer(cx))
            })
    }
}

struct TooltipLabel {
    text: &'static str,
    font_family: SharedString,
}

impl Render for TooltipLabel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("tooltip")
            .debug_selector(|| "control-tooltip".to_string())
            .px(px(6.0))
            .py(px(3.0))
            .rounded(px(4.0))
            .bg(theme::surface())
            .text_size(px(theme::TITLEBAR_FONT_SIZE))
            .font_family(self.font_family.clone())
            .text_color(theme::primary())
            .child(self.text)
    }
}

/// Daftarkan font bawaan (JetBrains Mono Regular + Bold).
pub fn register_fonts(cx: &App) -> gpui::Result<()> {
    cx.text_system().add_fonts(vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf")),
    ])
}

/// Binding keyboard tetap: `Q` Start, `W` Pause, `R` Reset, `E` Split, `T` Hide/Unhide,
/// `F11` Fullscreen.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("q", StartTimer, Some("Stopwatch && !TextInput")),
        KeyBinding::new("w", PauseTimer, Some("Stopwatch && !TextInput")),
        KeyBinding::new("r", ResetTimer, Some("Stopwatch && !TextInput")),
        KeyBinding::new("e", SplitTimer, Some("Stopwatch && !TextInput")),
        KeyBinding::new("t", ToggleHidden, Some("Stopwatch && !TextInput")),
        KeyBinding::new("f11", ToggleFullscreen, Some("Stopwatch && !TextInput")),
        KeyBinding::new("backspace", DeleteBackward, Some("TextInput")),
        KeyBinding::new("delete", DeleteForward, Some("TextInput")),
        KeyBinding::new("left", MoveLeft, Some("TextInput")),
        KeyBinding::new("right", MoveRight, Some("TextInput")),
        KeyBinding::new("shift-left", SelectLeft, Some("TextInput")),
        KeyBinding::new("shift-right", SelectRight, Some("TextInput")),
    ]);
}
