use std::cell::Cell;
use std::rc::Rc;

use custom_stopwatch::timer::{Nanos, Phase};
use custom_stopwatch::view::{StopwatchView, TimeSource, bind_keys};
use gpui::{AppContext, Focusable, TestAppContext, VisualTestContext, point, px};

/// Sumber waktu palsu: waktu hanya berubah ketika tes memajukannya.
struct FakeTime(Cell<Nanos>);

impl FakeTime {
    fn new(now: Nanos) -> Self {
        Self(Cell::new(now))
    }

    fn advance_to(&self, now: Nanos) {
        self.0.set(now);
    }
}

impl TimeSource for FakeTime {
    fn now(&self) -> Nanos {
        self.0.get()
    }
}

async fn open_view(
    time: Rc<FakeTime>,
    focus: bool,
    cx: &mut TestAppContext,
) -> (gpui::Entity<StopwatchView>, VisualTestContext) {
    let window = cx
        .update(|cx| {
            bind_keys(cx);
            cx.open_window(Default::default(), move |window, cx| {
                let view = cx.new(|cx| StopwatchView::with_time_source(time, cx));
                if focus {
                    view.focus_handle(cx).focus(window, cx);
                }
                view
            })
        })
        .await
        .expect("window opens");

    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let view = window.root(&mut visual).expect("root view");
    (view, visual)
}

fn phase_of(view: &gpui::Entity<StopwatchView>, visual: &VisualTestContext) -> Phase {
    view.read_with(visual, |view, _| view.phase())
}

fn text_of(view: &gpui::Entity<StopwatchView>, visual: &VisualTestContext) -> String {
    view.read_with(visual, |view, _| view.elapsed_text())
}

fn click_selector(visual: &mut VisualTestContext, selector: &'static str) {
    let bounds = visual
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("selector {selector} tidak ditemukan"));
    // Hit test memakai posisi pointer terakhir, jadi pindahkan dulu ke target.
    visual.simulate_mouse_move(bounds.center(), None, gpui::Modifiers::none());
    visual.simulate_click(bounds.center(), gpui::Modifiers::none());
}

#[gpui::test]
async fn keyboard_q_starts_timer(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time, true, cx).await;

    visual.simulate_keystrokes("q");

    assert_eq!(phase_of(&view, &visual), Phase::Running);
}

#[gpui::test]
async fn keyboard_w_pauses_and_r_resets(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time.clone(), true, cx).await;

    visual.simulate_keystrokes("q");
    time.advance_to(Nanos::from_secs(5));
    visual.simulate_keystrokes("w");

    assert_eq!(phase_of(&view, &visual), Phase::Paused);
    assert_eq!(text_of(&view, &visual), "00:00:05.00");

    visual.simulate_keystrokes("r");

    assert_eq!(phase_of(&view, &visual), Phase::Idle);
    assert_eq!(text_of(&view, &visual), "00:00:00.00");
}

#[gpui::test]
async fn keyboard_shortcut_requires_window_focus(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time, false, cx).await;

    visual.simulate_keystrokes("q");

    assert_eq!(phase_of(&view, &visual), Phase::Idle);
}

#[gpui::test]
async fn clicking_start_button_enters_running(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time, true, cx).await;

    click_selector(&mut visual, "control-start");

    assert_eq!(phase_of(&view, &visual), Phase::Running);
}

#[gpui::test]
async fn pause_button_click_while_idle_is_ignored(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time, true, cx).await;

    click_selector(&mut visual, "control-pause");

    assert_eq!(phase_of(&view, &visual), Phase::Idle);
}

#[gpui::test]
async fn clicking_pause_then_reset_uses_same_actions_as_shortcuts(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time.clone(), true, cx).await;

    click_selector(&mut visual, "control-start");
    time.advance_to(Nanos::from_secs(2));
    click_selector(&mut visual, "control-pause");
    assert_eq!(text_of(&view, &visual), "00:00:02.00");

    click_selector(&mut visual, "control-reset");

    assert_eq!(phase_of(&view, &visual), Phase::Idle);
    assert_eq!(text_of(&view, &visual), "00:00:00.00");
}

#[gpui::test]
async fn reset_from_idle_is_a_no_op_click(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time, true, cx).await;

    click_selector(&mut visual, "control-reset");

    assert_eq!(phase_of(&view, &visual), Phase::Idle);
    assert_eq!(text_of(&view, &visual), "00:00:00.00");
}

#[gpui::test]
async fn elapsed_text_uses_injected_time_source(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time.clone(), true, cx).await;

    visual.simulate_keystrokes("q");
    time.advance_to(Nanos::from_secs(3_661).plus_nanos(500_000_000));

    assert_eq!(text_of(&view, &visual), "01:01:01.50");
}

#[gpui::test]
async fn default_layout_positions_timer_and_buttons(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (_view, mut visual) = open_view(time, true, cx).await;

    let timer = visual
        .debug_bounds("control-timer")
        .expect("timer selector");
    let start = visual
        .debug_bounds("control-start")
        .expect("start selector");
    let pause = visual
        .debug_bounds("control-pause")
        .expect("pause selector");
    let reset = visual
        .debug_bounds("control-reset")
        .expect("reset selector");

    assert_eq!(timer.origin, point(px(250.0), px(104.0)));
    assert_eq!(timer.size.width, px(500.0));
    assert_eq!(timer.size.height, px(110.0));
    assert_eq!(start.origin, point(px(258.0), px(384.0)));
    assert_eq!(pause.origin, point(px(382.0), px(384.0)));
    assert_eq!(reset.origin, point(px(506.0), px(384.0)));
}

#[gpui::test]
async fn titlebar_controls_expose_click_targets(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (_view, mut visual) = open_view(time, true, cx).await;

    let minimize = visual
        .debug_bounds("control-minimize")
        .expect("minimize selector");
    let close = visual
        .debug_bounds("control-close")
        .expect("close selector");

    assert_eq!(minimize.size.width, px(36.0));
    assert_eq!(minimize.size.height, px(36.0));
    assert_eq!(close.size.width, px(36.0));
    assert_eq!(close.size.height, px(36.0));
    assert_eq!(close.origin.x, minimize.origin.x + px(36.0));
}

#[gpui::test]
async fn click_on_canvas_changes_nothing(cx: &mut TestAppContext) {
    let time = Rc::new(FakeTime::new(Nanos::ZERO));
    let (view, mut visual) = open_view(time, true, cx).await;

    visual.simulate_click(point(px(10.0), px(600.0)), gpui::Modifiers::none());

    assert_eq!(phase_of(&view, &visual), Phase::Idle);
}
