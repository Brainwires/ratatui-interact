//! List picker widget
//!
//! A scrollable list with selection cursor for picking from a set of items.
//!
//! # Example
//!
//! ```rust
//! use ratatui_interact::components::{ListPicker, ListPickerState, ListPickerStyle};
//! use ratatui::text::Line;
//! use ratatui::layout::Rect;
//!
//! // Create items
//! let items = vec!["Option 1", "Option 2", "Option 3"];
//!
//! // Create state
//! let mut state = ListPickerState::new(items.len());
//!
//! // Create picker
//! let picker = ListPicker::new(&items, &state)
//!     .title("Select an option")
//!     .render_item(|item, idx, selected| {
//!         let text = if selected {
//!             format!("▶ {}", item)
//!         } else {
//!             format!("  {}", item)
//!         };
//!         vec![Line::from(text)]
//!     });
//! ```

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};
use unicode_width::UnicodeWidthStr;

/// State for the list picker widget
#[derive(Debug, Clone, Default)]
pub struct ListPickerState {
    /// Currently selected index
    pub selected_index: usize,
    /// Scroll offset
    pub scroll: u16,
    /// Total number of items
    pub total_items: usize,
}

impl ListPickerState {
    /// Create a new list picker state with the given number of items
    pub fn new(total_items: usize) -> Self {
        Self {
            selected_index: 0,
            scroll: 0,
            total_items,
        }
    }

    /// Move selection up
    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    /// Move selection down
    pub fn select_next(&mut self) {
        if self.selected_index + 1 < self.total_items {
            self.selected_index += 1;
        }
    }

    /// Select a specific index
    pub fn select(&mut self, index: usize) {
        if index < self.total_items {
            self.selected_index = index;
        }
    }

    /// Move selection to first item
    pub fn select_first(&mut self) {
        self.selected_index = 0;
    }

    /// Move selection to last item
    pub fn select_last(&mut self) {
        if self.total_items > 0 {
            self.selected_index = self.total_items - 1;
        }
    }

    /// Ensure selected item is visible in viewport
    pub fn ensure_visible(&mut self, viewport_height: usize) {
        if viewport_height == 0 {
            return;
        }

        if self.selected_index < self.scroll as usize {
            self.scroll = self.selected_index as u16;
        } else if self.selected_index >= self.scroll as usize + viewport_height {
            self.scroll = (self.selected_index - viewport_height + 1) as u16;
        }
    }

    /// Update total items count
    pub fn set_total(&mut self, total: usize) {
        self.total_items = total;
        if self.selected_index >= total && total > 0 {
            self.selected_index = total - 1;
        }
    }
}

/// Style configuration for list picker
#[derive(Debug, Clone)]
pub struct ListPickerStyle {
    /// Style for selected items
    pub selected_style: Style,
    /// Style for normal items
    pub normal_style: Style,
    /// Style for the selection indicator
    pub indicator_style: Style,
    /// Border style
    pub border_style: Style,
    /// Selection indicator character(s)
    pub indicator: &'static str,
    /// Empty indicator (same width as indicator)
    pub indicator_empty: &'static str,
    /// Whether to show borders
    pub bordered: bool,
}

impl Default for ListPickerStyle {
    fn default() -> Self {
        Self {
            selected_style: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            normal_style: Style::default().fg(Color::White),
            indicator_style: Style::default().fg(Color::Yellow),
            border_style: Style::default().fg(Color::Cyan),
            indicator: "▶ ",
            indicator_empty: "  ",
            bordered: true,
        }
    }
}

impl From<&crate::theme::Theme> for ListPickerStyle {
    fn from(theme: &crate::theme::Theme) -> Self {
        let p = &theme.palette;
        Self {
            selected_style: Style::default().fg(p.primary).add_modifier(Modifier::BOLD),
            normal_style: Style::default().fg(p.text),
            indicator_style: Style::default().fg(p.primary),
            border_style: Style::default().fg(p.border_accent),
            indicator: "▶ ",
            indicator_empty: "  ",
            bordered: true,
        }
    }
}

impl ListPickerStyle {
    /// Style with arrow indicator
    pub fn arrow() -> Self {
        Self::default()
    }

    /// Style with bracket indicator
    pub fn bracket() -> Self {
        Self {
            indicator: "> ",
            indicator_empty: "  ",
            ..Default::default()
        }
    }

