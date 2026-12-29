mod common;

use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use common::{
    DenyWrite, FakeTime, RejectFonts, click_selector, drag_selector, open_view, open_view_sized,
};
use custom_stopwatch::assets::DataFolder;
use custom_stopwatch::layout::Element;
use custom_stopwatch::settings::Settings;
use custom_stopwatch::timer::{Nanos, Phase};
use custom_stopwatch::view::StopwatchView;
use gpui::{Focusable, TestAppContext, VisualTestContext, point, px};

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("custom-stopwatch-t3-{name}"));
    let _ = fs::remove_dir_all(&root);
    root
}

fn font_with_family(family: &str) -> Vec<u8> {
    let encoded = family
        .encode_utf16()
        .flat_map(|unit| unit.to_be_bytes())
        .collect::<Vec<_>>();
    let name_table_length = 6 + 12 + encoded.len();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&[0, 1, 0, 0]);
    bytes.extend_from_slice(&1u16.to_be_bytes());
    bytes.extend_from_slice(&0u16.to_be_bytes());
    bytes.extend_from_slice(&0u16.to_be_bytes());
    bytes.extend_from_slice(&0u16.to_be_bytes());
    bytes.extend_from_slice(b"name");
    bytes.extend_from_slice(&0u32.to_be_bytes());
    bytes.extend_from_slice(&28u32.to_be_bytes());
    bytes.extend_from_slice(&(name_table_length as u32).to_be_bytes());
    bytes.extend_from_slice(&0u16.to_be_bytes());
    bytes.extend_from_slice(&1u16.to_be_bytes());
    bytes.extend_from_slice(&18u16.to_be_bytes());
    bytes.extend_from_slice(&3u16.to_be_bytes());
    bytes.extend_from_slice(&1u16.to_be_bytes());
    bytes.extend_from_slice(&0x0409u16.to_be_bytes());
    bytes.extend_from_slice(&1u16.to_be_bytes());
    bytes.extend_from_slice(&(encoded.len() as u16).to_be_bytes());
    bytes.extend_from_slice(&0u16.to_be_bytes());
    bytes.extend_from_slice(&encoded);
    bytes
}

fn label(view: &gpui::Entity<StopwatchView>, visual: &VisualTestContext) -> String {
    view.read_with(visual, |view, _| view.label().to_string())
}

fn phase(view: &gpui::Entity<StopwatchView>, visual: &VisualTestContext) -> Phase {
    view.read_with(visual, |view, _| view.phase())
}

fn font_family(view: &gpui::Entity<StopwatchView>, visual: &VisualTestContext) -> String {
    view.read_with(visual, |view, _| view.font_family().to_string())
}

fn error(view: &gpui::Entity<StopwatchView>, visual: &VisualTestContext) -> Option<String> {
    view.read_with(visual, |view, _| view.active_error().map(str::to_string))
}

fn focus_root(view: &gpui::Entity<StopwatchView>, visual: &mut VisualTestContext) {
    visual.update(|window, cx| view.focus_handle(cx).focus(window, cx));
}

fn open_text_tab(visual: &mut VisualTestContext) {
    click_selector(visual, "control-gear");
    click_selector(visual, "control-tab-teks");
}

#[gpui::test]
async fn label_defaults_to_stopwatch_at_the_default_position(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("label-default")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    assert_eq!(label(&view, &visual), "Stopwatch");
    let bounds = visual
        .debug_bounds("control-label")
        .expect("label selector");
    assert_eq!(bounds.origin, point(px(390.0), px(56.0)));
    assert_eq!(bounds.size.width, px(220.0));
    assert_eq!(bounds.size.height, px(32.0));
}

