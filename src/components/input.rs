//! Input component - Text input field with cursor
//!
//! Supports single-line text input with cursor movement, label display,
//! focus styling, and click-to-focus.
//!
//! # Example
//!
//! ```rust
//! use ratatui_interact::components::{Input, InputState, InputStyle};
//!
//! let mut state = InputState::new("Hello");
//!
//! // Cursor is at end by default
//! assert_eq!(state.cursor_pos, 5);
//!
//! // Insert character
//! state.insert_char('!');
//! assert_eq!(state.text, "Hello!");
//!
//! // Move cursor
//! state.move_left();
//! state.insert_char(' ');
//! assert_eq!(state.text, "Hello !");
//! ```

use super::cursor::CursorMode;
use crate::traits::{ClickRegion, FocusId};
use ratatui::prelude::*;
use ratatui::widgets::Widget;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};
use unicode_width::UnicodeWidthChar;

/// Actions an input can emit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    /// Focus the input.
    Focus,
}

/// State for an input field.
#[derive(Debug, Clone)]
pub struct InputState {
    /// The text content.
    pub text: String,
    /// Cursor position (character index).
    pub cursor_pos: usize,
    /// Whether the input has focus.
    pub focused: bool,
    /// Whether the input is enabled.
    pub enabled: bool,
    /// Horizontal scroll offset for long text.
    pub scroll_offset: usize,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            text: String::new(),
            cursor_pos: 0,
            focused: false,
            enabled: true,
            scroll_offset: 0,
        }
    }
}