    /// Style with checkbox indicator
    pub fn checkbox() -> Self {
        Self {
            indicator: "[x] ",
            indicator_empty: "[ ] ",
            selected_style: Style::default().fg(Color::Green),
            ..Default::default()
        }
    }

    /// Set whether to show borders
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

/// Default render function type
type DefaultRenderFn<T> = fn(&T, usize, bool) -> Vec<Line<'static>>;

/// List picker widget
pub struct ListPicker<'a, T, F = DefaultRenderFn<T>>
where
    F: Fn(&T, usize, bool) -> Vec<Line<'static>>,
{
    items: &'a [T],
    state: &'a ListPickerState,
    style: ListPickerStyle,
    title: Option<&'a str>,
    footer: Option<Vec<Line<'static>>>,
    render_fn: F,
}

impl<'a, T: std::fmt::Display> ListPicker<'a, T, DefaultRenderFn<T>> {
    /// Create a new list picker with default rendering
    pub fn new(items: &'a [T], state: &'a ListPickerState) -> Self {
        Self {
            items,
            state,
            style: ListPickerStyle::default(),
            title: None,
            footer: None,
            render_fn: |item, _idx, _selected| vec![Line::from(item.to_string())],
        }
    }
}

impl<'a, T, F> ListPicker<'a, T, F>
where
    F: Fn(&T, usize, bool) -> Vec<Line<'static>>,
{
    /// Set the render function for items
    ///
    /// The function receives: item reference, index, is_selected
    /// Returns a Vec of Lines (to support multi-line items)
    pub fn render_item<G>(self, render_fn: G) -> ListPicker<'a, T, G>
    where
        G: Fn(&T, usize, bool) -> Vec<Line<'static>>,
    {
        ListPicker {
            items: self.items,
            state: self.state,
            style: self.style,
            title: self.title,
            footer: self.footer,
            render_fn,
        }
    }

    /// Set the title
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// Set the footer lines
    pub fn footer(mut self, footer: Vec<Line<'static>>) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Set the style
    pub fn style(mut self, style: ListPickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Apply a theme to this list picker.
    pub fn theme(self, theme: &crate::theme::Theme) -> Self {
        self.style(ListPickerStyle::from(theme))
    }

    /// Build the lines for rendering
    fn build_lines(&self, _area: Rect, inner_height: u16) -> Vec<Line<'static>> {
        let mut lines = Vec::new();

        // Header
        if let Some(title) = self.title {
            lines.push(Line::from(vec![Span::styled(
                title.to_string(),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )]));
            lines.push(Line::from("")); // Empty line after title
        }

        // Calculate available height for items
        let header_lines = if self.title.is_some() { 2 } else { 0 };
        let footer_lines = self.footer.as_ref().map(|f| f.len()).unwrap_or(0);
        let available_height = (inner_height as usize)
            .saturating_sub(header_lines)
            .saturating_sub(footer_lines);

        // Items
        if self.items.is_empty() {
            lines.push(Line::from(vec![Span::styled(
                "No items",
                Style::default().fg(Color::Gray),
            )]));
        } else {
            let scroll = self.state.scroll as usize;
            for (idx, item) in self
                .items
                .iter()
                .enumerate()
                .skip(scroll)
                .take(available_height)
            {
                let is_selected = idx == self.state.selected_index;
                let indicator = if is_selected {
                    self.style.indicator
                } else {
                    self.style.indicator_empty
                };

                let item_style = if is_selected {
                    self.style.selected_style
                } else {
                    self.style.normal_style
                };

                let item_lines = (self.render_fn)(item, idx, is_selected);
                for (line_idx, line) in item_lines.into_iter().enumerate() {
                    let mut spans = Vec::new();

                    // Only show indicator on first line of item
                    if line_idx == 0 {
                        spans.push(Span::styled(
                            indicator.to_string(),
                            self.style.indicator_style,
                        ));
                    } else {
                        // Indent continuation lines
                        spans.push(Span::raw(" ".repeat(self.style.indicator.width())));
                    }

                    // Add the line content with appropriate style
                    for span in line.spans {
                        spans.push(Span::styled(span.content.to_string(), item_style));
                    }

                    lines.push(Line::from(spans));
                }
            }
        }

        // Footer
        if let Some(footer) = &self.footer {
            for line in footer {
                lines.push(line.clone());
            }
        }

        lines
    }
}

impl<'a, T, F> Widget for ListPicker<'a, T, F>
where
    F: Fn(&T, usize, bool) -> Vec<Line<'static>>,
{
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = if self.style.bordered {
            Some(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(self.style.border_style),
            )
        } else {
            None
        };

        let inner = if let Some(ref block) = block {
            block.inner(area)
        } else {
            area
        };

        if let Some(block) = block {
            block.render(area, buf);
        }

        let lines = self.build_lines(area, inner.height);
        let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
        paragraph.render(inner, buf);
    }
}

/// Helper function to create a simple footer with key hints
pub fn key_hints_footer(hints: &[(&str, &str)]) -> Vec<Line<'static>> {
    let mut spans = Vec::new();
    for (idx, (key, desc)) in hints.iter().enumerate() {
        if idx > 0 {
            spans.push(Span::raw(" | "));
        }
        spans.push(Span::styled(
            key.to_string(),
            Style::default().fg(Color::Green),
        ));
        spans.push(Span::raw(format!(": {}", desc)));
    }
    vec![Line::from(""), Line::from(spans)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_area_with_title_does_not_underflow() {
        let items = vec!["a", "b", "c"];
        let state = ListPickerState::new(items.len());
        // Bordered -> inner height 1, but the title needs 2 lines.
        let area = Rect::new(0, 0, 20, 3);
        let mut buf = Buffer::empty(area);
        ListPicker::new(&items, &state)
            .title("Pick")
            .render(area, &mut buf);
    }

    #[test]
    fn test_small_area_with_footer_does_not_underflow() {
        let items = vec!["a", "b", "c"];
        let state = ListPickerState::new(items.len());
        // Bordered -> inner height 0; footer has 2 lines.
        let area = Rect::new(0, 0, 20, 2);
        let mut buf = Buffer::empty(area);
        ListPicker::new(&items, &state)
            .footer(key_hints_footer(&[("q", "quit")]))
            .render(area, &mut buf);
    }

    #[test]
    fn test_continuation_indent_uses_display_width() {
        let items = vec!["x"];
        let state = ListPickerState::new(1);
        let area = Rect::new(0, 0, 20, 4);
        let mut buf = Buffer::empty(area);
        ListPicker::new(&items, &state)
            .render_item(|_, _, _| vec![Line::from("first"), Line::from("second")])
            .style(ListPickerStyle::default().bordered(false))
            .render(area, &mut buf);
        // Indicator "▶ " is 2 columns wide (4 bytes), so the continuation
        // line must start at column 2.
        assert_eq!(buf[(2, 1)].symbol(), "s");
    }

    #[test]
    fn test_state_new() {
        let state = ListPickerState::new(10);
        assert_eq!(state.selected_index, 0);
        assert_eq!(state.scroll, 0);
        assert_eq!(state.total_items, 10);
    }

    #[test]
    fn test_state_navigation() {
        let mut state = ListPickerState::new(5);
        assert_eq!(state.selected_index, 0);

        state.select_next();
        assert_eq!(state.selected_index, 1);

        state.select_prev();
        assert_eq!(state.selected_index, 0);

        state.select_prev(); // Should not go below 0
        assert_eq!(state.selected_index, 0);

        state.select_last();
        assert_eq!(state.selected_index, 4);

        state.select_next(); // Should not go above total
        assert_eq!(state.selected_index, 4);
    }

    #[test]
    fn test_select_first_and_last() {
        let mut state = ListPickerState::new(10);
        state.selected_index = 5;

        state.select_first();
        assert_eq!(state.selected_index, 0);

        state.select_last();
        assert_eq!(state.selected_index, 9);
    }

    #[test]
    fn test_select_specific_index() {
        let mut state = ListPickerState::new(10);

        state.select(5);
        assert_eq!(state.selected_index, 5);

        // Should clamp to valid range
        state.select(100);
        assert_eq!(state.selected_index, 5); // Unchanged because out of range
    }

    #[test]
    fn test_ensure_visible() {
        let mut state = ListPickerState::new(20);
        state.selected_index = 15;
        state.ensure_visible(10);
        assert!(state.scroll >= 6); // 15 - 10 + 1 = 6
    }

    #[test]
    fn test_ensure_visible_scroll_up() {
        let mut state = ListPickerState::new(20);
        state.scroll = 10;
        state.selected_index = 5;
        state.ensure_visible(10);
        assert_eq!(state.scroll, 5);
    }

    #[test]
    fn test_ensure_visible_zero_viewport() {
        let mut state = ListPickerState::new(20);
        state.selected_index = 10;
        state.scroll = 5;
        state.ensure_visible(0);
        // Should not change scroll on zero viewport
        assert_eq!(state.scroll, 5);
    }

    #[test]
    fn test_set_total() {
        let mut state = ListPickerState::new(10);
        state.selected_index = 8;

        // Reduce total, selected should be clamped
        state.set_total(5);
        assert_eq!(state.total_items, 5);
        assert_eq!(state.selected_index, 4);

        // Increase total
        state.set_total(20);
        assert_eq!(state.total_items, 20);
        assert_eq!(state.selected_index, 4); // Unchanged
    }

    #[test]
    fn test_empty_list() {
        let mut state = ListPickerState::new(0);
        state.select_next();
        assert_eq!(state.selected_index, 0);
        state.select_last();
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_list_picker_render() {
        let items = vec!["Item 1", "Item 2", "Item 3"];
        let state = ListPickerState::new(items.len());
        let picker = ListPicker::new(&items, &state).title("Test");

        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 10));
        picker.render(Rect::new(0, 0, 40, 10), &mut buf);
        // Just verify it doesn't panic
    }

