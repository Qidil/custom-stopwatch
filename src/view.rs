//! Root view GPUI: window chrome, **Timer**, dan tombol aksi.

use std::borrow::Cow;
use std::rc::Rc;
use std::time::Instant;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyView, App, AppContext, ClickEvent, Context, Div, FocusHandle, Focusable, FontWeight,
    InteractiveElement, IntoElement, KeyBinding, MouseButton, ParentElement, Render, Rgba,
    Stateful, StatefulInteractiveElement, Styled, Window, actions, div, px, rgb,
};

use crate::theme;
use crate::timer::{Action, Nanos, Phase, Stopwatch, format_elapsed};

actions!(stopwatch, [StartTimer, PauseTimer, ResetTimer]);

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

struct ActionButton {
    id: &'static str,
    label: &'static str,
    shortcut: &'static str,
    x: f32,
    fill: u32,
    enabled: bool,
}

pub struct StopwatchView {
    stopwatch: Stopwatch,
    time: Rc<dyn TimeSource>,
    focus_handle: FocusHandle,
}

impl StopwatchView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self::with_time_source(Rc::new(MonotonicTimeSource::new()), cx)
    }

    pub fn with_time_source(time: Rc<dyn TimeSource>, cx: &mut Context<Self>) -> Self {
        Self {
            stopwatch: Stopwatch::new(),
            time,
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn phase(&self) -> Phase {
        self.stopwatch.phase()
    }

    pub fn elapsed_text(&self) -> String {
        format_elapsed(self.stopwatch.elapsed(self.time.now()))
    }

    fn apply_action(&mut self, action: Action, cx: &mut Context<Self>) {
        self.stopwatch.apply(action, self.time.now());
        cx.notify();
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
            .font_family(theme::FONT_FAMILY)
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
            .tooltip(move |_, cx| AnyView::from(cx.new(|_| TooltipLabel(label))))
            // Tombol titlebar tidak boleh ikut memulai window move.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(on_press)
            .child(glyph)
    }

    fn render_titlebar(&self) -> impl IntoElement {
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
            .px(px(8.0))
            .on_mouse_down(MouseButton::Left, |event, window, _| {
                if event.click_count == 2 {
                    window.zoom_window();
                } else {
                    window.start_window_move();
                }
            })
            .child(
                div()
                    .text_size(px(theme::TITLEBAR_FONT_SIZE))
                    .font_family(theme::FONT_FAMILY)
                    .text_color(theme::muted())
                    .child("Stopwatch"),
            )
            .child(
                div()
                    .flex()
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
        on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        let ActionButton {
            id,
            label,
            shortcut,
            x,
            fill,
            enabled,
        } = spec;
        let base = rgb(fill);

        Self::control(
            id,
            theme::BUTTON_WIDTH,
            theme::BUTTON_HEIGHT,
            theme::BUTTON_RADIUS,
        )
        .absolute()
        .group(id)
        .left(px(x))
        .top(px(theme::BUTTON_Y))
        .border_1()
        .border_color(theme::control_border())
        .bg(base)
        .text_size(px(theme::BUTTON_FONT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::text_on(base))
        .role(gpui::accesskit::Role::Button)
        .aria_label(label)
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
        .child(
            div()
                .id(format!("{id}-label"))
                // Label bergeser 1 px saat tombol ditekan; hitbox tombol tetap
                // di tempat sehingga mouse-up tidak pernah meleset.
                .group_active(id, |style| style.relative().top(px(theme::PRESSED_SHIFT)))
                .child(label),
        )
    }

    fn render_canvas(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .bg(theme::canvas())
            .child(
                div()
                    .id("timer")
                    .debug_selector(|| "control-timer".to_string())
                    .absolute()
                    .left(px(theme::TIMER_X))
                    .top(px(theme::TIMER_Y))
                    .w(px(theme::TIMER_WIDTH))
                    .h(px(theme::TIMER_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(theme::TIMER_FONT_SIZE))
                    .line_height(px(theme::TIMER_FONT_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .font_family(theme::FONT_FAMILY)
                    .text_color(theme::primary())
                    .child(self.elapsed_text()),
            )
            .child(self.action_button(
                ActionButton {
                    id: "start",
                    label: "Start",
                    shortcut: "Q",
                    x: theme::BUTTON_X[0],
                    fill: theme::START_BG,
                    enabled: true,
                },
                cx.listener(|this, _, _, cx| this.apply_action(Action::Start, cx)),
            ))
            .child(self.action_button(
                ActionButton {
                    id: "pause",
                    label: "Pause",
                    shortcut: "W",
                    x: theme::BUTTON_X[1],
                    fill: theme::PAUSE_BG,
                    enabled: matches!(self.phase(), Phase::Running),
                },
                cx.listener(|this, _, _, cx| this.apply_action(Action::Pause, cx)),
            ))
            .child(self.action_button(
                ActionButton {
                    id: "reset",
                    label: "Reset",
                    shortcut: "R",
                    x: theme::BUTTON_X[2],
                    fill: theme::RESET_BG,
                    enabled: true,
                },
                cx.listener(|this, _, _, cx| this.apply_action(Action::Reset, cx)),
            ))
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

        div()
            .relative()
            .size_full()
            .bg(theme::canvas())
            .key_context("Stopwatch")
            .track_focus(&self.focus_handle)
            .on_action(
                cx.listener(|this, _: &StartTimer, _, cx| this.apply_action(Action::Start, cx)),
            )
            .on_action(
                cx.listener(|this, _: &PauseTimer, _, cx| this.apply_action(Action::Pause, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ResetTimer, _, cx| this.apply_action(Action::Reset, cx)),
            )
            .child(self.render_canvas(cx))
            .child(self.render_titlebar())
    }
}

struct TooltipLabel(&'static str);

impl Render for TooltipLabel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(6.0))
            .py(px(3.0))
            .rounded(px(4.0))
            .bg(theme::surface())
            .text_size(px(theme::TITLEBAR_FONT_SIZE))
            .font_family(theme::FONT_FAMILY)
            .text_color(theme::primary())
            .child(self.0)
    }
}

/// Daftarkan font bawaan (JetBrains Mono Regular + Bold).
pub fn register_fonts(cx: &App) -> gpui::Result<()> {
    cx.text_system().add_fonts(vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf")),
    ])
}

/// Binding keyboard tetap: `Q` Start, `W` Pause, `R` Reset.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("q", StartTimer, Some("Stopwatch")),
        KeyBinding::new("w", PauseTimer, Some("Stopwatch")),
        KeyBinding::new("r", ResetTimer, Some("Stopwatch")),
    ]);
}