impl InputState {
    /// Create a new input state with initial text.
    ///
    /// Cursor is positioned at the end of the text.
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor_pos = text.chars().count();
        Self {
            text,
            cursor_pos,
            focused: false,
            enabled: true,
            scroll_offset: 0,
        }
    }

    /// Create an empty input state.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Insert a character at cursor position.
    pub fn insert_char(&mut self, c: char) {
        if !self.enabled {
            return;
        }
        let byte_pos = self.char_to_byte_index(self.cursor_pos);
        self.text.insert(byte_pos, c);
        self.cursor_pos += 1;
    }

    /// Insert a string at cursor position.
    pub fn insert_str(&mut self, s: &str) {
        if !self.enabled {
            return;
        }
        let byte_pos = self.char_to_byte_index(self.cursor_pos);
        self.text.insert_str(byte_pos, s);
        self.cursor_pos += s.chars().count();
    }

    /// Delete character before cursor (backspace).
    ///
    /// Returns `true` if a character was deleted.
    pub fn delete_char_backward(&mut self) -> bool {
        if !self.enabled || self.cursor_pos == 0 {
            return false;
        }

        self.cursor_pos -= 1;
        let byte_pos = self.char_to_byte_index(self.cursor_pos);
        if let Some(c) = self.text[byte_pos..].chars().next() {
            self.text
                .replace_range(byte_pos..byte_pos + c.len_utf8(), "");
            return true;
        }
        false
    }

    /// Delete character at cursor (delete key).
    ///
    /// Returns `true` if a character was deleted.
    pub fn delete_char_forward(&mut self) -> bool {
        if !self.enabled {
            return false;
        }

        let byte_pos = self.char_to_byte_index(self.cursor_pos);
        if byte_pos < self.text.len()
            && let Some(c) = self.text[byte_pos..].chars().next()
        {
            self.text
                .replace_range(byte_pos..byte_pos + c.len_utf8(), "");
            return true;
        }
        false
    }

    /// Delete word before cursor.
    ///
    /// Returns `true` if any characters were deleted.
    pub fn delete_word_backward(&mut self) -> bool {
        if !self.enabled || self.cursor_pos == 0 {
            return false;
        }

        let start_pos = self.cursor_pos;

        // Skip trailing whitespace
        while self.cursor_pos > 0 {
            let prev_char = self.char_at(self.cursor_pos - 1);
            if prev_char.map(|c| c.is_whitespace()).unwrap_or(false) {
                self.cursor_pos -= 1;
            } else {
                break;
            }
        }

        // Delete word characters
        while self.cursor_pos > 0 {
            let prev_char = self.char_at(self.cursor_pos - 1);
            if prev_char.map(|c| !c.is_whitespace()).unwrap_or(false) {
                self.delete_char_backward();
            } else {
                break;
            }
        }

        start_pos != self.cursor_pos
    }

    /// Move cursor left by one character.
    pub fn move_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    /// Move cursor right by one character.
    pub fn move_right(&mut self) {
        let max = self.text.chars().count();
        if self.cursor_pos < max {
            self.cursor_pos += 1;
        }
    }

    /// Move cursor to the start of the text.
    pub fn move_home(&mut self) {
        self.cursor_pos = 0;
    }

    /// Move cursor to the end of the text.
    pub fn move_end(&mut self) {
        self.cursor_pos = self.text.chars().count();
    }

    /// Move cursor left by one word.
    pub fn move_word_left(&mut self) {
        if self.cursor_pos == 0 {
            return;
        }

        // Skip whitespace
        while self.cursor_pos > 0 {
            if let Some(c) = self.char_at(self.cursor_pos - 1) {
                if c.is_whitespace() {
                    self.cursor_pos -= 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // Skip word characters
        while self.cursor_pos > 0 {
            if let Some(c) = self.char_at(self.cursor_pos - 1) {
                if !c.is_whitespace() {
                    self.cursor_pos -= 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    /// Move cursor right by one word.
    pub fn move_word_right(&mut self) {
        let max = self.text.chars().count();
        if self.cursor_pos >= max {
            return;
        }

        // Skip current word
        while self.cursor_pos < max {
            if let Some(c) = self.char_at(self.cursor_pos) {
                if !c.is_whitespace() {
                    self.cursor_pos += 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // Skip whitespace
        while self.cursor_pos < max {
            if let Some(c) = self.char_at(self.cursor_pos) {
                if c.is_whitespace() {
                    self.cursor_pos += 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    /// Clear the text and reset cursor.
    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor_pos = 0;
        self.scroll_offset = 0;
    }

    /// Set the text content.
    ///
    /// Cursor is moved to the end.
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor_pos = self.text.chars().count();
        self.scroll_offset = 0;
    }

    /// Get the character at a given index.
    fn char_at(&self, index: usize) -> Option<char> {
        self.text.chars().nth(index)
    }

    /// Convert character index to byte index.
    fn char_to_byte_index(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map(|(i, _)| i)
            .unwrap_or(self.text.len())
    }

    /// Get text before cursor.
    pub fn text_before_cursor(&self) -> &str {
        let byte_pos = self.char_to_byte_index(self.cursor_pos);
        &self.text[..byte_pos]
    }

    /// Get text after cursor.
    pub fn text_after_cursor(&self) -> &str {
        let byte_pos = self.char_to_byte_index(self.cursor_pos);
        &self.text[byte_pos..]
    }

    /// Check if the input is empty.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Get the length of the text in characters.
    pub fn len(&self) -> usize {
        self.text.chars().count()
    }

    /// Get a reference to the text content.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Compute the horizontal scroll offset (in characters) needed to keep the
    /// cursor visible in a field `width` columns wide, starting from the
    /// current `scroll_offset`.
    ///
    /// `cursor_width` is the number of columns taken by the cursor indicator
    /// (1 when it is drawn, 0 otherwise).
    fn visible_scroll_offset(&self, width: usize, cursor_width: usize) -> usize {
        let chars: Vec<char> = self.text.chars().collect();
        let cursor = self.cursor_pos.min(chars.len());
        let mut offset = self.scroll_offset.min(cursor);
        if width == 0 {
            return offset;
        }
        let mut used: usize = chars[offset..cursor]
            .iter()
            .map(|c| c.width().unwrap_or(0))
            .sum::<usize>()
            + cursor_width;
        while used > width && offset < cursor {
            used -= chars[offset].width().unwrap_or(0);
            offset += 1;
        }
        offset
    }

    /// Adjust `scroll_offset` so the cursor is visible in a field that is
    /// `width` columns wide (the inner width, excluding borders).
    ///
    /// Rendering always shows the cursor, even without calling this; calling
    /// it after each edit keeps the visible window stable between frames.
    pub fn ensure_cursor_visible(&mut self, width: usize) {
        self.scroll_offset = self.visible_scroll_offset(width, 1);
    }
}

/// Configuration for input appearance.
#[derive(Debug, Clone)]
pub struct InputStyle {
    /// Border color when focused.
    pub focused_border: Color,
    /// Border color when unfocused.
    pub unfocused_border: Color,
    /// Border color when disabled.
    pub disabled_border: Color,
    /// Text foreground color.
    pub text_fg: Color,
    /// Cursor color.
    pub cursor_fg: Color,
    /// Placeholder text color.
    pub placeholder_fg: Color,
    /// Cursor rendering mode.
    pub cursor_mode: CursorMode,
}

impl Default for InputStyle {
    fn default() -> Self {
        Self {
            focused_border: Color::Yellow,
            unfocused_border: Color::Gray,
            disabled_border: Color::DarkGray,
            text_fg: Color::White,
            cursor_fg: Color::Yellow,
            placeholder_fg: Color::DarkGray,
            cursor_mode: CursorMode::Block,
        }
    }
}

impl InputStyle {
    /// Set the focused border color.
    pub fn focused_border(mut self, color: Color) -> Self {
        self.focused_border = color;
        self
    }

    /// Set the unfocused border color.
    pub fn unfocused_border(mut self, color: Color) -> Self {
        self.unfocused_border = color;
        self
    }

    /// Set the text color.
    pub fn text_fg(mut self, color: Color) -> Self {
        self.text_fg = color;
        self
    }

    /// Set the cursor color.
    pub fn cursor_fg(mut self, color: Color) -> Self {
        self.cursor_fg = color;
        self
    }

    /// Set the placeholder color.
    pub fn placeholder_fg(mut self, color: Color) -> Self {
        self.placeholder_fg = color;
        self
    }

    /// Set the cursor rendering mode.
    pub fn cursor_mode(mut self, mode: CursorMode) -> Self {
        self.cursor_mode = mode;
        self
    }
}

impl From<&crate::theme::Theme> for InputStyle {
    fn from(theme: &crate::theme::Theme) -> Self {
        let p = &theme.palette;
        Self {
            focused_border: p.border_focused,
            unfocused_border: p.border,
            disabled_border: p.border_disabled,
            text_fg: p.text,
            cursor_fg: p.primary,
            placeholder_fg: p.text_placeholder,
            cursor_mode: CursorMode::Terminal,
        }
    }
}

/// Input widget.
///
/// A text input field with cursor, label, and placeholder support.
pub struct Input<'a> {
    label: Option<&'a str>,
    placeholder: Option<&'a str>,
    state: &'a InputState,
    style: InputStyle,
    focus_id: FocusId,
    with_border: bool,
}

impl<'a> Input<'a> {
    /// Create a new input widget.
    ///
    /// # Arguments
    ///
    /// * `state` - Reference to the input state
    pub fn new(state: &'a InputState) -> Self {
        Self {
            label: None,
            placeholder: None,
            state,
            style: InputStyle::default(),
            focus_id: FocusId::default(),
            with_border: true,
        }
    }

    /// Set the label (displayed in the border title).
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Set the placeholder text (shown when empty).
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// Set the input style.
    pub fn style(mut self, style: InputStyle) -> Self {
        self.style = style;
        self
    }

    /// Apply a theme to this input.
    pub fn theme(self, theme: &crate::theme::Theme) -> Self {
        self.style(InputStyle::from(theme))
    }

    /// Set the focus ID.
    pub fn focus_id(mut self, id: FocusId) -> Self {
        self.focus_id = id;
        self
    }

    /// Enable or disable the border.
    pub fn with_border(mut self, with_border: bool) -> Self {
        self.with_border = with_border;
        self
    }

    /// Render the input and return the click region.
    pub fn render_stateful(self, area: Rect, buf: &mut Buffer) -> ClickRegion<InputAction> {
        let border_color = if !self.state.enabled {
            self.style.disabled_border
        } else if self.state.focused {
            self.style.focused_border
        } else {
            self.style.unfocused_border
        };

        let block = if self.with_border {
            let mut block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color));
            if let Some(label) = self.label {
                block = block.title(format!(" {} ", label));
            }
            Some(block)
        } else {
            None
        };

        let inner_area = if let Some(ref b) = block {
            b.inner(area)
        } else {
            area
        };

        let mut cursor_position: Option<Position> = None;

        // Build display text with cursor indicator
        let display_line = if self.state.text.is_empty() {
            match (self.state.focused, self.style.cursor_mode, self.placeholder) {
                (true, CursorMode::Block, _) => {
                    cursor_position = calculate_cursor_screen_position(inner_area, 0, 0);
                    Line::from("")
                }
                (true, CursorMode::Terminal, _) => {
                    Line::from(Span::styled("│", Style::default().fg(self.style.cursor_fg)))
                }
                (_, _, Some(placeholder)) => Line::from(Span::styled(
                    placeholder,
                    Style::default().fg(self.style.placeholder_fg),
                )),
                (_, _, _) => Line::from(""),
            }
        } else {
            // Render a window of the text around the cursor so that it stays
            // visible in long input.
            let cursor_width = match (self.state.focused, self.style.cursor_mode) {
                (true, CursorMode::Terminal) => 1,
                _ => 0,
            };
            let offset = self
                .state
                .visible_scroll_offset(inner_area.width as usize, cursor_width);
            let start = self.state.char_to_byte_index(offset);
            let before = &self.state.text_before_cursor()[start..];
            let after = self.state.text_after_cursor();

            if self.state.focused {
                let chars: Vec<char> = self.state.text.chars().collect();
                let cursor = self.state.cursor_pos.min(chars.len());
                let col: usize = chars[offset..cursor]
                    .iter()
                    .map(|c| c.width().unwrap_or(0))
                    .sum();
                cursor_position = calculate_cursor_screen_position(inner_area, col as u16, 0);
            }

            let mut spans = vec![Span::styled(
                before.to_string(),
                Style::default().fg(self.style.text_fg),
            )];

            if self.state.focused && self.style.cursor_mode == CursorMode::Terminal {
                spans.push(Span::styled("│", Style::default().fg(self.style.cursor_fg)));
            }

            spans.push(Span::styled(
                after.to_string(),
                Style::default().fg(self.style.text_fg),
            ));

            Line::from(spans)
        };

        let paragraph = Paragraph::new(display_line);

        if let Some(block) = block {
            block.render(area, buf);
        }
        paragraph.render(inner_area, buf);

        // Render the cursor
        {
            if self.style.cursor_mode == CursorMode::Block
                && let Some(cursor_position) = cursor_position
                && buf.area.contains(cursor_position)
            {
                buf[cursor_position].set_style(
                    Style::default()
                        .fg(self.style.cursor_fg)
                        .bg(self.style.text_fg),
                );
            }
        }

        ClickRegion::new(area, InputAction::Focus)
    }
}

fn calculate_cursor_screen_position(inner: Rect, col: u16, row: u16) -> Option<Position> {
    let cx = (inner.x).saturating_add(col);
    let cy = (inner.y).saturating_add(row);
    if cx < inner.right() && cy < inner.bottom() {
        Some(Position::new(cx, cy))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn render_to_string(st: &InputState, width: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(width, 3)).unwrap();
        term.draw(|f| {
            // Pin Block mode: the default style now uses the terminal cursor,
            // which draws no `│` glyph into the buffer.
            Input::new(st)
                .style(InputStyle::default().cursor_mode(CursorMode::Block))
                .render_stateful(f.area(), f.buffer_mut());
        })
        .unwrap();
        let buf = term.backend().buffer();
        let mut s = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        s
    }

    #[test]
    fn test_long_text_cursor_visible() {
        let mut st = InputState::new("x".repeat(40));
        st.focused = true;
        let t = render_to_string(&st, 12);
        // 2 border bars + the cursor bar inside the field
        assert!(t.matches('│').count() > 2, "no cursor drawn:\n{t}");
    }

    #[test]
    fn test_long_text_cursor_in_middle_visible() {
        let mut st = InputState::new(format!("{}{}", "a".repeat(30), "b".repeat(30)));
        st.focused = true;
        st.cursor_pos = 30;
        let t = render_to_string(&st, 12);
        let middle = t.lines().nth(1).unwrap();
        // Left border, 9 chars before the cursor, the cursor, right border
        assert_eq!(middle, "│aaaaaaaaa││", "cursor not shown");

        // A stored scroll_offset is honoured while the cursor stays visible
        st.scroll_offset = 25;
        let t = render_to_string(&st, 12);
        assert_eq!(t.lines().nth(1).unwrap(), "│aaaaa│bbbb│");
    }

    #[test]
    fn test_ensure_cursor_visible() {
        let mut st = InputState::new("x".repeat(40));
        st.ensure_cursor_visible(10);
        // 9 chars + cursor fit in 10 columns
        assert_eq!(st.scroll_offset, 31);
        st.move_home();
        st.ensure_cursor_visible(10);
        assert_eq!(st.scroll_offset, 0);
    }

    #[test]
    fn test_state_default() {
        let state = InputState::default();
        assert!(state.text.is_empty());
        assert_eq!(state.cursor_pos, 0);
        assert!(!state.focused);
        assert!(state.enabled);
    }

    #[test]
    fn test_state_new() {
        let state = InputState::new("Hello");
        assert_eq!(state.text, "Hello");
        assert_eq!(state.cursor_pos, 5); // At end
    }

    #[test]
    fn test_insert_char() {
        let mut state = InputState::new("Hello");
        state.insert_char('!');
        assert_eq!(state.text, "Hello!");
        assert_eq!(state.cursor_pos, 6);
    }

    #[test]
    fn test_insert_char_middle() {
        let mut state = InputState::new("Hllo");
        state.cursor_pos = 1;
        state.insert_char('e');
        assert_eq!(state.text, "Hello");
        assert_eq!(state.cursor_pos, 2);
    }

    #[test]
    fn test_insert_str() {
        let mut state = InputState::new("Hello");
        state.insert_str(" World");
        assert_eq!(state.text, "Hello World");
    }

    #[test]
    fn test_delete_char_backward() {
        let mut state = InputState::new("Hello");
        assert!(state.delete_char_backward());
        assert_eq!(state.text, "Hell");
        assert_eq!(state.cursor_pos, 4);
    }

    #[test]
    fn test_delete_char_backward_at_start() {
        let mut state = InputState::new("Hello");
        state.cursor_pos = 0;
        assert!(!state.delete_char_backward());
        assert_eq!(state.text, "Hello");
    }

    #[test]
    fn test_delete_char_forward() {
        let mut state = InputState::new("Hello");
        state.cursor_pos = 0;
        assert!(state.delete_char_forward());
        assert_eq!(state.text, "ello");
    }

    #[test]
    fn test_delete_char_forward_at_end() {
        let mut state = InputState::new("Hello");
        assert!(!state.delete_char_forward());
        assert_eq!(state.text, "Hello");
    }

    #[test]
    fn test_move_cursor() {
        let mut state = InputState::new("Hello");
        assert_eq!(state.cursor_pos, 5);

        state.move_left();
        assert_eq!(state.cursor_pos, 4);

        state.move_right();
        assert_eq!(state.cursor_pos, 5);

        state.move_home();
        assert_eq!(state.cursor_pos, 0);

        state.move_end();
        assert_eq!(state.cursor_pos, 5);
    }

    #[test]
    fn test_move_cursor_bounds() {
        let mut state = InputState::new("Hi");

        state.move_home();
        state.move_left(); // Should not go below 0
        assert_eq!(state.cursor_pos, 0);

        state.move_end();
        state.move_right(); // Should not go past end
        assert_eq!(state.cursor_pos, 2);
    }

    #[test]
    fn test_move_word() {
        let mut state = InputState::new("Hello World Test");

        state.move_home();
        state.move_word_right();
        assert_eq!(state.cursor_pos, 6); // After "Hello "

        state.move_word_right();
        assert_eq!(state.cursor_pos, 12); // After "World "

        state.move_word_left();
        assert_eq!(state.cursor_pos, 6); // Back to "World"
    }

    #[test]
    fn test_clear() {
        let mut state = InputState::new("Hello");
        state.clear();
        assert!(state.text.is_empty());
        assert_eq!(state.cursor_pos, 0);
    }

    #[test]
    fn test_set_text() {
        let mut state = InputState::new("Hello");
        state.set_text("World");
        assert_eq!(state.text, "World");
        assert_eq!(state.cursor_pos, 5);
    }

    #[test]
    fn test_text_before_after_cursor() {
        let mut state = InputState::new("Hello");
        state.cursor_pos = 2;

        assert_eq!(state.text_before_cursor(), "He");
        assert_eq!(state.text_after_cursor(), "llo");
    }

    #[test]
    fn test_unicode_handling() {
        let mut state = InputState::new("你好");
        assert_eq!(state.cursor_pos, 2); // 2 characters

        state.move_left();
        assert_eq!(state.cursor_pos, 1);

        state.insert_char('世');
        assert_eq!(state.text, "你世好");
    }

    #[test]
    fn test_emoji_handling() {
        let mut state = InputState::new("Hi 👋");
        assert_eq!(state.len(), 4); // "H", "i", " ", "👋"

        state.delete_char_backward();
        assert_eq!(state.text, "Hi ");
    }

    #[test]
    fn test_disabled_input() {
        let mut state = InputState::new("Hello");
        state.enabled = false;

        state.insert_char('!');
        assert_eq!(state.text, "Hello"); // No change

        assert!(!state.delete_char_backward());
        assert_eq!(state.text, "Hello"); // No change
    }

    #[test]
    fn test_is_empty_and_len() {
        let state = InputState::empty();
        assert!(state.is_empty());
        assert_eq!(state.len(), 0);

        let state = InputState::new("Test");
        assert!(!state.is_empty());
        assert_eq!(state.len(), 4);
    }

    #[test]
    fn test_input_style_builder() {
        let style = InputStyle::default()
            .focused_border(Color::Cyan)
            .text_fg(Color::Green);

        assert_eq!(style.focused_border, Color::Cyan);
        assert_eq!(style.text_fg, Color::Green);
    }
}

#[cfg(feature = "tui-pantry")]
pub mod ingredient {
    use super::{CursorMode, Input, InputState, InputStyle};
    use crate::events::is_left_click;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::{KeyCode, MouseEvent};
    use ratatui::layout::{Constraint, Layout, Position, Rect};
    use tui_pantry::{Ingredient, PropInfo};

    pub struct InputWithBorderIngredient {
        state: InputState,
        pub props: [PropInfo; 3],
    }

    impl InputWithBorderIngredient {
        pub fn new() -> Self {
            Self {
                state: InputState::new("Type something..."),
                props: props(),
            }
        }
    }

    impl Default for InputWithBorderIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for InputWithBorderIngredient {
        fn group(&self) -> &str {
            "Input"
        }

        fn name(&self) -> &str {
            "InputWithBorder - With border"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::input"
        }

        fn description(&self) -> &str {
            "Single-line text input with cursor movement, editing, label and placeholder support"
        }

        fn props(&self) -> &[PropInfo] {
            &self.props
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let [one_row, _rest] = area.layout(&Layout::vertical([
                Constraint::Length(3),
                Constraint::Min(0),
            ]));
            Input::new(&self.state)
                .label("Input")
                .placeholder("Type something...")
                .render_stateful(one_row, buf);
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            match code {
                KeyCode::Char(c) => {
                    self.state.insert_char(c);
                    true
                }
                KeyCode::Backspace => {
                    self.state.delete_char_backward();
                    true
                }
                KeyCode::Left => {
                    self.state.move_left();
                    true
                }
                KeyCode::Right => {
                    self.state.move_right();
                    true
                }
                KeyCode::Home => {
                    self.state.move_home();
                    true
                }
                KeyCode::End => {
                    self.state.move_end();
                    true
                }
                _ => false,
            }
        }

        fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
            if is_left_click(&event) && area.contains(Position::new(event.column, event.row)) {
                self.state.focused = true;
                true
            } else {
                false
            }
        }
    }

    pub struct InputWithoutBorderIngredient {
        state: InputState,
        pub props: [PropInfo; 3],
    }

    impl InputWithoutBorderIngredient {
        pub fn new() -> Self {
            Self {
                state: InputState::new("Type something..."),
                props: props(),
            }
        }
    }

    impl Default for InputWithoutBorderIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for InputWithoutBorderIngredient {
        fn group(&self) -> &str {
            "Input"
        }

        fn name(&self) -> &str {
            "InputWithoutBorder - With border"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::input"
        }

        fn description(&self) -> &str {
            "Single-line text input with cursor movement, editing, label and placeholder support"
        }

        fn props(&self) -> &[PropInfo] {
            &self.props
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let [one_row, _rest] = area.layout(&Layout::vertical([
                Constraint::Length(3),
                Constraint::Min(0),
            ]));
            let style = InputStyle::default();
            Input::new(&self.state)
                .label("Input")
                .placeholder("Type something...")
                .with_border(false)
                .style(style.clone())
                .render_stateful(one_row, buf);
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            match code {
                KeyCode::Char(c) => {
                    self.state.insert_char(c);
                    true
                }
                KeyCode::Backspace => {
                    self.state.delete_char_backward();
                    true
                }
                KeyCode::Left => {
                    self.state.move_left();
                    true
                }
                KeyCode::Right => {
                    self.state.move_right();
                    true
                }
                KeyCode::Home => {
                    self.state.move_home();
                    true
                }
                KeyCode::End => {
                    self.state.move_end();
                    true
                }
                _ => false,
            }
        }

        fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
            if is_left_click(&event) && area.contains(Position::new(event.column, event.row)) {
                self.state.focused = true;
                true
            } else {
                false
            }
        }
    }

    pub struct InputTerminalCursorIngredient {
        state: InputState,
        pub props: [PropInfo; 3],
    }

    impl InputTerminalCursorIngredient {
        pub fn new() -> Self {
            let mut state = InputState::new("Type something...");
            state.focused = true;
            Self {
                state,
                props: props(),
            }
        }
    }

    impl Default for InputTerminalCursorIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for InputTerminalCursorIngredient {
        fn group(&self) -> &str {
            "Input"
        }

        fn name(&self) -> &str {
            "InputTerminalCursor"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::input"
        }

        fn description(&self) -> &str {
            "Single-line text input using the terminal cursor (CursorMode::Terminal)"
        }

        fn props(&self) -> &[PropInfo] {
            &self.props
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let [one_row, _rest] = area.layout(&Layout::vertical([
                Constraint::Length(3),
                Constraint::Min(0),
            ]));
            let style = InputStyle::default().cursor_mode(CursorMode::Terminal);
            Input::new(&self.state)
                .label("Input")
                .placeholder("Type something...")
                .style(style.clone())
                .render_stateful(one_row, buf);
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            match code {
                KeyCode::Char(c) => {
                    self.state.insert_char(c);
                    true
                }
                KeyCode::Backspace => {
                    self.state.delete_char_backward();
                    true
                }
                KeyCode::Left => {
                    self.state.move_left();
                    true
                }
                KeyCode::Right => {
                    self.state.move_right();
                    true
                }
                KeyCode::Home => {
                    self.state.move_home();
                    true
                }
                KeyCode::End => {
                    self.state.move_end();
                    true
                }
                _ => false,
            }
        }

        fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
            if is_left_click(&event) && area.contains(Position::new(event.column, event.row)) {
                self.state.focused = true;
                true
            } else {
                false
            }
        }
    }

    fn props() -> [PropInfo; 3] {
        [
            PropInfo {
                name: "text",
                ty: "&str",
                description: "Initial text content",
            },
            PropInfo {
                name: "label",
                ty: "&str",
                description: "Border label",
            },
            PropInfo {
                name: "placeholder",
                ty: "&str",
                description: "Placeholder text",
            },
        ]
    }

    pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
        vec![
            Box::new(InputWithBorderIngredient::new()),
            Box::new(InputWithoutBorderIngredient::new()),
            Box::new(InputTerminalCursorIngredient::new()),
        ]
    }
}
