//! CheckBox component - Toggleable checkbox with label
//!
//! Supports keyboard focus, mouse clicks, and customizable styling.
//!
//! # Example
//!
//! ```rust
//! use ratatui_interact::components::{CheckBox, CheckBoxState, CheckBoxStyle};
//! use ratatui::{buffer::Buffer, layout::Rect};
//!
//! let mut state = CheckBoxState::new(false);
//! let checkbox = CheckBox::new("Enable notifications", &state)
//!     .style(CheckBoxStyle::unicode());
//!
//! // Toggle when activated
//! state.toggle();
//! assert!(state.checked);
//! ```

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use unicode_width::UnicodeWidthStr;

use crate::traits::{ClickRegion, FocusId};

/// Actions a checkbox can emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckBoxAction {
    /// Toggle the checkbox state.
    Toggle,
}

/// State for a checkbox.
#[derive(Debug, Clone)]
pub struct CheckBoxState {
    /// Whether the checkbox is checked.
    pub checked: bool,
    /// Whether the checkbox has focus.
    pub focused: bool,
    /// Whether the checkbox is enabled (can be toggled).
    pub enabled: bool,
}

impl Default for CheckBoxState {
    fn default() -> Self {
        Self {
            checked: false,
            focused: false,
            enabled: true,
        }
    }
}

impl CheckBoxState {
    /// Create a new checkbox state.
    ///
    /// # Arguments
    ///
    /// * `checked` - Initial checked state
    pub fn new(checked: bool) -> Self {
        Self {
            checked,
            ..Default::default()
        }
    }

    /// Toggle the checkbox state.
    ///
    /// Does nothing if the checkbox is disabled.
    pub fn toggle(&mut self) {
        if self.enabled {
            self.checked = !self.checked;
        }
    }

    /// Set the checked state.
    pub fn set_checked(&mut self, checked: bool) {
        if self.enabled {
            self.checked = checked;
        }
    }

    /// Set the focus state.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Set the enabled state.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

/// Configuration for checkbox appearance.
#[derive(Debug, Clone)]
pub struct CheckBoxStyle {
    /// Symbol when checked.
    pub checked_symbol: &'static str,
    /// Symbol when unchecked.
    pub unchecked_symbol: &'static str,
    /// Foreground color when focused.
    pub focused_fg: Color,
    /// Foreground color when unfocused.
    pub unfocused_fg: Color,
    /// Foreground color when disabled.
    pub disabled_fg: Color,
    /// Foreground color when checked (unfocused).
    pub checked_fg: Color,
}

impl Default for CheckBoxStyle {
    fn default() -> Self {
        Self {
            checked_symbol: "[x]",
            unchecked_symbol: "[ ]",
            focused_fg: Color::Yellow,
            unfocused_fg: Color::White,
            disabled_fg: Color::DarkGray,
            checked_fg: Color::Green,
        }
    }
}

impl From<&crate::theme::Theme> for CheckBoxStyle {
    fn from(theme: &crate::theme::Theme) -> Self {
        let p = &theme.palette;
        Self {
            checked_symbol: "[x]",
            unchecked_symbol: "[ ]",
            focused_fg: p.primary,
            unfocused_fg: p.text,
            disabled_fg: p.text_disabled,
            checked_fg: p.success,
        }
    }
}

impl CheckBoxStyle {
    /// ASCII style with brackets: `[x]` and `[ ]`
    pub fn ascii() -> Self {
        Self::default()
    }

    /// Unicode box style: `☑` and `☐`
    pub fn unicode() -> Self {
        Self {
            checked_symbol: "☑",
            unchecked_symbol: "☐",
            ..Default::default()
        }
    }

    /// Unicode checkmark style: `✓` and `○`
    pub fn checkmark() -> Self {
        Self {
            checked_symbol: "✓",
            unchecked_symbol: "○",
            ..Default::default()
        }
    }

    /// Custom symbols.
    pub fn custom(checked: &'static str, unchecked: &'static str) -> Self {
        Self {
            checked_symbol: checked,
            unchecked_symbol: unchecked,
            ..Default::default()
        }
    }

