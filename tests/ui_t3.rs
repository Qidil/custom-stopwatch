mod common;

use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use common::{DenyWrite, FakeTime, RejectFonts, click_selector, open_view};
use custom_stopwatch::assets::DataFolder;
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