#[gpui::test]
async fn label_input_autosaves_and_empty_label_is_hidden_after_restart(cx: &mut TestAppContext) {
    let root = temp_root("label-persistence");
    let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
    let (view, mut visual) = open_view(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(data.clone()),
        true,
        cx,
    )
    .await;

    open_text_tab(&mut visual);
    click_selector(&mut visual, "control-label-input");
    visual.simulate_input("!");

    assert_eq!(label(&view, &visual), "Stopwatch!");
    assert_eq!(
        data.load_settings().expect("settings tersimpan").label(),
        "Stopwatch!"
    );

    for _ in 0.."Stopwatch!".len() {
        visual.simulate_keystrokes("backspace");
    }

    assert_eq!(label(&view, &visual), "");
    assert!(visual.debug_bounds("control-label").is_none());
    assert_eq!(
        data.load_settings().expect("settings tersimpan").label(),
        ""
    );

    let (restarted, mut restarted_visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;
    assert_eq!(label(&restarted, &restarted_visual), "");
    assert!(restarted_visual.debug_bounds("control-label").is_none());
}

#[gpui::test]
async fn gear_toggles_the_right_drawer_and_teks_tab(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("drawer")).expect("data folder"));
    let (_view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    assert!(visual.debug_bounds("control-drawer").is_none());
    click_selector(&mut visual, "control-gear");

    let drawer = visual
        .debug_bounds("control-drawer")
        .expect("drawer selector");
    assert_eq!(drawer.origin, point(px(680.0), px(36.0)));
    assert_eq!(drawer.size.width, px(320.0));
    assert_eq!(drawer.size.height, px(604.0));
    assert!(visual.debug_bounds("control-tab-teks").is_some());

    click_selector(&mut visual, "control-gear");
    assert!(visual.debug_bounds("control-drawer").is_none());
}

#[gpui::test]
async fn opening_the_drawer_keeps_the_default_layout(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("drawer-layout")).expect("data folder"));
    let (_view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;
    let selectors = [
        "control-label",
        "control-timer",
        "control-start",
        "control-pause",
        "control-reset",
    ];
    let closed = selectors.map(|selector| {
        visual
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("selector {selector} tidak ditemukan"))
    });

    click_selector(&mut visual, "control-gear");

    for (selector, expected) in selectors.into_iter().zip(closed) {
        assert_eq!(
            visual.debug_bounds(selector),
            Some(expected),
            "{selector} bergeser saat drawer dibuka"
        );
    }
}

#[gpui::test]
async fn text_input_suppresses_shortcuts_until_focus_leaves(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("shortcuts")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    open_text_tab(&mut visual);
    click_selector(&mut visual, "control-label-input");
    visual.simulate_input("qwert");

    assert_eq!(phase(&view, &visual), Phase::Idle);
    assert_eq!(label(&view, &visual), "Stopwatchqwert");

    focus_root(&view, &mut visual);
    visual.simulate_keystrokes("q");

    assert_eq!(phase(&view, &visual), Phase::Running);
}

#[gpui::test]
async fn keycap_click_is_suppressed_while_a_text_input_is_focused(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("keycap-suppression")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    open_text_tab(&mut visual);
    click_selector(&mut visual, "control-label-input");

    click_selector(&mut visual, "control-keycap-q");
    click_selector(&mut visual, "control-keycap-t");

    assert_eq!(phase(&view, &visual), Phase::Idle);
    assert!(!view.read_with(&visual, |view, _| view.hidden()));
    assert_eq!(label(&view, &visual), "Stopwatch");

    focus_root(&view, &mut visual);
    click_selector(&mut visual, "control-keycap-q");

    assert_eq!(phase(&view, &visual), Phase::Running);
}

#[gpui::test]
async fn shortcut_panel_hides_with_hidden_mode(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("shortcut-panel")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    assert!(visual.debug_bounds("control-shortcut-panel").is_some());
    assert!(visual.debug_bounds("control-shortcut-note").is_some());

    visual.simulate_keystrokes("t");

    assert!(view.read_with(&visual, |view, _| view.hidden()));
    assert!(visual.debug_bounds("control-shortcut-panel").is_none());
    assert!(visual.debug_bounds("control-shortcut-note").is_none());

    visual.simulate_keystrokes("t");

    assert!(!view.read_with(&visual, |view, _| view.hidden()));
    assert!(visual.debug_bounds("control-shortcut-panel").is_some());
    assert!(visual.debug_bounds("control-shortcut-note").is_some());
}