    /// Set the focused foreground color.
    pub fn focused_fg(mut self, color: Color) -> Self {
        self.focused_fg = color;
        self
    }

    /// Set the unfocused foreground color.
    pub fn unfocused_fg(mut self, color: Color) -> Self {
        self.unfocused_fg = color;
        self
    }

    /// Set the disabled foreground color.
    pub fn disabled_fg(mut self, color: Color) -> Self {
        self.disabled_fg = color;
        self
    }

    /// Set the checked foreground color.
    pub fn checked_fg(mut self, color: Color) -> Self {
        self.checked_fg = color;
        self
    }
}

/// CheckBox widget.
///
/// A toggleable checkbox with a label that supports focus styling
/// and mouse click regions.
pub struct CheckBox<'a> {
    label: &'a str,
    state: &'a CheckBoxState,
    style: CheckBoxStyle,
    focus_id: FocusId,
}

impl<'a> CheckBox<'a> {
    /// Create a new checkbox.
    ///
    /// # Arguments
    ///
    /// * `label` - The text label displayed next to the checkbox
    /// * `state` - Reference to the checkbox state
    pub fn new(label: &'a str, state: &'a CheckBoxState) -> Self {
        Self {
            label,
            state,
            style: CheckBoxStyle::default(),
            focus_id: FocusId::default(),
        }
    }

    /// Set the checkbox style.
    pub fn style(mut self, style: CheckBoxStyle) -> Self {
        self.style = style;
        self
    }

    /// Apply a theme to this checkbox.
    pub fn theme(self, theme: &crate::theme::Theme) -> Self {
        self.style(CheckBoxStyle::from(theme))
    }

    /// Set the focus ID.
    pub fn focus_id(mut self, id: FocusId) -> Self {
        self.focus_id = id;
        self
    }

    /// Build the display line for this checkbox.
    fn build_line(&self) -> Line<'a> {
        let symbol = if self.state.checked {
            self.style.checked_symbol
        } else {
            self.style.unchecked_symbol
        };

        let fg_color = if !self.state.enabled {
            self.style.disabled_fg
        } else if self.state.focused {
            self.style.focused_fg
        } else if self.state.checked {
            self.style.checked_fg
        } else {
            self.style.unfocused_fg
        };

        let mut style = Style::default().fg(fg_color);
        if self.state.focused && self.state.enabled {
            style = style.add_modifier(Modifier::BOLD);
        }

        Line::from(vec![
            Span::styled(symbol, style),
            Span::styled(" ", style),
            Span::styled(self.label, style),
        ])
    }

    /// Calculate width needed for this checkbox.
    pub fn width(&self) -> u16 {
        let symbol_width = if self.state.checked {
            self.style.checked_symbol.width()
        } else {
            self.style.unchecked_symbol.width()
        };
        u16::try_from(symbol_width + 1 + self.label.width()).unwrap_or(u16::MAX)
    }

    /// Render the checkbox and return the click region.
    ///
    /// Use this method when you need to track click regions for mouse handling.
    pub fn render_stateful(self, area: Rect, buf: &mut Buffer) -> ClickRegion<CheckBoxAction> {
        let width = self.width().min(area.width);
        let click_area = Rect::new(area.x, area.y, width, 1);

        let line = self.build_line();
        let paragraph = Paragraph::new(line);
        paragraph.render(area, buf);

        ClickRegion::new(click_area, CheckBoxAction::Toggle)
    }
}