    #[test]
    fn test_list_picker_with_custom_render() {
        let items = vec!["A", "B", "C"];
        let state = ListPickerState::new(items.len());
        let picker = ListPicker::new(&items, &state).render_item(|item, idx, selected| {
            let prefix = if selected { "> " } else { "  " };
            vec![Line::from(format!("{}{}. {}", prefix, idx + 1, item))]
        });

        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 10));
        picker.render(Rect::new(0, 0, 40, 10), &mut buf);
    }

    #[test]
    fn test_list_picker_styles() {
        let arrow = ListPickerStyle::arrow();
        assert_eq!(arrow.indicator, "▶ ");

        let bracket = ListPickerStyle::bracket();
        assert_eq!(bracket.indicator, "> ");

        let checkbox = ListPickerStyle::checkbox();
        assert_eq!(checkbox.indicator, "[x] ");
        assert_eq!(checkbox.indicator_empty, "[ ] ");
    }

    #[test]
    fn test_list_picker_style_bordered() {
        let style = ListPickerStyle::default().bordered(false);
        assert!(!style.bordered);

        let style = ListPickerStyle::default().bordered(true);
        assert!(style.bordered);
    }

    #[test]
    fn test_key_hints_footer() {
        let footer = key_hints_footer(&[("↑↓", "Navigate"), ("Enter", "Select")]);
        assert_eq!(footer.len(), 2);
    }

    #[test]
    fn test_key_hints_footer_empty() {
        let footer = key_hints_footer(&[]);
        assert_eq!(footer.len(), 2); // Empty line + spans line
    }
}