#[gpui::test]
async fn color_panel_keeps_hex_only_and_rejects_invalid_input(cx: &mut TestAppContext) {
    let root = temp_root("color-hex-only");
    let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
    let (view, mut visual) = open_view(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(data.clone()),
        true,
        cx,
    )
    .await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-tab-warna");

    for (input, preset) in [
        ("control-color-label", "control-swatch-label-0"),
        ("control-color-timer", "control-swatch-timer-0"),
        ("control-color-start", "control-swatch-start-0"),
        ("control-color-pause", "control-swatch-pause-0"),
        ("control-color-reset", "control-swatch-reset-0"),
        ("control-color-split", "control-swatch-split-0"),
    ] {
        assert!(
            visual.debug_bounds(input).is_some(),
            "input hex {input} tidak ditemukan"
        );
        assert!(
            visual.debug_bounds(preset).is_none(),
            "preset warna {preset} masih ada"
        );
    }

    click_selector(&mut visual, "control-color-start");
    for _ in 0.."#15803D".len() {
        visual.simulate_keystrokes("backspace");
    }
    visual.simulate_input("#00FF00");

    assert_eq!(
        view.read_with(&visual, |view, _| view.color(Element::Start)),
        0x00ff00
    );
    assert_eq!(
        data.load_settings()
            .expect("settings tersimpan")
            .color(Element::Start),
        0x00ff00
    );

    for _ in 0.."#00FF00".len() {
        visual.simulate_keystrokes("backspace");
    }
    visual.simulate_input("bukan-hex");

    assert_eq!(
        view.read_with(&visual, |view, _| view.color(Element::Start)),
        0x00ff00,
        "nilai lama harus dipertahankan"
    );
    assert!(visual.debug_bounds("control-settings-error").is_some());
}

#[gpui::test]
async fn shortcut_panel_moves_left_when_the_drawer_opens(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("panel-drawer")).expect("data folder"));
    let (_view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    let closed = visual
        .debug_bounds("control-shortcut-panel")
        .expect("panel shortcut");

    click_selector(&mut visual, "control-gear");

    let open = visual
        .debug_bounds("control-shortcut-panel")
        .expect("panel shortcut saat drawer terbuka");
    let drawer = visual
        .debug_bounds("control-drawer")
        .expect("drawer selector");

    assert!(open.origin.x < closed.origin.x, "panel harus bergeser kiri");
    assert!(
        open.origin.x + open.size.width <= drawer.origin.x,
        "panel tidak boleh terpotong drawer"
    );
}

#[gpui::test]
async fn shortcut_panel_fits_beside_the_drawer_at_minimum_size(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("panel-drawer-min")).expect("data folder"));
    let (_view, mut visual) = open_view_sized(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(data),
        true,
        720.0,
        480.0,
        cx,
    )
    .await;

    click_selector(&mut visual, "control-gear");

    let panel = visual
        .debug_bounds("control-shortcut-panel")
        .expect("panel shortcut");
    let note = visual
        .debug_bounds("control-shortcut-note")
        .expect("catatan shortcut");
    let drawer = visual
        .debug_bounds("control-drawer")
        .expect("drawer selector");

    assert!(
        panel.origin.x + panel.size.width <= drawer.origin.x,
        "panel terpotong drawer pada jendela minimum"
    );
    assert!(
        note.origin.x + note.size.width <= drawer.origin.x,
        "catatan shortcut terpotong drawer pada jendela minimum"
    );
}

/// Tombol aksi tidak boleh menimpa panel shortcut pada ukuran window mana pun
/// yang didukung, termasuk ukuran minimum `720x480`.
async fn assert_buttons_clear_panel(visual: &mut VisualTestContext, width: f32, height: f32) {
    let panel = visual
        .debug_bounds("control-shortcut-panel")
        .expect("panel shortcut");

    for selector in [
        "control-start",
        "control-pause",
        "control-reset",
        "control-split",
    ] {
        let button = visual
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("selector {selector} tidak ditemukan"));
        assert!(
            button.origin.y + button.size.height <= panel.origin.y,
            "{selector} menimpa panel shortcut pada {width}x{height}: tombol {}..{}, panel {}",
            button.origin.y,
            button.origin.y + button.size.height,
            panel.origin.y
        );
    }
}

