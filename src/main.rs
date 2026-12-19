#![windows_subsystem = "windows"]

use std::rc::Rc;

use gpui::{
    App, AppContext, Bounds, Focusable, IntoElement, ParentElement, QuitMode, Render, Styled,
    TaskExt, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_platform::application;

use custom_stopwatch::assets::DataFolder;
use custom_stopwatch::theme;
use custom_stopwatch::view::{StopwatchView, bind_keys, register_fonts};

/// Startup bisa gagal sebelum window utama ada (path `.exe`, folder `data\`,
/// font). Kegagalan ditampilkan di window sendiri, bukan panic.
fn report_startup_failure(cx: &mut App, message: String) {
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(560.0), px(200.0)),
                cx,
            ))),
            is_resizable: false,
            is_minimizable: false,
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Custom Stopwatch".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        },
        move |_, cx| cx.new(|_| FailureView { message }),
    )
    .detach_and_log_err(cx);
    cx.activate(true);
}

fn main() {
    let data_folder = match DataFolder::resolve() {
        Ok(folder) => folder,
        Err(error) => {
            let message = format!("Folder data tidak dapat disiapkan: {error}");
            return application()
                .with_quit_mode(QuitMode::LastWindowClosed)
                .run(|cx| report_startup_failure(cx, message));
        }
    };

    let data_folder = Rc::new(data_folder);
    application()
        .with_assets(data_folder.as_ref().clone())
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            if let Err(error) = register_fonts(cx) {
                return report_startup_failure(cx, format!("Font bawaan gagal dimuat: {error}"));
            }

            bind_keys(cx);

            let bounds = Bounds::centered(
                None,
                size(px(theme::WINDOW_WIDTH), px(theme::WINDOW_HEIGHT)),
                cx,
            );
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(
                        px(theme::WINDOW_MIN_WIDTH),
                        px(theme::WINDOW_MIN_HEIGHT),
                    )),
                    is_resizable: true,
                    is_minimizable: true,
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Stopwatch".into()),
                        appears_transparent: true,
                        traffic_light_position: None,
                    }),
                    ..Default::default()
                },
                move |window, cx| {
                    let view = cx.new(|cx| StopwatchView::with_data(data_folder.clone(), cx));
                    view.focus_handle(cx).focus(window, cx);
                    view
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

struct FailureView {
    message: String,
}

impl Render for FailureView {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(theme::canvas())
            .flex()
            .items_center()
            .justify_center()
            .px(px(24.0))
            .text_color(theme::primary())
            .child(self.message.clone())
    }
}
