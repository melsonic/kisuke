use std::cell::RefCell;
use std::rc::Rc;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::term::{Config, Term, TermMode, cell::Flags, color::Colors};
use alacritty_terminal::vte::ansi::{Color, CursorShape, NamedColor, Processor, Rgb};
use gpui::{
    App, Bounds, Font, Hsla, Keystroke, Pixels, Rems, SharedString, Size, TextRun, Window, fill,
    font, point, px, rgb, size,
};
use tokio::sync::mpsc::Sender;

use crate::docker::{ShellInput, TerminalSize};

use crate::theme::{TerminalPalette, Theme};
use crate::zoom::{BASE_REM_PIXELS, ui_px};

const FONT_SIZE: Rems = ui_px(14.0);
pub const ROW_HEIGHT: Rems = ui_px(21.0);

impl Dimensions for TerminalSize {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }

    fn screen_lines(&self) -> usize {
        usize::from(self.rows)
    }

    fn columns(&self) -> usize {
        usize::from(self.cols)
    }
}

#[derive(Clone, Default)]
struct TerminalEvents(Rc<RefCell<Vec<Event>>>);

impl EventListener for TerminalEvents {
    fn send_event(&self, event: Event) {
        self.0.borrow_mut().push(event);
    }
}

pub struct Terminal {
    theme: Theme,
    model: Term<TerminalEvents>,
    font: Font,
    listener: TerminalEvents,
    parser: Processor,
    input: Option<Sender<ShellInput>>,
    size: TerminalSize,
    cell_size: Size<Pixels>,
}

impl Terminal {
    pub fn new(cx: &App, theme: Theme) -> Self {
        let installed = cx.text_system().all_font_names();
        let family = [
            "Geist Mono",
            "DejaVu Sans Mono",
            "Liberation Mono",
            "Noto Sans Mono",
            "Menlo",
            "Consolas",
        ]
        .into_iter()
        .find(|family| installed.iter().any(|name| name == family))
        .unwrap_or("monospace");
        Self::with_font(theme, font(family))
    }

    fn with_font(theme: Theme, font: Font) -> Self {
        let size = TerminalSize { cols: 80, rows: 24 };
        let listener = TerminalEvents::default();
        Self {
            theme,
            model: Term::new(Config::default(), &size, listener.clone()),
            font,
            listener,
            parser: Processor::new(),
            input: None,
            size,
            cell_size: Size::new(px(8.0), ROW_HEIGHT.to_pixels(px(BASE_REM_PIXELS))),
        }
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn font_family(&self) -> SharedString {
        self.font.family.clone()
    }

    pub fn size(&self) -> TerminalSize {
        self.size
    }

    pub fn connected(&self) -> bool {
        self.input.is_some()
    }

    pub fn attach(&mut self, input: Sender<ShellInput>) {
        self.model = Term::new(Config::default(), &self.size, self.listener.clone());
        self.parser = Processor::new();
        let _ = input.try_send(ShellInput::Resize(self.size));
        self.input = Some(input);
    }

    pub fn disconnect(&mut self) {
        self.input = None;
    }

    pub fn receive(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut self.model, bytes);
        // The listener is shared with the emulator and only runs on the UI thread.
        let events = std::mem::take(&mut *self.listener.0.borrow_mut());
        for event in events {
            let reply = match event {
                Event::PtyWrite(bytes) => bytes,
                Event::TextAreaSizeRequest(format) => format(WindowSize {
                    num_lines: self.size.rows,
                    num_cols: self.size.cols,
                    cell_width: self.cell_size.width.to_f64().round() as u16,
                    cell_height: self.cell_size.height.to_f64().round() as u16,
                }),
                Event::ColorRequest(index, format) => {
                    let color = indexed_color(index, self.model.colors(), self.theme.terminal());
                    format(color)
                }
                _ => continue,
            };
            self.write(reply.into_bytes());
        }
    }

    pub fn resize(&mut self, size: TerminalSize, cell_size: Size<Pixels>) {
        self.cell_size = cell_size;
        if self.size == size {
            return;
        }
        self.size = size;
        self.model.resize(size);
        if let Some(input) = &self.input {
            let _ = input.try_send(ShellInput::Resize(size));
        }
    }

    fn write(&mut self, bytes: Vec<u8>) {
        if let Some(input) = &self.input
            && input.try_send(ShellInput::Write(bytes)).is_ok()
        {
            self.model.scroll_display(Scroll::Bottom);
        }
    }