#[gpui::test]
async fn action_buttons_stay_above_the_shortcut_panel(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("button-clamp")).expect("data folder"));
    let (_view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    assert_buttons_clear_panel(&mut visual, 1000.0, 640.0).await;
}

#[gpui::test]
async fn action_buttons_stay_above_the_shortcut_panel_at_minimum_size(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("button-clamp-min")).expect("data folder"));
    let (_view, mut visual) = open_view_sized(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(data),
        true,
        720.0,
        480.0,
        cx,
    )
    .await;

    assert_buttons_clear_panel(&mut visual, 720.0, 480.0).await;
}

#[gpui::test]
async fn resizing_an_element_handle_changes_its_size(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("layout-resize")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-timer");

    let before = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));
    drag_selector(&mut visual, "control-resize-timer", 60.0, 20.0);

    let after = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));

    assert!(
        after.width > before.width,
        "resize harus melebarkan Timer: {before:?} -> {after:?}"
    );
    assert!(
        after.height > before.height,
        "resize harus meninggikan Timer: {before:?} -> {after:?}"
    );
    assert_eq!(after.x, before.x, "resize tidak boleh menggeser posisi");
    assert_eq!(after.y, before.y, "resize tidak boleh menggeser posisi");
}

#[gpui::test]
async fn moving_an_element_changes_its_position(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("layout-move")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-timer");

    let before = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));
    drag_selector(&mut visual, "control-timer", 40.0, 30.0);

    let after = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));

    assert_eq!(after.x, before.x + 40.0);
    assert_eq!(after.y, before.y + 30.0);
    assert_eq!(after.width, before.width);
    assert_eq!(after.height, before.height);
}

#[gpui::test]
async fn an_empty_label_still_has_a_layout_target(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("label-empty-target")).expect("data folder"));
    let mut settings = Settings::default();
    settings.set_label("");
    data.save_settings(&settings).expect("settings disimpan");

    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    assert!(visual.debug_bounds("control-label").is_none());

    click_selector(&mut visual, "control-gear");

    assert!(
        visual.debug_bounds("control-label-target").is_some(),
        "Label kosong harus tetap punya target di Layout Mode"
    );

    let before = view.read_with(&visual, |view, _| view.layout_rect(Element::Label));
    drag_selector(&mut visual, "control-label-target", 25.0, 15.0);
    let after = view.read_with(&visual, |view, _| view.layout_rect(Element::Label));

    assert_eq!(after.x, before.x + 25.0);
    assert_eq!(after.y, before.y + 15.0);
}

#[gpui::test]
async fn label_selection_box_follows_the_rendered_text_width(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("label-selection")).expect("data folder"));
    let mut settings = Settings::default();
    settings.set_label("WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW");
    data.save_settings(&settings).expect("settings disimpan");

    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-label");

    let text = visual
        .debug_bounds("control-label-text")
        .expect("teks label");
    let selection = visual
        .debug_bounds("control-layout-selection")
        .expect("kotak seleksi");
    let minimum = px(Element::Label.minimum().0);

    assert_eq!(
        selection.size.width, text.size.width,
        "kotak seleksi harus selebar teks yang dirender"
    );
    assert!(
        selection.size.width >= minimum,
        "kotak seleksi tidak boleh lebih sempit dari minimum Label"
    );
    assert!(
        (selection.origin.x - text.origin.x).abs() <= px(1.0),
        "kotak seleksi harus sejajar teks: seleksi {}, teks {}",
        selection.origin.x,
        text.origin.x
    );
    assert!(
        (selection.origin.y - text.origin.y).abs() <= px(1.0),
        "posisi vertikal harus sejajar"
    );

    // Kotak seleksi tetap menjadi target drag dan resize untuk Label.
    let before = view.read_with(&visual, |view, _| view.layout_rect(Element::Label));
    drag_selector(&mut visual, "control-resize-label", 30.0, 0.0);
    let after = view.read_with(&visual, |view, _| view.layout_rect(Element::Label));

    assert!(
        after.width > before.width,
        "handle resize Label harus tetap berfungsi: {before:?} -> {after:?}"
    );
}

