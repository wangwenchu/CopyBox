use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::Input::Ime::{
    ImmGetContext, ImmReleaseContext, ImmSetCompositionWindow, CFS_POINT, COMPOSITIONFORM,
};

#[derive(Debug, Clone, Default)]
struct TextSnapshot {
    text: String,
    cursor: usize,
}

#[derive(Debug, Clone, Default)]
pub struct TextFieldState {
    pub text: String,
    pub cursor: usize, // char index (not byte index)
    anchor: Option<usize>,
    undo_stack: Vec<TextSnapshot>,
    redo_stack: Vec<TextSnapshot>,
}

impl TextFieldState {
    pub fn new(initial: impl Into<String>) -> Self {
        let text = initial.into();
        let cursor = text.chars().count();
        Self {
            text,
            cursor,
            anchor: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn set_text(&mut self, value: impl Into<String>) {
        self.text = value.into();
        self.cursor = self.text.chars().count();
        self.anchor = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn set_cursor(&mut self, char_idx: usize) {
        self.cursor = char_idx.min(self.text.chars().count());
        self.anchor = None;
    }

    pub fn clear(&mut self) {
        if self.text.is_empty() {
            return;
        }
        self.record_undo();
        self.text.clear();
        self.cursor = 0;
        self.anchor = None;
    }

    fn byte_idx(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.text.len())
    }

    fn record_undo(&mut self) {
        self.undo_stack.push(TextSnapshot {
            text: self.text.clone(),
            cursor: self.cursor,
        });
        if self.undo_stack.len() > 128 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        let start = anchor.min(self.cursor);
        let end = anchor.max(self.cursor);
        (start < end).then_some((start, end))
    }

    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.selection_range()?;
        let chars: Vec<char> = self.text.chars().collect();
        Some(chars[start..end].iter().collect())
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.text.chars().count();
    }

    fn remove_selection_range(&mut self) -> Option<(usize, usize)> {
        let (start, end) = self.selection_range()?;
        let bs = self.byte_idx(start);
        let be = self.byte_idx(end);
        self.text.replace_range(bs..be, "");
        self.cursor = start;
        self.anchor = None;
        Some((start, end))
    }

    pub fn insert_char(&mut self, ch: char) -> bool {
        if ch.is_control() && ch != '\n' {
            return false;
        }
        self.record_undo();
        self.remove_selection_range();
        let bi = self.byte_idx(self.cursor);
        self.text.insert(bi, ch);
        self.cursor += 1;
        true
    }

    pub fn insert_str(&mut self, s: &str) {
        self.record_undo();
        self.remove_selection_range();
        let bi = self.byte_idx(self.cursor);
        self.text.insert_str(bi, s);
        self.cursor += s.chars().count();
    }

    pub fn backspace(&mut self) -> bool {
        if self.selection_range().is_none() && self.cursor == 0 {
            return false;
        }
        self.record_undo();
        if self.remove_selection_range().is_some() {
            return true;
        }
        let start = self.byte_idx(self.cursor - 1);
        let end = self.byte_idx(self.cursor);
        self.text.replace_range(start..end, "");
        self.cursor -= 1;
        self.anchor = None;
        true
    }

    pub fn delete(&mut self) -> bool {
        let len = self.text.chars().count();
        if self.selection_range().is_none() && self.cursor >= len {
            return false;
        }
        self.record_undo();
        if self.remove_selection_range().is_some() {
            return true;
        }
        let start = self.byte_idx(self.cursor);
        let end = self.byte_idx(self.cursor + 1);
        self.text.replace_range(start..end, "");
        self.anchor = None;
        true
    }

    pub fn cut_selection(&mut self) -> Option<String> {
        let selected = self.selected_text()?;
        self.record_undo();
        self.remove_selection_range();
        Some(selected)
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(TextSnapshot {
            text: self.text.clone(),
            cursor: self.cursor,
        });
        self.text = prev.text;
        self.cursor = prev.cursor.min(self.text.chars().count());
        self.anchor = None;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(TextSnapshot {
            text: self.text.clone(),
            cursor: self.cursor,
        });
        self.text = next.text;
        self.cursor = next.cursor.min(self.text.chars().count());
        self.anchor = None;
        true
    }

    fn begin_extend(&mut self, extend: bool) {
        if extend && self.anchor.is_none() {
            self.anchor = Some(self.cursor);
        }
    }

    fn finish_move(&mut self, extend: bool) {
        if !extend {
            self.anchor = None;
        }
    }

    pub fn move_left(&mut self, extend: bool) {
        self.begin_extend(extend);
        if self.cursor > 0 {
            self.cursor -= 1;
        }
        self.finish_move(extend);
    }

    pub fn move_right(&mut self, extend: bool) {
        self.begin_extend(extend);
        let len = self.text.chars().count();
        if self.cursor < len {
            self.cursor += 1;
        }
        self.finish_move(extend);
    }

    pub fn move_home(&mut self, extend: bool) {
        self.begin_extend(extend);
        self.cursor = 0;
        self.finish_move(extend);
    }

    pub fn move_end(&mut self, extend: bool) {
        self.begin_extend(extend);
        self.cursor = self.text.chars().count();
        self.finish_move(extend);
    }

    pub fn move_word_left(&mut self, extend: bool) {
        self.begin_extend(extend);
        let chars: Vec<char> = self.text.chars().collect();
        while self.cursor > 0 && chars[self.cursor - 1].is_whitespace() {
            self.cursor -= 1;
        }
        while self.cursor > 0 && !chars[self.cursor - 1].is_whitespace() {
            self.cursor -= 1;
        }
        self.finish_move(extend);
    }

    pub fn move_word_right(&mut self, extend: bool) {
        self.begin_extend(extend);
        let chars: Vec<char> = self.text.chars().collect();
        while self.cursor < chars.len() && chars[self.cursor].is_whitespace() {
            self.cursor += 1;
        }
        while self.cursor < chars.len() && !chars[self.cursor].is_whitespace() {
            self.cursor += 1;
        }
        self.finish_move(extend);
    }

    pub fn prefix_up_to_cursor(&self) -> &str {
        let bi = self.byte_idx(self.cursor);
        &self.text[..bi]
    }
}

/// Positions the native Windows Chinese IME candidate window right under the focused text box caret.
pub fn position_ime_window(hwnd: HWND, dip_x: f32, dip_y: f32, dpi_scale: f32) {
    unsafe {
        let himc = ImmGetContext(hwnd);
        if !himc.is_invalid() {
            let cf = COMPOSITIONFORM {
                dwStyle: CFS_POINT,
                ptCurrentPos: POINT {
                    x: (dip_x * dpi_scale).round() as i32,
                    y: (dip_y * dpi_scale).round() as i32,
                },
                rcArea: RECT::default(),
            };
            let _ = ImmSetCompositionWindow(himc, &cf);
            let _ = ImmReleaseContext(hwnd, himc);
        }
    }
}