impl Widget for CheckBox<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let line = self.build_line();
        let paragraph = Paragraph::new(line);
        paragraph.render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_default() {
        let state = CheckBoxState::default();
        assert!(!state.checked);
        assert!(!state.focused);
        assert!(state.enabled);
    }

    #[test]
    fn test_state_new() {
        let state = CheckBoxState::new(true);
        assert!(state.checked);
        assert!(!state.focused);
        assert!(state.enabled);
    }

    #[test]
    fn test_toggle() {
        let mut state = CheckBoxState::new(false);
        assert!(!state.checked);

        state.toggle();
        assert!(state.checked);

        state.toggle();
        assert!(!state.checked);
    }

    #[test]
    fn test_toggle_disabled() {
        let mut state = CheckBoxState::new(false);
        state.enabled = false;

        state.toggle();
        assert!(!state.checked); // Should not change when disabled
    }

    #[test]
    fn test_set_checked() {
        let mut state = CheckBoxState::new(false);

        state.set_checked(true);
        assert!(state.checked);

        state.set_checked(false);
        assert!(!state.checked);
    }

    #[test]
    fn test_set_checked_disabled() {
        let mut state = CheckBoxState::new(false);
        state.enabled = false;

        state.set_checked(true);
        assert!(!state.checked); // Should not change when disabled
    }

    #[test]
    fn test_style_default() {
        let style = CheckBoxStyle::default();
        assert_eq!(style.checked_symbol, "[x]");
        assert_eq!(style.unchecked_symbol, "[ ]");
    }

    #[test]
    fn test_style_unicode() {
        let style = CheckBoxStyle::unicode();
        assert_eq!(style.checked_symbol, "☑");
        assert_eq!(style.unchecked_symbol, "☐");
    }

    #[test]
    fn test_style_checkmark() {
        let style = CheckBoxStyle::checkmark();
        assert_eq!(style.checked_symbol, "✓");
        assert_eq!(style.unchecked_symbol, "○");
    }

    #[test]
    fn test_style_custom() {
        let style = CheckBoxStyle::custom("ON", "OFF");
        assert_eq!(style.checked_symbol, "ON");
        assert_eq!(style.unchecked_symbol, "OFF");
    }

    #[test]
    fn test_checkbox_width() {
        let state = CheckBoxState::new(false);
        let checkbox = CheckBox::new("Test", &state);

        // "[ ] Test" = 3 + 1 + 4 = 8
        assert_eq!(checkbox.width(), 8);
    }

    #[test]
    fn test_checkbox_width_unicode() {
        let state = CheckBoxState::new(true);
        let checkbox = CheckBox::new("Test", &state).style(CheckBoxStyle::unicode());

        // "☑ Test" = 1 + 1 + 4 = 6
        assert_eq!(checkbox.width(), 6);
    }

    #[test]
    fn test_render_basic() {
        let state = CheckBoxState::new(true);
        let checkbox = CheckBox::new("Test", &state);

        let area = Rect::new(0, 0, 20, 1);
        let mut buffer = Buffer::empty(area);

        checkbox.render(area, &mut buffer);

        // Check that content was rendered
        let content: String = (0..8)
            .map(|x| buffer[(x, 0)].symbol().to_string())
            .collect();
        assert!(content.contains("[x]"));
    }

    #[test]
    fn test_render_stateful() {
        let state = CheckBoxState::new(false);
        let checkbox = CheckBox::new("Click me", &state);

        let area = Rect::new(5, 3, 20, 1);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 30, 10));

        let click_region = checkbox.render_stateful(area, &mut buffer);

        // Click region should match the checkbox area
        assert_eq!(click_region.area.x, 5);
        assert_eq!(click_region.area.y, 3);
        assert_eq!(click_region.data, CheckBoxAction::Toggle);
    }

    #[test]
    fn test_click_region_detection() {
        let state = CheckBoxState::new(false);
        let checkbox = CheckBox::new("Test", &state);

        let area = Rect::new(10, 5, 20, 1);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 40, 10));

        let click_region = checkbox.render_stateful(area, &mut buffer);

        // Should detect clicks within the checkbox
        assert!(click_region.contains(10, 5));
        assert!(click_region.contains(15, 5));

        // Should not detect clicks outside
        assert!(!click_region.contains(9, 5));
        assert!(!click_region.contains(10, 4));
        assert!(!click_region.contains(10, 6));
    }

    #[test]
    fn test_click_region_cjk_label() {
        let state = CheckBoxState::new(false);
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 1));
        let region =
            CheckBox::new("通知を有効", &state).render_stateful(Rect::new(0, 0, 40, 1), &mut buf);
        // "[ ] " = 4 cols + 5 wide chars = 14 cols
        assert_eq!(region.area.width, 14);
    }
}