#[gpui::test]
async fn label_selection_box_shrinks_for_a_short_label(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("label-selection-short")).expect("data folder"));
    let mut settings = Settings::default();
    settings.set_label("x");
    data.save_settings(&settings).expect("settings disimpan");

    let (_view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-label");

    let text = visual
        .debug_bounds("control-label-text")
        .expect("teks label");
    let selection = visual
        .debug_bounds("control-layout-selection")
        .expect("kotak seleksi");
    let stored = px(220.0);

    assert!(
        selection.size.width < stored,
        "kotak seleksi harus lebih sempit dari rect tersimpan untuk label pendek"
    );
    assert!(
        selection.size.width >= text.size.width,
        "kotak seleksi tidak boleh memotong teks"
    );
    assert_eq!(
        selection.size.width,
        px(Element::Label.minimum().0),
        "label sangat pendek memakai lebar minimum elemen"
    );
}

#[gpui::test]
async fn layout_panel_edits_coordinates_directly(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("layout-fields")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-timer");

    for selector in [
        "control-layout-x",
        "control-layout-y",
        "control-layout-width",
        "control-layout-height",
    ] {
        assert!(
            visual.debug_bounds(selector).is_some(),
            "input {selector} tidak ditemukan"
        );
    }

    click_selector(&mut visual, "control-layout-x");
    for _ in 0..12 {
        visual.simulate_keystrokes("backspace");
    }
    visual.simulate_input("320");

    let rect = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));
    assert_eq!(rect.x, 320.0, "nilai x yang diketik harus diterapkan");
}

#[gpui::test]
async fn layout_panel_rejects_non_numeric_coordinates(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("layout-fields-invalid")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-timer");

    // Ketik di atas nilai yang ada: setiap keystroke diterapkan langsung, jadi
    // isi field selalu utuh dan hanya karakter terakhir yang tidak valid.
    let before = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));

    click_selector(&mut visual, "control-layout-x");
    visual.simulate_input("z");

    let after = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));

    assert_eq!(after, before, "nilai lama harus dipertahankan");
    assert!(
        visual.debug_bounds("control-settings-error").is_some(),
        "input tidak valid harus menampilkan error inline"
    );
}

#[gpui::test]
async fn layout_panel_clamps_typed_coordinates(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("layout-fields-clamp")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-timer");

    click_selector(&mut visual, "control-layout-width");
    for _ in 0..12 {
        visual.simulate_keystrokes("backspace");
    }
    visual.simulate_input("10");

    let rect = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));
    assert_eq!(rect.width, 120.0, "lebar harus di-clamp ke minimum Timer");
}

#[gpui::test]
async fn every_element_can_be_resized_from_its_handle(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("layout-resize-all")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");

    for (element, row, handle) in [
        (
            Element::Label,
            "control-layout-row-label",
            "control-resize-label",
        ),
        (
            Element::Timer,
            "control-layout-row-timer",
            "control-resize-timer",
        ),
        (
            Element::Start,
            "control-layout-row-start",
            "control-resize-start",
        ),
        (
            Element::Pause,
            "control-layout-row-pause",
            "control-resize-pause",
        ),
        (
            Element::Reset,
            "control-layout-row-reset",
            "control-resize-reset",
        ),
        (
            Element::Split,
            "control-layout-row-split",
            "control-resize-split",
        ),
    ] {
        click_selector(&mut visual, row);
        let before = view.read_with(&visual, |view, _| view.layout_rect(element));
        drag_selector(&mut visual, handle, 30.0, 20.0);
        let after = view.read_with(&visual, |view, _| view.layout_rect(element));

        assert!(
            after.width > before.width,
            "{element:?} tidak melebar: {before:?} -> {after:?}"
        );
        assert!(
            after.height > before.height,
            "{element:?} tidak meninggi: {before:?} -> {after:?}"
        );
        assert_eq!(after.x, before.x, "{element:?} bergeser saat resize");
        assert_eq!(after.y, before.y, "{element:?} bergeser saat resize");
    }
}