#[cfg(feature = "tui-pantry")]
pub mod ingredient {
    use super::{key_hints_footer, ListPicker, ListPickerState, ListPickerStyle};
    use crate::events::is_left_click;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::{KeyCode, MouseEvent};
    use ratatui::layout::{Margin, Position, Rect};
    use ratatui::text::Line;
    use ratatui::widgets::Widget;
    use std::cell::RefCell;
    use tui_pantry::{Ingredient, PropInfo};

    pub struct ListPickerIngredient {
        items: Vec<String>,
        state: RefCell<ListPickerState>,
        item_rows: RefCell<Vec<(usize, Rect)>>,
        viewport: RefCell<u16>,
    }

    impl ListPickerIngredient {
        pub fn new() -> Self {
            let items = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta"]
                .into_iter()
                .map(String::from)
                .collect::<Vec<_>>();
            let total = items.len();
            Self {
                items,
                state: RefCell::new(ListPickerState::new(total)),
                item_rows: RefCell::new(Vec::new()),
                viewport: RefCell::new(0),
            }
        }
    }

    impl Default for ListPickerIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for ListPickerIngredient {
        fn group(&self) -> &str {
            "Navigation"
        }

        fn name(&self) -> &str {
            "ListPicker"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::list_picker"
        }

        fn description(&self) -> &str {
            "Scrollable list with selection cursor, keyboard navigation and mouse selection"
        }