    pub fn paste(&mut self, text: &str) {
        if self.model.mode().contains(TermMode::BRACKETED_PASTE) {
            let text = text.replace(['\x1b', '\u{009b}'], "");
            self.write(format!("\x1b[200~{text}\x1b[201~").into_bytes());
        } else {
            self.write(text.replace("\r\n", "\r").replace('\n', "\r").into_bytes());
        }
    }

    pub fn key(&mut self, key: &Keystroke) {
        if let Some(bytes) = key_bytes(key, self.model.mode().contains(TermMode::APP_CURSOR)) {
            self.write(bytes);
        }
    }

    pub fn scroll(&mut self, lines: i32) {
        self.model.scroll_display(Scroll::Delta(lines));
    }

    pub fn measure(&self, window: &Window, bounds: Bounds<Pixels>) -> (TerminalSize, Size<Pixels>) {
        let cell_width = layout(
            window,
            &self.font,
            "M".into(),
            rgb(self.theme.terminal().foreground).into(),
        )
        .width
        .max(px(1.));
        let row_height = ROW_HEIGHT.to_pixels(window.rem_size());
        let cols = (bounds.size.width / cell_width).floor().clamp(2.0, 400.0) as u16;
        let rows = (bounds.size.height / row_height).floor().clamp(1.0, 150.0) as u16;
        (TerminalSize { cols, rows }, size(cell_width, row_height))
    }

    pub fn background(&self) -> Hsla {
        let palette = self.theme.terminal();
        if self.connected() {
            color(
                Color::Named(NamedColor::Background),
                self.model.colors(),
                palette,
            )
        } else {
            rgb(palette.background).into()
        }
    }

    pub fn frame(&self, focused: bool) -> TerminalFrame {
        let content = self.model.renderable_content();
        let palette = self.theme.terminal();
        let background = self.background();
        let cursor_row = content.cursor.point.line.0 + content.display_offset as i32;
        let cursor_col = content.cursor.point.column.0;
        let cursor_shape = if focused && (0..i32::from(self.size.rows)).contains(&cursor_row) {
            content.cursor.shape
        } else {
            CursorShape::Hidden
        };
        let cursor_color = color(Color::Named(NamedColor::Cursor), content.colors, palette);
        let mut cursor_width = 1;
        let mut segments: Vec<Segment> = Vec::new();
        for cell in content.display_iter {
            let row = cell.point.line.0 + content.display_offset as i32;
            let col = cell.point.column.0;
            if cell
                .flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }
            let width = if cell.flags.contains(Flags::WIDE_CHAR) {
                2
            } else {
                1
            };
            let (mut fg, mut bg) = (
                color(cell.fg, content.colors, palette),
                color(cell.bg, content.colors, palette),
            );
            if cell.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg);
            }
            if row == cursor_row && col == cursor_col {
                cursor_width = width;
                if cursor_shape == CursorShape::Block {
                    fg = rgb(palette.background).into();
                    bg = cursor_color;
                }
            }
            let visible = !cell.flags.contains(Flags::HIDDEN);
            let ch = if visible { cell.c } else { ' ' };
            if ch == ' ' && bg == background {
                continue;
            }
            let combining = visible.then(|| cell.zerowidth()).flatten();
            if ch.is_ascii()
                && combining.is_none()
                && let Some(segment) = segments.last_mut()
                && segment.row == row
                && segment.col + segment.width == col
                && segment.fg == fg
                && segment.bg == bg
                && segment.text.is_ascii()
                && self.font.family.as_ref() != "monospace"
            {
                segment.text.push(ch);
                segment.width += 1;
                continue;
            }
            let mut text = String::from(ch);
            if let Some(combining) = combining {
                text.extend(combining);
            }
            segments.push(Segment {
                row,
                col,
                width,
                fg,
                bg,
                text,
            });
        }

        TerminalFrame {
            background,
            segments,
            font: self.font.clone(),
            cell_size: self.cell_size,
            cursor: match cursor_shape {
                CursorShape::Hidden | CursorShape::Block => None,
                shape => Some(Cursor {
                    row: cursor_row,
                    col: cursor_col,
                    width: cursor_width,
                    color: cursor_color,
                    shape,
                }),
            },
        }
    }

    pub fn geometry_differs(&self, size: TerminalSize, cell_size: Size<Pixels>) -> bool {
        self.size != size || self.cell_size != cell_size
    }
}