#[gpui::test]
async fn titlebar_drag_area_does_not_cover_the_buttons(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("titlebar-drag")).expect("data folder"));
    let (_view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    let drag = visual
        .debug_bounds("control-titlebar-drag")
        .expect("area drag titlebar");
    let gear = visual.debug_bounds("control-gear").expect("tombol gear");
    let fullscreen = visual
        .debug_bounds("control-fullscreen")
        .expect("tombol fullscreen");

    assert!(
        drag.origin.x + drag.size.width <= gear.origin.x,
        "area drag tidak boleh menutupi tombol gear"
    );
    assert!(
        gear.origin.x + gear.size.width <= fullscreen.origin.x,
        "gear harus berada di kiri tombol fullscreen"
    );
    assert_eq!(drag.size.height, px(36.0));
}

#[gpui::test]
async fn fullscreen_key_does_not_break_hidden_mode_or_the_drawer(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("fullscreen-state")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    assert!(visual.debug_bounds("control-drawer").is_some());

    visual.simulate_keystrokes("f11");

    assert!(visual.debug_bounds("control-drawer").is_some());
    assert!(!view.read_with(&visual, |view, _| view.hidden()));

    visual.simulate_keystrokes("t");

    assert!(view.read_with(&visual, |view, _| view.hidden()));
    assert!(visual.debug_bounds("control-drawer").is_none());

    visual.simulate_keystrokes("f11");

    assert!(view.read_with(&visual, |view, _| view.hidden()));
    assert!(visual.debug_bounds("control-drawer").is_none());
}

#[gpui::test]
async fn reset_layout_restores_defaults_and_syncs_the_fields(cx: &mut TestAppContext) {
    let data = Rc::new(DataFolder::at(temp_root("layout-reset")).expect("data folder"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    click_selector(&mut visual, "control-gear");
    click_selector(&mut visual, "control-layout-row-timer");
    drag_selector(&mut visual, "control-timer", 60.0, 40.0);

    let moved = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));
    assert_ne!(moved.x, 250.0);

    click_selector(&mut visual, "control-reset-layout");

    let reset = view.read_with(&visual, |view, _| view.layout_rect(Element::Timer));
    assert_eq!(reset.x, 250.0);
    assert_eq!(reset.y, 104.0);
    assert_eq!(reset.width, 500.0);
    assert_eq!(reset.height, 110.0);

    // Elemen lain tidak ikut berubah.
    assert_eq!(
        view.read_with(&visual, |view, _| view.layout_rect(Element::Label)),
        custom_stopwatch::layout::Rect {
            x: 390.0,
            y: 56.0,
            width: 220.0,
            height: 32.0
        }
    );
}

#[gpui::test]
async fn imported_font_is_copied_and_selected(cx: &mut TestAppContext) {
    let root = temp_root("font-import");
    let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
    let source = root.join("Test Font.ttf");
    fs::write(&source, font_with_family("Test Font")).expect("font sumber");
    let (view, mut visual) = open_view(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(data.clone()),
        true,
        cx,
    )
    .await;

    open_text_tab(&mut visual);
    click_selector(&mut visual, "control-import-font");
    assert!(visual.cx.did_prompt_for_paths());
    visual.cx.simulate_path_prompt_response({
        let source = source.clone();
        move |options| {
            assert!(options.files);
            assert!(!options.directories);
            assert!(!options.multiple);
            Some(vec![source])
        }
    });
    visual.run_until_parked();

    assert_eq!(font_family(&view, &visual), "Test Font");
    assert_eq!(error(&view, &visual), None);
    assert_eq!(
        data.fonts().expect("daftar font"),
        vec!["fonts/Test Font.ttf"]
    );
    assert_eq!(
        data.load_settings().expect("settings tersimpan").font(),
        Some("fonts/Test Font.ttf")
    );
}

