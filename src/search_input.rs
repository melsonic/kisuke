use std::ops::Range;

use gpui::{
    Bounds, ClipboardItem, ContentMask, Context, CursorStyle, ElementInputHandler,
    EntityInputHandler, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, PathBuilder, Pixels, Point, ShapedLine, SharedString, TextRun, UTF16Selection,
    Window, canvas, div, fill, point, prelude::*, px, rgb, rgba, size,
};

use crate::theme::{GRAY_700, Theme};
use crate::zoom::ui_px;

pub struct SearchInput {
    text: String,
    caret: usize,
    anchor: usize,
    selecting: bool,
    marked: Option<Range<usize>>,
    layout: Option<(ShapedLine, Bounds<Pixels>, Pixels)>,
    pub focus: FocusHandle,
    pub theme: Theme,
}

pub struct SearchEdited;

impl EventEmitter<SearchEdited> for SearchInput {}

impl SearchInput {
    pub fn new(cx: &mut Context<Self>, theme: Theme) -> Self {
        Self {
            text: String::new(),
            caret: 0,
            anchor: 0,
            selecting: false,
            marked: None,
            layout: None,
            focus: cx.focus_handle(),
            theme,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.replace(0..self.text.len(), "", cx);
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }

    fn move_caret(&mut self, offset: usize, extend: bool) {
        self.caret = offset;
        if !extend {
            self.anchor = offset;
        }
    }

    fn previous_boundary(&self) -> usize {
        self.text[..self.caret]
            .char_indices()
            .next_back()
            .map_or(0, |(start, _)| start)
    }

    fn next_boundary(&self) -> usize {
        self.text[self.caret..]
            .chars()
            .next()
            .map_or(self.caret, |ch| self.caret + ch.len_utf8())
    }

    fn replace(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Self>) {
        let text = text.replace(['\r', '\n', '\t'], " ");
        let end = range.start + text.len();
        self.text.replace_range(range, &text);
        self.move_caret(end, false);
        self.marked = None;
        cx.emit(SearchEdited);
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let command = key.modifiers.platform || key.modifiers.control;
        let extend = key.modifiers.shift;
        let selection = self.selection();
        match (command, key.key.as_str()) {
            (true, "a") => {
                self.anchor = 0;
                self.caret = self.text.len();
            }
            (true, "c" | "x") => {
                if !selection.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.text[selection.clone()].to_owned(),
                    ));
                    if key.key == "x" {
                        self.replace(selection, "", cx);
                    }
                }
            }
            (true, "v") => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.replace(selection, &text, cx);
                }
            }
            (false, "escape") if !self.text.is_empty() => self.clear(cx),
            (false, "backspace" | "delete") => {
                let range = if !selection.is_empty() {
                    selection
                } else if key.key == "backspace" {
                    self.previous_boundary()..self.caret
                } else {
                    self.caret..self.next_boundary()
                };
                self.replace(range, "", cx);
            }
            (false, "home") => self.move_caret(0, extend),
            (false, "end") => self.move_caret(self.text.len(), extend),
            (false, "left") => self.move_caret(
                if !extend && !selection.is_empty() {
                    selection.start
                } else {
                    self.previous_boundary()
                },
                extend,
            ),
            (false, "right") => self.move_caret(
                if !extend && !selection.is_empty() {
                    selection.end
                } else {
                    self.next_boundary()
                },
                extend,
            ),
            (false, _) => match key.key_char.as_deref() {
                Some(text) if !text.chars().any(char::is_control) => {
                    self.replace(self.edit_range(None), text, cx);
                }
                _ => return,
            },
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn index_at(&self, position: Point<Pixels>) -> Option<usize> {
        let (line, bounds, offset) = self.layout.as_ref()?;
        let index = line.closest_index_for_x(position.x - bounds.left() + *offset);
        Some(self.text.floor_char_boundary(index))
    }

    fn edit_range(&self, requested: Option<Range<usize>>) -> Range<usize> {
        requested
            .map(|range| byte_offset(&self.text, range.start)..byte_offset(&self.text, range.end))
            .or(self.marked.clone())
            .unwrap_or_else(|| self.selection())
    }

    fn utf16_offset(&self, byte: usize) -> usize {
        self.text[..byte].encode_utf16().count()
    }
}