pub struct TerminalFrame {
    background: Hsla,
    segments: Vec<Segment>,
    font: Font,
    cell_size: Size<Pixels>,
    cursor: Option<Cursor>,
}

impl TerminalFrame {
    pub fn paint(self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Size {
            width: cell_width,
            height: row_height,
        } = self.cell_size;
        for segment in self.segments {
            let origin =
                bounds.origin + point(cell_width * segment.col, row_height * segment.row as f32);
            if segment.bg != self.background {
                window.paint_quad(fill(
                    Bounds::new(origin, size(cell_width * segment.width, row_height)),
                    segment.bg,
                ));
            }
            if !segment.text.trim().is_empty() {
                let _ = layout(window, &self.font, segment.text, segment.fg)
                    .paint(origin, row_height, window, cx);
            }
        }

        if let Some(cursor) = self.cursor {
            let origin =
                bounds.origin + point(cell_width * cursor.col, row_height * cursor.row as f32);
            let width = cell_width * cursor.width;
            let stroke = ui_px(2.).to_pixels(window.rem_size());
            let bottom = origin + point(px(0.), row_height - stroke);
            if matches!(cursor.shape, CursorShape::Beam | CursorShape::HollowBlock) {
                window.paint_quad(fill(
                    Bounds::new(origin, size(stroke, row_height)),
                    cursor.color,
                ));
            }
            if matches!(
                cursor.shape,
                CursorShape::Underline | CursorShape::HollowBlock
            ) {
                window.paint_quad(fill(Bounds::new(bottom, size(width, stroke)), cursor.color));
            }
            if cursor.shape == CursorShape::HollowBlock {
                window.paint_quad(fill(Bounds::new(origin, size(width, stroke)), cursor.color));
                window.paint_quad(fill(
                    Bounds::new(
                        origin + point(width - stroke, px(0.)),
                        size(stroke, row_height),
                    ),
                    cursor.color,
                ));
            }
        }
    }
}

struct Cursor {
    row: i32,
    col: usize,
    width: usize,
    color: Hsla,
    shape: CursorShape,
}

struct Segment {
    row: i32,
    col: usize,
    width: usize,
    fg: Hsla,
    bg: Hsla,
    text: String,
}

fn layout(window: &Window, font: &Font, text: String, color: Hsla) -> gpui::ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().shape_line(
        text.into(),
        FONT_SIZE.to_pixels(window.rem_size()),
        &[run],
        None,
    )
}

fn key_bytes(key: &Keystroke, app_cursor: bool) -> Option<Vec<u8>> {
    let modifiers = key.modifiers;
    if modifiers.platform {
        return None;
    }
    let arrow_prefix = if app_cursor { "\x1bO" } else { "\x1b[" };
    let escape = match key.key.as_str() {
        "enter" => "\r",
        "backspace" => "\x7f",
        "escape" => "\x1b",
        "tab" if modifiers.shift => "\x1b[Z",
        "tab" => "\t",
        "home" => "\x1b[H",
        "end" => "\x1b[F",
        "insert" => "\x1b[2~",
        "delete" => "\x1b[3~",
        "pageup" => "\x1b[5~",
        "pagedown" => "\x1b[6~",
        "up" | "down" | "right" | "left" => {
            let direction = match key.key.as_str() {
                "up" => 'A',
                "down" => 'B',
                "right" => 'C',
                _ => 'D',
            };
            let modifier = 1
                + u8::from(modifiers.shift)
                + u8::from(modifiers.alt) * 2
                + u8::from(modifiers.control) * 4;
            return Some(if modifier == 1 {
                format!("{arrow_prefix}{direction}").into_bytes()
            } else {
                format!("\x1b[1;{modifier}{direction}").into_bytes()
            });
        }
        _ => "",
    };
    let mut bytes = Vec::new();
    if modifiers.alt && escape.is_empty() && key.key_char.is_none() {
        bytes.push(0x1b);
    }
    if !escape.is_empty() {
        bytes.extend_from_slice(escape.as_bytes());
    } else if modifiers.control {
        let control = match key.key.as_str() {
            "space" | "@" => 0,
            "[" => 0x1b,
            "\\" => 0x1c,
            "]" => 0x1d,
            "^" => 0x1e,
            "_" => 0x1f,
            key if key.len() == 1 && key.as_bytes()[0].is_ascii_alphabetic() => {
                key.as_bytes()[0] & 0x1f
            }
            _ => return None,
        };
        bytes.push(control);
    } else if let Some(text) = &key.key_char {
        bytes.extend_from_slice(text.as_bytes());
    } else if modifiers.alt && key.key.len() == 1 {
        bytes.extend_from_slice(key.key.as_bytes());
    }
    (!bytes.is_empty()).then_some(bytes)
}