#[cfg(feature = "tui-pantry")]
pub mod ingredient {
    use super::{CheckBox, CheckBoxAction, CheckBoxState, CheckBoxStyle};
    use crate::events::is_left_click;
    use crate::traits::ClickRegion;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::{KeyCode, MouseEvent};
    use ratatui::layout::{Position, Rect};
    use std::cell::RefCell;
    use tui_pantry::{Ingredient, PropInfo};

    pub struct CheckBoxIngredient {
        label: &'static str,
        state: RefCell<CheckBoxState>,
        click_region: RefCell<Option<ClickRegion<CheckBoxAction>>>,
        pub props: [PropInfo; 3],
    }

    impl CheckBoxIngredient {
        pub fn new() -> Self {
            let mut state = CheckBoxState::new(false);
            state.set_focused(true);
            Self {
                label: "Enable notifications",
                state: RefCell::new(state),
                click_region: RefCell::new(None),
                props: props(),
            }
        }
    }

    impl Default for CheckBoxIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for CheckBoxIngredient {
        fn group(&self) -> &str {
            "Interactive"
        }

        fn name(&self) -> &str {
            "CheckBox"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::checkbox"
        }

        fn description(&self) -> &str {
            "Toggleable checkbox with label, keyboard activation and mouse click support"
        }

        fn props(&self) -> &[PropInfo] {
            &self.props
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let state = self.state.borrow();
            let region = CheckBox::new(self.label, &state)
                .style(CheckBoxStyle::unicode())
                .render_stateful(area, buf);
            drop(state);
            *self.click_region.borrow_mut() = Some(region);
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            match code {
                KeyCode::Enter | KeyCode::Char(' ') => {
                    self.state.borrow_mut().toggle();
                    true
                }
                _ => false,
            }
        }

        fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
            if !is_left_click(&event) {
                return false;
            }
            let pos = Position::new(event.column, event.row);
            let hit = self
                .click_region
                .borrow()
                .as_ref()
                .map(|region| region.contains(event.column, event.row))
                .unwrap_or_else(|| area.contains(pos));
            if hit {
                self.state.borrow_mut().toggle();
                true
            } else {
                false
            }
        }
    }

    fn props() -> [PropInfo; 3] {
        [
            PropInfo {
                name: "label",
                ty: "&str",
                description: "Text label displayed next to the checkbox",
            },
            PropInfo {
                name: "checked",
                ty: "bool",
                description: "Initial checked state",
            },
            PropInfo {
                name: "style",
                ty: "CheckBoxStyle",
                description: "Symbol and color preset (ascii, unicode, checkmark)",
            },
        ]
    }

    pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
        vec![Box::new(CheckBoxIngredient::new())]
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
            assert_eq!(samples[0].source(), "ratatui_interact::components::checkbox");
        }

        #[test]
        fn handle_key_should_toggle_state_when_space_or_enter_pressed() {
            let mut sample = CheckBoxIngredient::new();
            assert!(!sample.state.borrow().checked);
            assert!(sample.handle_key(KeyCode::Char(' ')));
            assert!(sample.state.borrow().checked);
            assert!(sample.handle_key(KeyCode::Enter));
            assert!(!sample.state.borrow().checked);
            assert!(!sample.handle_key(KeyCode::Char('a')));
        }

        #[test]
        fn handle_mouse_should_toggle_state_when_left_click_inside_region() {
            let mut sample = CheckBoxIngredient::new();
            let area = Rect::new(0, 0, 30, 1);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);

            assert!(sample.handle_mouse(left_click(2, 0), area));
            assert!(sample.state.borrow().checked);
            assert!(!sample.handle_mouse(left_click(29, 0), area));
        }

        #[test]
        fn render_should_draw_unchecked_symbol_when_state_is_unchecked() {
            let sample = CheckBoxIngredient::new();
            let area = Rect::new(0, 0, 30, 1);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            assert_eq!(buf[(0, 0)].symbol(), "☐");
            assert_eq!(buf[(2, 0)].symbol(), "E");
        }
    }
}