fn byte_offset(text: &str, utf16_offset: usize) -> usize {
    let mut utf16 = 0;
    for (byte, ch) in text.char_indices() {
        if utf16 >= utf16_offset {
            return byte;
        }
        utf16 += ch.len_utf16();
    }
    text.len()
}

impl EntityInputHandler for SearchInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let start = byte_offset(&self.text, range.start);
        let end = byte_offset(&self.text, range.end);
        *actual = Some(self.utf16_offset(start)..self.utf16_offset(end));
        Some(self.text[start..end].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let selection = self.selection();
        Some(UTF16Selection {
            range: self.utf16_offset(selection.start)..self.utf16_offset(selection.end),
            reversed: self.caret < self.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked
            .as_ref()
            .map(|range| self.utf16_offset(range.start)..self.utf16_offset(range.end))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = None;
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace(self.edit_range(range), text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.edit_range(range);
        let start = range.start;
        self.replace(range, text, cx);
        let end = self.caret;
        self.marked = (start != end).then_some(start..end);
        if let Some(selection) = selection {
            let inserted = &self.text[start..end];
            self.anchor = start + byte_offset(inserted, selection.start);
            self.caret = start + byte_offset(inserted, selection.end);
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let (line, bounds, offset) = self.layout.as_ref()?;
        let start =
            bounds.left() + line.x_for_index(byte_offset(&self.text, range.start)) - *offset;
        let end = bounds.left() + line.x_for_index(byte_offset(&self.text, range.end)) - *offset;
        Some(Bounds::new(
            point(start, bounds.top()),
            size((end - start).max(px(1.)), bounds.size.height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        self.index_at(position).map(|byte| self.utf16_offset(byte))
    }
}

impl Render for SearchInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.theme.palette();
        let focused = self.focus.is_focused(window);
        let focus = self.focus.clone();
        let view = cx.entity();
        let paint = view.clone();
        let field = div()
            .id("lab-search-text")
            .track_focus(&self.focus)
            .cursor(CursorStyle::IBeam)
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus);
                    let offset = this.index_at(event.position).unwrap_or(this.text.len());
                    this.move_caret(offset, event.modifiers.shift);
                    this.selecting = true;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.selecting
                    && let Some(offset) = this.index_at(event.position)
                {
                    this.move_caret(offset, true);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.selecting = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.selecting = false),
            )
            .flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .gap_2()
            .child(
                canvas(
                    |bounds, _, _| bounds.origin,
                    move |_, origin, window, _| {
                        let rem = window.rem_size();
                        let scaled = |value| ui_px(value).to_pixels(rem);
                        let at = |x, y| origin + point(scaled(x), scaled(y));
                        let radii = point(scaled(4.5), scaled(4.5));
                        let mut icon = PathBuilder::stroke(scaled(1.5));
                        icon.move_to(at(11., 6.5));
                        icon.arc_to(radii, px(0.), false, true, at(2., 6.5));
                        icon.arc_to(radii, px(0.), false, true, at(11., 6.5));
                        icon.move_to(at(10., 10.));
                        icon.line_to(at(14., 14.));
                        if let Ok(path) = icon.build() {
                            window.paint_path(path, rgb(GRAY_700));
                        }
                    },
                )
                .size(ui_px(16.))
                .flex_none(),
            )
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let field = view.read(cx);
                        let placeholder = field.text.is_empty();
                        let text: SharedString = if placeholder {
                            "Search labs…".into()
                        } else {
                            field.text.clone().into()
                        };
                        let style = window.text_style();
                        let run = TextRun {
                            len: text.len(),
                            font: style.font(),
                            color: rgb(if placeholder { GRAY_700 } else { palette.text }).into(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        let selection = field.selection();
                        let runs = if focused && !selection.is_empty() {
                            [
                                TextRun {
                                    len: selection.start,
                                    ..run.clone()
                                },
                                TextRun {
                                    len: selection.len(),
                                    color: rgb(palette.hover).into(),
                                    ..run.clone()
                                },
                                TextRun {
                                    len: text.len() - selection.end,
                                    ..run
                                },
                            ]
                            .into_iter()
                            .filter(|run| run.len > 0)
                            .collect()
                        } else {
                            vec![run]
                        };
                        let line = window.text_system().shape_line(
                            text,
                            style.font_size.to_pixels(window.rem_size()),
                            &runs,
                            None,
                        );
                        let caret_padding = ui_px(2.).to_pixels(window.rem_size());
                        let offset = (line.x_for_index(field.caret) - bounds.size.width
                            + caret_padding)
                            .max(px(0.));
                        (line, offset, field.caret, selection)
                    },
                    move |bounds, (line, offset, caret, selection), window, cx| {
                        window.handle_input(
                            &focus,
                            ElementInputHandler::new(bounds, paint.clone()),
                            cx,
                        );
                        let origin = bounds.origin - point(offset, px(0.));
                        let rem = window.rem_size();
                        let scaled = |value| ui_px(value).to_pixels(rem);
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            if focused && !selection.is_empty() {
                                let first = line.x_for_index(selection.start);
                                let second = line.x_for_index(selection.end);
                                window.paint_quad(fill(
                                    Bounds::new(
                                        origin + point(first.min(second), scaled(7.)),
                                        size((second - first).abs(), scaled(20.)),
                                    ),
                                    rgb(palette.text),
                                ));
                            }
                            let _ = line.paint(origin, bounds.size.height, window, cx);
                            if focused && selection.is_empty() {
                                window.paint_quad(fill(
                                    Bounds::new(
                                        origin + point(line.x_for_index(caret), scaled(8.)),
                                        size(px(1.), scaled(18.)),
                                    ),
                                    rgb(palette.text),
                                ));
                            }
                        });
                        // Cache hit testing and IME geometry without invalidating the view.
                        paint.update(cx, |field, _| field.layout = Some((line, bounds, offset)));
                    },
                )
                .flex_1()
                .min_w_0()
                .h_full(),
            );

        div()
            .id("lab-search")
            .h(ui_px(36.))
            .px_3()
            .relative()
            .flex()
            .flex_1()
            .items_center()
            .gap_2()
            .min_w_0()
            .rounded_md()
            .border_1()
            .border_color(rgb(if focused {
                palette.border_active
            } else {
                palette.border
            }))
            .bg(rgb(palette.canvas))
            .when(focused, |input| {
                input.child(
                    div()
                        .absolute()
                        .inset(ui_px(-5.))
                        .rounded(ui_px(10.))
                        .border_4()
                        .border_color(rgba(palette.input_focus_ring)),
                )
            })
            .when(!focused, |input| {
                input.hover(|style| style.border_color(rgb(palette.border_hover)))
            })
            .child(field)
            .when(!self.text.is_empty(), |input| {
                input.child(
                    div()
                        .id("clear-search")
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(ui_px(24.))
                        .rounded_full()
                        .text_size(ui_px(18.))
                        .text_color(rgb(palette.muted))
                        .cursor(CursorStyle::PointingHand)
                        .hover(|style| style.bg(rgb(palette.hover)).text_color(rgb(palette.text)))
                        .on_click(cx.listener(|field, _, window, cx| {
                            window.focus(&field.focus);
                            field.clear(cx);
                        }))
                        .child("×"),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ime_offsets_never_split_utf8_characters() {
        let query = "a🌙é";
        assert_eq!(byte_offset(query, 1), 1);
        assert_eq!(byte_offset(query, 2), 5);
        assert_eq!(byte_offset(query, 3), 5);
        assert_eq!(byte_offset(query, 4), query.len());
    }
}