fn color(color: Color, colors: &Colors, palette: &TerminalPalette) -> Hsla {
    let value = match color {
        Color::Spec(rgb) => rgb,
        Color::Named(name) => indexed_color(name as usize, colors, palette),
        Color::Indexed(index) => indexed_color(usize::from(index), colors, palette),
    };
    rgb((u32::from(value.r) << 16) | (u32::from(value.g) << 8) | u32::from(value.b)).into()
}

fn indexed_color(index: usize, colors: &Colors, palette: &TerminalPalette) -> Rgb {
    if let Some(value) = colors[index] {
        return value;
    }
    let value = match index {
        0..=15 => palette.ansi[index],
        16..=231 => {
            let index = index - 16;
            let levels = [0, 95, 135, 175, 215, 255];
            (levels[index / 36] << 16) | (levels[index / 6 % 6] << 8) | levels[index % 6]
        }
        232..=255 => (8 + (index as u32 - 232) * 10) * 0x010101,
        index if index == NamedColor::Background as usize => palette.background,
        index if index == NamedColor::Cursor as usize => palette.cursor,
        index
            if (NamedColor::DimBlack as usize..=NamedColor::DimWhite as usize).contains(&index) =>
        {
            palette.ansi[index - NamedColor::DimBlack as usize]
        }
        index if index == NamedColor::DimForeground as usize => palette.muted,
        _ => palette.foreground,
    };
    Rgb {
        r: (value >> 16) as u8,
        g: (value >> 8) as u8,
        b: value as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_resize_settles_and_only_sends_grid_changes_to_the_pty() {
        let mut terminal = Terminal::with_font(Theme::Dark, font("monospace"));
        let (input, mut commands) = tokio::sync::mpsc::channel(8);
        terminal.attach(input);
        assert!(matches!(commands.try_recv(), Ok(ShellInput::Resize(_))));

        let grid = terminal.size();
        let cell_size = size(px(9.), px(23.1));
        assert!(terminal.geometry_differs(grid, cell_size));
        terminal.resize(grid, cell_size);
        assert!(!terminal.geometry_differs(grid, cell_size));
        assert_eq!(terminal.frame(false).cell_size, cell_size);
        assert!(matches!(
            commands.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ));

        let grid = TerminalSize { cols: 72, rows: 20 };
        assert!(terminal.geometry_differs(grid, cell_size));
        terminal.resize(grid, cell_size);
        assert!(!terminal.geometry_differs(grid, cell_size));
        assert!(matches!(commands.try_recv(), Ok(ShellInput::Resize(sent)) if sent == grid));
        terminal.resize(grid, cell_size);
        assert!(matches!(
            commands.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ));
    }

    #[test]
    fn terminal_color_overrides_take_precedence_until_reset() {
        let size = TerminalSize { cols: 80, rows: 24 };
        let mut model = Term::new(Config::default(), &size, TerminalEvents::default());
        let mut parser: Processor = Processor::new();
        parser.advance(&mut model, b"\x1b]11;#123456\x07\x1b]12;#aabbcc\x07");

        let background = Color::Named(NamedColor::Background);
        let cursor = Color::Named(NamedColor::Cursor);
        for theme in Theme::ALL {
            assert_eq!(
                color(background, model.colors(), theme.terminal()),
                Hsla::from(rgb(0x123456))
            );
            assert_eq!(
                color(cursor, model.colors(), theme.terminal()),
                Hsla::from(rgb(0xaabbcc))
            );
        }

        parser.advance(&mut model, b"\x1b]111\x07\x1b]112\x07");
        for theme in Theme::ALL {
            let palette = theme.terminal();
            assert_eq!(
                color(background, model.colors(), palette),
                Hsla::from(rgb(palette.background))
            );
            assert_eq!(
                color(cursor, model.colors(), palette),
                Hsla::from(rgb(palette.cursor))
            );
        }
    }
}