        fn props(&self) -> &[PropInfo] {
            &[
                PropInfo {
                    name: "items",
                    ty: "&[T]",
                    description: "Items to pick from",
                },
                PropInfo {
                    name: "title",
                    ty: "&str",
                    description: "Optional title shown above the items",
                },
                PropInfo {
                    name: "style",
                    ty: "ListPickerStyle",
                    description: "Indicator preset (arrow, bracket, checkbox)",
                },
            ]
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let style = ListPickerStyle::arrow();
            let footer = key_hints_footer(&[("↑/k", "Up"), ("↓/j", "Down"), ("Enter", "Select")]);
            let state = self.state.borrow();
            let picker = ListPicker::new(&self.items, &state)
                .title("Choose an option")
                .style(style.clone())
                .footer(footer.clone())
                .render_item(|item, _idx, _selected| vec![Line::from(item.clone())]);
            picker.render(area, buf);

            // Record the visible item rows for mouse hit-testing.
            let inner = if style.bordered {
                area.inner(Margin::new(1, 1))
            } else {
                area
            };
            let header_lines: u16 = 2; // title + blank line
            let footer_lines = footer.len() as u16;
            let available = inner.height.saturating_sub(header_lines + footer_lines);
            *self.viewport.borrow_mut() = available;
            let scroll = state.scroll as usize;
            let rows = (0..available)
                .map(|i| scroll + i as usize)
                .take_while(|idx| *idx < self.items.len())
                .enumerate()
                .map(|(i, idx)| {
                    (
                        idx,
                        Rect::new(inner.x, inner.y + header_lines + i as u16, inner.width, 1),
                    )
                })
                .collect();
            *self.item_rows.borrow_mut() = rows;
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            let viewport = *self.viewport.borrow() as usize;
            let mut state = self.state.borrow_mut();
            match code {
                KeyCode::Up | KeyCode::Char('k') => {
                    state.select_prev();
                    state.ensure_visible(viewport);
                    true
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    state.select_next();
                    state.ensure_visible(viewport);
                    true
                }
                KeyCode::Home => {
                    state.select_first();
                    state.ensure_visible(viewport);
                    true
                }
                KeyCode::End => {
                    state.select_last();
                    state.ensure_visible(viewport);
                    true
                }
                KeyCode::Enter => true,
                _ => false,
            }
        }

        fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
            if !is_left_click(&event) {
                return false;
            }
            let pos = Position::new(event.column, event.row);
            if !area.contains(pos) {
                return false;
            }
            let hit = self
                .item_rows
                .borrow()
                .iter()
                .find(|(_, row)| row.contains(pos))
                .map(|(idx, _)| *idx);
            if let Some(idx) = hit {
                self.state.borrow_mut().select(idx);
                true
            } else {
                false
            }
        }
    }

    pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
        vec![Box::new(ListPickerIngredient::new())]
    }

    #[cfg(all(test, feature = "tui-pantry"))]
    mod tests {
        use super::*;
        use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEventKind};

        fn left_click(col: u16, row: u16) -> MouseEvent {
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: col,
                row,
                modifiers: KeyModifiers::NONE,
            }
        }

        #[test]
        fn ingredients_should_return_one_sample_when_called() {
            let samples = ingredients();
            assert_eq!(samples.len(), 1);
            assert_eq!(
                samples[0].source(),
                "ratatui_interact::components::list_picker"
            );
        }

        #[test]
        fn handle_key_should_move_selection_when_arrow_or_jk_pressed() {
            let mut sample = ListPickerIngredient::new();
            assert_eq!(sample.state.borrow().selected_index, 0);
            assert!(sample.handle_key(KeyCode::Down));
            assert_eq!(sample.state.borrow().selected_index, 1);
            assert!(sample.handle_key(KeyCode::Char('j')));
            assert_eq!(sample.state.borrow().selected_index, 2);
            assert!(sample.handle_key(KeyCode::Up));
            assert_eq!(sample.state.borrow().selected_index, 1);
            assert!(!sample.handle_key(KeyCode::Char('a')));
        }

        #[test]
        fn render_should_draw_indicator_on_selected_row_when_rendered() {
            let sample = ListPickerIngredient::new();
            let area = Rect::new(0, 0, 30, 12);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            // Border on row 0, title on row 1, blank on row 2, first item on row 3.
            assert_eq!(buf[(1, 3)].symbol(), "▶");
            assert_eq!(buf[(3, 3)].symbol(), "A");
        }

        #[test]
        fn handle_mouse_should_select_item_when_item_row_left_clicked() {
            let mut sample = ListPickerIngredient::new();
            let area = Rect::new(0, 0, 30, 12);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            // Second item row (y = 4) maps to index 1.
            assert!(sample.handle_mouse(left_click(2, 4), area));
            assert_eq!(sample.state.borrow().selected_index, 1);
            // Title row is not an item row.
            assert!(!sample.handle_mouse(left_click(2, 1), area));
        }
    }
}