#[gpui::test]
async fn failed_font_import_keeps_the_active_font(cx: &mut TestAppContext) {
    let root = temp_root("font-failed-import");
    let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
    let valid = root.join("Test Font.ttf");
    let invalid = root.join("rusak.ttf");
    fs::write(&valid, font_with_family("Test Font")).expect("font valid");
    fs::write(&invalid, b"bukan font").expect("font rusak");
    let (view, mut visual) = open_view(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(data.clone()),
        true,
        cx,
    )
    .await;

    open_text_tab(&mut visual);
    click_selector(&mut visual, "control-import-font");
    visual.cx.simulate_path_prompt_response({
        let valid = valid.clone();
        move |_| Some(vec![valid])
    });
    visual.run_until_parked();
    assert_eq!(font_family(&view, &visual), "Test Font");

    click_selector(&mut visual, "control-import-font");
    visual.cx.simulate_path_prompt_response({
        let invalid = invalid.clone();
        move |_| Some(vec![invalid])
    });
    visual.run_until_parked();

    assert_eq!(font_family(&view, &visual), "Test Font");
    let font_error = error(&view, &visual).expect("error font");
    assert!(
        visual.debug_bounds("control-settings-error").is_some(),
        "error font harus tampil di tab Teks"
    );

    click_selector(&mut visual, "control-label-input");
    visual.simulate_input("!");

    assert_eq!(error(&view, &visual).as_deref(), Some(font_error.as_str()));
    assert!(visual.debug_bounds("control-settings-error").is_some());

    click_selector(&mut visual, "control-font-JetBrains Mono");

    assert_eq!(font_family(&view, &visual), "JetBrains Mono");
    assert_eq!(error(&view, &visual), None);
    assert!(visual.debug_bounds("control-settings-error").is_none());
    assert_eq!(
        data.load_settings().expect("settings tersimpan").font(),
        None
    );
    assert!(!root.join("fonts").join("rusak.ttf").exists());
}

#[test]
fn rejected_font_import_keeps_the_persisted_active_font() {
    let dispatcher = gpui::TestDispatcher::new(0);
    let mut cx = gpui::TestAppContext::build_with_text_system(
        dispatcher.clone(),
        None,
        Arc::new(RejectFonts::new()),
    );
    let _entity_refcounts = cx.app.borrow().ref_counts_drop_handle();
    let exec = Arc::new(dispatcher.clone());
    gpui::ForegroundExecutor::new(exec).block_test(async {
        let root = temp_root("font-rejected");
        let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
        let valid = root.join("Active.ttf");
        let rejected = root.join("sumber").join("Active.ttf");
        fs::create_dir_all(rejected.parent().expect("folder sumber")).expect("folder sumber");
        fs::write(&valid, font_with_family("Active")).expect("font valid");
        fs::write(&rejected, font_with_family("Rejected")).expect("font ditolak");
        let (view, mut visual) = open_view(
            Rc::new(FakeTime::new(Nanos::ZERO)),
            Some(data.clone()),
            true,
            &mut cx,
        )
        .await;

        open_text_tab(&mut visual);
        click_selector(&mut visual, "control-import-font");
        visual.cx.simulate_path_prompt_response({
            let valid = valid.clone();
            move |_| Some(vec![valid])
        });
        visual.run_until_parked();
        assert_eq!(font_family(&view, &visual), "Active");

        click_selector(&mut visual, "control-import-font");
        visual.cx.simulate_path_prompt_response({
            let rejected = rejected.clone();
            move |_| Some(vec![rejected])
        });
        visual.run_until_parked();

        assert_eq!(font_family(&view, &visual), "Active");
        assert!(error(&view, &visual).is_some());
        assert_eq!(
            fs::read(root.join("fonts").join("Active.ttf")).expect("font aktif"),
            font_with_family("Active")
        );
        assert_eq!(
            data.load_settings().expect("settings tersimpan").font(),
            Some("fonts/Active.ttf")
        );
    });
}

