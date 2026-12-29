use std::ops::Range;

use gpui::{
    App, Bounds, Context, ElementInputHandler, EntityInputHandler, EventEmitter, FocusHandle,
    Focusable, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Point, Render, ShapedLine, SharedString,
    StatefulInteractiveElement, Styled, TextAlign, TextRun, UTF16Selection, Window, actions,
    canvas, div, fill, point, px, size,
};

use crate::theme;

actions!(
    text_input,
    [
        DeleteBackward,
        DeleteForward,
        MoveLeft,
        MoveRight,
        SelectLeft,
        SelectRight
    ]
);

/// Teks input berubah; view induk menyimpan dan autosave.
pub(crate) struct TextChanged(pub String);

/// Input teks satu baris untuk **Label** dan warna.
pub(crate) struct TextInput {
    id: SharedString,
    aria_label: SharedString,
    focus_handle: FocusHandle,
    content: String,
    selected_range: Range<usize>,
    selection_reversed: bool,
    selecting: bool,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<gpui::Pixels>>,
}

impl TextInput {
    pub(crate) fn new(
        id: impl Into<SharedString>,
        aria_label: impl Into<SharedString>,
        content: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let end = content.len();
        Self {
            id: id.into(),
            aria_label: aria_label.into(),
            focus_handle: cx.focus_handle(),
            content,
            selected_range: end..end,
            selection_reversed: false,
            selecting: false,
            last_layout: None,
            last_bounds: None,
        }
    }

    pub(crate) fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }

    /// Ganti isi tanpa memancarkan event; dipakai saat nilai datang dari kontrol
    /// lain (drag, resize, Reset layout) agar input tidak memicu simpan balik.
    pub(crate) fn set_content(&mut self, content: String, cx: &mut Context<Self>) {
        let end = content.len();
        self.content = content;
        self.selected_range = end..end;
        self.selection_reversed = false;
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn index_for_position(&self, position: Point<gpui::Pixels>) -> usize {
        let (Some(bounds), Some(line)) = (self.last_bounds, self.last_layout.as_ref()) else {
            return 0;
        };
        if line.text != self.content {
            return 0;
        }
        line.closest_index_for_x(position.x - bounds.left())
    }

    fn replace(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let range = range.unwrap_or_else(|| self.selected_range.clone());
        let start = floor_boundary(&self.content, range.start.min(self.content.len()));
        let end = floor_boundary(&self.content, range.end.min(self.content.len())).max(start);
        let text = text.replace(['\n', '\r'], "");
        self.content.replace_range(start..end, &text);
        let cursor = start + text.len();
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        window.notify_text_input_changed(&self.focus_handle);
        window.notify_text_selection_changed(&self.focus_handle);
        cx.emit(TextChanged(self.content.clone()));
        cx.notify();
    }

    fn replace_utf16(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let range = range.map(|range| {
            utf16_to_byte(&self.content, range.start)..utf16_to_byte(&self.content, range.end)
        });
        self.replace(range, text, window, cx);
    }

    fn backspace(&mut self, _: &DeleteBackward, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let end = self.cursor_offset();
            self.replace(
                Some(previous_boundary(&self.content, end)..end),
                "",
                window,
                cx,
            );
        } else {
            self.replace(None, "", window, cx);
        }
    }

    fn delete(&mut self, _: &DeleteForward, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let start = self.cursor_offset();
            self.replace(
                Some(start..next_boundary(&self.content, start)),
                "",
                window,
                cx,
            );
        } else {
            self.replace(None, "", window, cx);
        }
    }

    fn move_left(&mut self, _: &MoveLeft, window: &mut Window, cx: &mut Context<Self>) {
        let offset = if self.selected_range.is_empty() {
            previous_boundary(&self.content, self.cursor_offset())
        } else {
            self.selected_range.start
        };
        self.move_to(offset, window, cx);
    }

    fn move_right(&mut self, _: &MoveRight, window: &mut Window, cx: &mut Context<Self>) {
        let offset = if self.selected_range.is_empty() {
            next_boundary(&self.content, self.cursor_offset())
        } else {
            self.selected_range.end
        };
        self.move_to(offset, window, cx);
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        let offset = previous_boundary(&self.content, self.cursor_offset());
        self.select_to(offset, window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        let offset = next_boundary(&self.content, self.cursor_offset());
        self.select_to(offset, window, cx);
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.selecting = true;
        let offset = self.index_for_position(event.position);
        if event.modifiers.shift {
            self.select_to(offset, window, cx);
        } else {
            self.move_to(offset, window, cx);
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.selecting {
            let offset = self.index_for_position(event.position);
            self.select_to(offset, window, cx);
        }
    }

    fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.selecting = false;
    }
}