#[gpui::test]
async fn missing_configured_font_falls_back_to_jetbrains_mono(cx: &mut TestAppContext) {
    let root = temp_root("font-missing");
    let data = Rc::new(DataFolder::at(root).expect("data folder"));
    let mut settings = Settings::default();
    settings
        .set_font(Some("fonts/hilang.ttf"))
        .expect("path font valid");
    data.save_settings(&settings).expect("settings disimpan");

    let (view, mut visual) = open_view(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(data.clone()),
        true,
        cx,
    )
    .await;

    assert_eq!(font_family(&view, &visual), "JetBrains Mono");
    assert!(error(&view, &visual).is_some());
    assert_eq!(
        data.load_settings().expect("settings tersimpan").font(),
        None
    );

    open_text_tab(&mut visual);
    assert!(visual.debug_bounds("control-settings-error").is_some());
}

#[gpui::test]
async fn deleting_data_folder_restores_default_settings(cx: &mut TestAppContext) {
    let root = temp_root("delete-data");
    let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
    let mut settings = Settings::default();
    settings.set_label("Sesi lama");
    data.save_settings(&settings).expect("settings disimpan");
    drop(data);
    fs::remove_dir_all(&root).expect("data folder dihapus");

    let recreated = Rc::new(DataFolder::at(root).expect("data folder dibuat ulang"));
    let (view, visual) = open_view(
        Rc::new(FakeTime::new(Nanos::ZERO)),
        Some(recreated),
        true,
        cx,
    )
    .await;

    assert_eq!(label(&view, &visual), "Stopwatch");
    assert_eq!(font_family(&view, &visual), "JetBrains Mono");
}

#[gpui::test]
async fn invalid_settings_fall_back_without_crashing(cx: &mut TestAppContext) {
    let root = temp_root("invalid-settings");
    let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
    fs::write(root.join("settings.json"), "{bukan json").expect("settings rusak");

    let (view, visual) = open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    assert_eq!(label(&view, &visual), "Stopwatch");
    assert_eq!(font_family(&view, &visual), "JetBrains Mono");
    assert_eq!(error(&view, &visual), None);
}

#[gpui::test]
async fn read_only_data_folder_reports_a_write_error_inline(cx: &mut TestAppContext) {
    let root = temp_root("read-only");
    let data = Rc::new(DataFolder::at(root.clone()).expect("data folder"));
    let _deny_write = DenyWrite::new(&root);
    let direct_error = data
        .save_settings(&Settings::default())
        .expect_err("folder read-only harus menolak tulis");
    assert!(direct_error.to_string().contains("tidak dapat ditulis"));
    let (view, mut visual) =
        open_view(Rc::new(FakeTime::new(Nanos::ZERO)), Some(data), true, cx).await;

    open_text_tab(&mut visual);
    click_selector(&mut visual, "control-label-input");
    visual.simulate_input("!");

    assert_eq!(label(&view, &visual), "Stopwatch!");
    let actual_error = error(&view, &visual);
    assert!(
        actual_error
            .as_deref()
            .is_some_and(|message| message.contains("tidak dapat ditulis")),
        "gagal tulis harus dilaporkan, state aktual: {actual_error:?}"
    );
    assert!(visual.debug_bounds("control-settings-error").is_some());
    assert!(!root.join("settings.json").exists());
}

#[gpui::test]
async fn data_folder_creation_failure_is_reported_without_a_view(_cx: &mut TestAppContext) {
    let root = temp_root("folder-failure");
    fs::create_dir_all(&root).expect("folder uji");
    let blocker = root.join("blocked");
    fs::write(&blocker, b"bukan folder").expect("berkas penghalang");

    let error = DataFolder::at(blocker).expect_err("folder harus gagal");

    assert!(error.to_string().contains("tidak dapat dibuat"));
    assert!(error.to_string().contains("blocked"));
}