impl EventEmitter<TextChanged> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn floor_boundary(text: &str, mut index: usize) -> usize {
    while !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn next_boundary(text: &str, index: usize) -> usize {
    text.char_indices()
        .find_map(|(offset, _)| (offset > index).then_some(offset))
        .unwrap_or(text.len())
}

fn previous_boundary(text: &str, index: usize) -> usize {
    text.char_indices()
        .rev()
        .find_map(|(offset, _)| (offset < index).then_some(offset))
        .unwrap_or(0)
}

fn utf16_to_byte(text: &str, utf16: usize) -> usize {
    text.char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
        .find(|index| text[..*index].encode_utf16().count() >= utf16)
        .unwrap_or(text.len())
}

fn byte_to_utf16(text: &str, byte: usize) -> usize {
    text[..byte].encode_utf16().count()
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = utf16_to_byte(&self.content, range_utf16.start)
            ..utf16_to_byte(&self.content, range_utf16.end);
        adjusted.replace(
            byte_to_utf16(&self.content, range.start)..byte_to_utf16(&self.content, range.end),
        );
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: byte_to_utf16(&self.content, self.selected_range.start)
                ..byte_to_utf16(&self.content, self.selected_range.end),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = utf16_to_byte(&self.content, range_utf16.start)
            ..utf16_to_byte(&self.content, range_utf16.end);
        self.selected_range = range.start..range.end.max(range.start);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {}

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_utf16(range, text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_utf16(range, text, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<gpui::Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<gpui::Pixels>> {
        let line = self.last_layout.as_ref()?;
        if line.text != self.content {
            return None;
        }
        let range = utf16_to_byte(&self.content, range_utf16.start)
            ..utf16_to_byte(&self.content, range_utf16.end);
        Some(Bounds::from_corners(
            point(bounds.left() + line.x_for_index(range.start), bounds.top()),
            point(bounds.left() + line.x_for_index(range.end), bounds.bottom()),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<gpui::Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        position: Point<gpui::Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(byte_to_utf16(
            &self.content,
            self.index_for_position(position),
        ))
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(byte_to_utf16(&self.content, self.content.len()))
    }
}

struct LabelPaintState {
    line: ShapedLine,
    selection: Option<gpui::PaintQuad>,
    caret: Option<gpui::PaintQuad>,
}

impl Render for TextInput {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div()
            .id(self.id.clone())
            .debug_selector({
                let id = self.id.clone();
                move || format!("control-{id}")
            })
            .key_context("TextInput")
            .track_focus(&self.focus_handle)
            .role(gpui::accesskit::Role::TextInput)
            .aria_label(self.aria_label.clone())
            .aria_value(self.content.clone())
            .relative()
            .w_full()
            .h(px(theme::INPUT_HEIGHT))
            .px(px(8.0))
            .flex()
            .items_center()
            .rounded(px(6.0))
            .border_1()
            .border_color(theme::border())
            .bg(theme::canvas())
            .text_size(px(theme::SETTINGS_BODY_FONT_SIZE))
            .text_color(theme::primary())
            .cursor(gpui::CursorStyle::IBeam)
            .focus_visible(|style| style.shadow(theme::focus_ring()))
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::move_left))
            .on_action(cx.listener(Self::move_right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .child(
                canvas(
                    {
                        let view = view.clone();
                        move |bounds, window, cx| {
                            let input = view.read(cx);
                            let style = window.text_style();
                            let line = window.text_system().shape_line(
                                SharedString::from(input.content.clone()),
                                px(theme::SETTINGS_BODY_FONT_SIZE),
                                &[TextRun {
                                    len: input.content.len(),
                                    font: style.font(),
                                    color: style.color,
                                    background_color: None,
                                    underline: None,
                                    strikethrough: None,
                                }],
                                None,
                            );
                            let selection = (!input.selected_range.is_empty()).then(|| {
                                fill(
                                    Bounds::from_corners(
                                        point(
                                            bounds.left()
                                                + line.x_for_index(input.selected_range.start),
                                            bounds.top(),
                                        ),
                                        point(
                                            bounds.left()
                                                + line.x_for_index(input.selected_range.end),
                                            bounds.bottom(),
                                        ),
                                    ),
                                    gpui::rgba(0x38bdf84d),
                                )
                            });
                            let caret = input.selected_range.is_empty().then(|| {
                                fill(
                                    Bounds::new(
                                        point(
                                            bounds.left() + line.x_for_index(input.cursor_offset()),
                                            bounds.top(),
                                        ),
                                        size(px(2.0), bounds.bottom() - bounds.top()),
                                    ),
                                    theme::accent(),
                                )
                            });
                            LabelPaintState {
                                line,
                                selection,
                                caret,
                            }
                        }
                    },
                    move |bounds, mut state, window, cx| {
                        window.handle_input(
                            &view.read(cx).focus_handle,
                            ElementInputHandler::new(bounds, view.clone()),
                            cx,
                        );
                        if let Some(selection) = state.selection.take() {
                            window.paint_quad(selection);
                        }
                        let line_height = window.line_height();
                        let _ = state.line.paint(
                            point(
                                bounds.left(),
                                bounds.top() + (bounds.size.height - line_height) / 2.0,
                            ),
                            line_height,
                            TextAlign::Left,
                            None,
                            window,
                            cx,
                        );
                        if view.read(cx).focus_handle.is_focused(window)
                            && let Some(caret) = state.caret.take()
                        {
                            window.paint_quad(caret);
                        }
                        view.update(cx, |input, _| {
                            input.last_layout = Some(state.line);
                            input.last_bounds = Some(bounds);
                        });
                    },
                )
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(px(8.0))
                .right(px(8.0)),
            )
    }
}
