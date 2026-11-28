//! Button component - Various button views
//!
//! Supports single-line, multi-line (block), icon+text, and toggle button styles.
//!
//! # Example
//!
//! ```rust
//! use ratatui_interact::components::{Button, ButtonState, ButtonVariant};
//!
//! let state = ButtonState::enabled();
//!
//! // Single line button
//! let button = Button::new("Submit", &state)
//!     .variant(ButtonVariant::SingleLine);
//!
//! // Icon button
//! let save_btn = Button::new("Save", &state)
//!     .icon("💾");
//!
//! // Toggle button
//! let mut toggle_state = ButtonState::enabled();
//! toggle_state.toggled = true;
//! let toggle = Button::new("Dark Mode", &toggle_state)
//!     .variant(ButtonVariant::Toggle);
//! ```

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
};

use unicode_width::UnicodeWidthStr;

use crate::traits::{ClickRegion, ClickRegionRegistry, FocusId};

/// Actions a button can emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonAction {
    /// Button was clicked/activated.
    Click,
}

/// State for a button.
#[derive(Debug, Clone)]
pub struct ButtonState {
    /// Whether the button has focus.
    pub focused: bool,
    /// Whether the button is currently pressed.
    pub pressed: bool,
    /// Whether the button is enabled.
    pub enabled: bool,
    /// For toggle buttons: whether the button is toggled on.
    pub toggled: bool,
}

impl Default for ButtonState {
    fn default() -> Self {
        Self {
            focused: false,
            pressed: false,
            enabled: true,
            toggled: false,
        }
    }
}

impl ButtonState {
    /// Create an enabled button state.
    pub fn enabled() -> Self {
        Self {
            enabled: true,
            ..Default::default()
        }
    }

    /// Create a disabled button state.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Default::default()
        }
    }

    /// Create a toggled-on button state.
    pub fn toggled(toggled: bool) -> Self {
        Self {
            toggled,
            enabled: true,
            ..Default::default()
        }
    }

    /// Set the focus state.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Set the pressed state.
    pub fn set_pressed(&mut self, pressed: bool) {
        self.pressed = pressed;
    }

    /// Set the enabled state.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Toggle the toggled state.
    pub fn toggle(&mut self) {
        if self.enabled {
            self.toggled = !self.toggled;
        }
    }
}

/// Button style variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Single line button: `[ Text ]`
    #[default]
    SingleLine,
    /// Multi-line block button with border.
    Block,
    /// Icon with text: `🔍 Search`
    IconText,
    /// Toggle button (highlighted when toggled).
    Toggle,
    /// Minimal style - just text, changes color on focus.
    Minimal,
}

/// Button styling.
#[derive(Debug, Clone)]
pub struct ButtonStyle {
    /// The button variant.
    pub variant: ButtonVariant,
    /// Foreground color when focused.
    pub focused_fg: Color,
    /// Background color when focused.
    pub focused_bg: Color,
    /// Foreground color when unfocused.
    pub unfocused_fg: Color,
    /// Background color when unfocused.
    pub unfocused_bg: Color,
    /// Foreground color when disabled.
    pub disabled_fg: Color,
    /// Foreground color when pressed.
    pub pressed_fg: Color,
    /// Background color when pressed.
    pub pressed_bg: Color,
    /// Foreground color when toggled.
    pub toggled_fg: Color,
    /// Background color when toggled.
    pub toggled_bg: Color,
}

impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            variant: ButtonVariant::SingleLine,
            focused_fg: Color::Black,
            focused_bg: Color::Yellow,
            unfocused_fg: Color::White,
            unfocused_bg: Color::DarkGray,
            disabled_fg: Color::DarkGray,
            pressed_fg: Color::Black,
            pressed_bg: Color::White,
            toggled_fg: Color::Black,
            toggled_bg: Color::Green,
        }
    }
}

impl ButtonStyle {
    /// Create a style for a specific variant.
    pub fn new(variant: ButtonVariant) -> Self {
        Self {
            variant,
            ..Default::default()
        }
    }

    /// Set the variant.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set focused colors.
    pub fn focused(mut self, fg: Color, bg: Color) -> Self {
        self.focused_fg = fg;
        self.focused_bg = bg;
        self
    }

    /// Set unfocused colors.
    pub fn unfocused(mut self, fg: Color, bg: Color) -> Self {
        self.unfocused_fg = fg;
        self.unfocused_bg = bg;
        self
    }

    /// Set toggled colors.
    pub fn toggled(mut self, fg: Color, bg: Color) -> Self {
        self.toggled_fg = fg;
        self.toggled_bg = bg;
        self
    }

    /// Primary button style (prominent).
    pub fn primary() -> Self {
        Self {
            focused_fg: Color::White,
            focused_bg: Color::Blue,
            unfocused_fg: Color::White,
            unfocused_bg: Color::Rgb(50, 100, 200),
            ..Default::default()
        }
    }

    /// Danger/destructive button style.
    pub fn danger() -> Self {
        Self {
            focused_fg: Color::White,
            focused_bg: Color::Red,
            unfocused_fg: Color::White,
            unfocused_bg: Color::Rgb(150, 50, 50),
            ..Default::default()
        }
    }

    /// Success button style.
    pub fn success() -> Self {
        Self {
            focused_fg: Color::White,
            focused_bg: Color::Green,
            unfocused_fg: Color::White,
            unfocused_bg: Color::Rgb(50, 150, 50),
            ..Default::default()
        }
    }
}

impl From<&crate::theme::Theme> for ButtonStyle {
    fn from(theme: &crate::theme::Theme) -> Self {
        let p = &theme.palette;
        Self {
            variant: ButtonVariant::SingleLine,
            focused_fg: p.highlight_fg,
            focused_bg: p.highlight_bg,
            unfocused_fg: p.text,
            unfocused_bg: Color::DarkGray,
            disabled_fg: p.text_disabled,
            pressed_fg: p.pressed_fg,
            pressed_bg: p.pressed_bg,
            toggled_fg: p.highlight_fg,
            toggled_bg: p.success,
        }
    }
}

/// Button widget.
///
/// A clickable button with various display styles.
pub struct Button<'a> {
    label: &'a str,
    icon: Option<&'a str>,
    state: &'a ButtonState,
    style: ButtonStyle,
    focus_id: FocusId,
    alignment: Alignment,
}

impl<'a> Button<'a> {
    /// Create a new button.
    ///
    /// # Arguments
    ///
    /// * `label` - The button text
    /// * `state` - Reference to the button state
    pub fn new(label: &'a str, state: &'a ButtonState) -> Self {
        Self {
            label,
            icon: None,
            state,
            style: ButtonStyle::default(),
            focus_id: FocusId::default(),
            alignment: Alignment::Center,
        }
    }

    /// Set an icon to display before the label.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Set the button style.
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    /// Apply a theme to this button.
    pub fn theme(self, theme: &crate::theme::Theme) -> Self {
        self.style(ButtonStyle::from(theme))
    }

    /// Set the button variant.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.style.variant = variant;
        self
    }

    /// Set the focus ID.
    pub fn focus_id(mut self, id: FocusId) -> Self {
        self.focus_id = id;
        self
    }

    /// Set the text alignment.
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Get the current style based on state.
    fn current_style(&self) -> Style {
        if !self.state.enabled {
            Style::default().fg(self.style.disabled_fg)
        } else if self.state.pressed {
            Style::default()
                .fg(self.style.pressed_fg)
                .bg(self.style.pressed_bg)
        } else if self.style.variant == ButtonVariant::Toggle && self.state.toggled {
            Style::default()
                .fg(self.style.toggled_fg)
                .bg(self.style.toggled_bg)
                .add_modifier(Modifier::BOLD)
        } else if self.state.focused {
            Style::default()
                .fg(self.style.focused_fg)
                .bg(self.style.focused_bg)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(self.style.unfocused_fg)
                .bg(self.style.unfocused_bg)
        }
    }

    /// Build the button text.
    fn build_text(&self) -> String {
        match self.style.variant {
            ButtonVariant::SingleLine | ButtonVariant::Toggle => {
                if let Some(icon) = self.icon {
                    format!(" {} {} ", icon, self.label)
                } else {
                    format!(" {} ", self.label)
                }
            }
            ButtonVariant::Block | ButtonVariant::IconText | ButtonVariant::Minimal => {
                if let Some(icon) = self.icon {
                    format!("{} {}", icon, self.label)
                } else {
                    self.label.to_string()
                }
            }
        }
    }

    /// Calculate minimum width for this button.
    pub fn min_width(&self) -> u16 {
        let text = self.build_text();
        let text_len = u16::try_from(text.width()).unwrap_or(u16::MAX);

        match self.style.variant {
            ButtonVariant::Block => text_len.saturating_add(4), // Border + padding
            _ => text_len,
        }
    }

    /// Calculate minimum height for this button.
    pub fn min_height(&self) -> u16 {
        match self.style.variant {
            ButtonVariant::Block => 3, // Border top + content + border bottom
            _ => 1,
        }
    }

    /// Render the button and return the click region.
    ///
    /// This method renders the button and returns a `ClickRegion` that you must
    /// register with a `ClickRegionRegistry` to enable mouse click support.
    ///
    /// For a more convenient API, consider using `render_with_registry()` which
    /// handles both rendering and registration in one call.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_interact::components::{Button, ButtonState};
    /// use ratatui_interact::traits::ClickRegionRegistry;
    /// use ratatui::layout::Rect;
    /// use ratatui::buffer::Buffer;
    ///
    /// let state = ButtonState::enabled();
    /// let button = Button::new("OK", &state);
    /// let area = Rect::new(0, 0, 10, 1);
    /// let mut buf = Buffer::empty(Rect::new(0, 0, 20, 5));
    /// let mut registry: ClickRegionRegistry<usize> = ClickRegionRegistry::new();
    ///
    /// let region = button.render_stateful(area, &mut buf);
    /// registry.register(region.area, 0);
    /// ```
    pub fn render_stateful(self, area: Rect, buf: &mut Buffer) -> ClickRegion<ButtonAction> {
        let click_area = match self.style.variant {
            ButtonVariant::Block => area,
            _ => {
                let width = self.min_width().min(area.width);
                // Match where `Paragraph` places the line (IconText is always left-aligned)
                let offset = match (self.style.variant, self.alignment) {
                    (ButtonVariant::IconText, _) | (_, Alignment::Left) => 0,
                    (_, Alignment::Center) => (area.width / 2).saturating_sub(width / 2),
                    (_, Alignment::Right) => area.width - width,
                };
                Rect::new(area.x + offset, area.y, width, area.height.min(1))
            }
        };

        self.render(area, buf);

        ClickRegion::new(click_area, ButtonAction::Click)
    }

    /// Render the button and automatically register its click region.
    ///
    /// This is a convenience method that combines `render_stateful()` with
    /// registry registration. Use this when you have a `ClickRegionRegistry`
    /// and want to avoid the two-step render + register pattern.
    ///
    /// # Arguments
    ///
    /// * `area` - The area to render the button in
    /// * `buf` - The buffer to render to
    /// * `registry` - The click region registry to register with
    /// * `data` - The data to associate with this button's click region
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_interact::components::{Button, ButtonState};
    /// use ratatui_interact::traits::ClickRegionRegistry;
    /// use ratatui::layout::Rect;
    /// use ratatui::buffer::Buffer;
    ///
    /// let state = ButtonState::enabled();
    /// let mut registry: ClickRegionRegistry<usize> = ClickRegionRegistry::new();
    ///
    /// // Clear before each render cycle
    /// registry.clear();
    ///
    /// let button = Button::new("OK", &state);
    /// let area = Rect::new(0, 0, 10, 1);
    /// let mut buf = Buffer::empty(Rect::new(0, 0, 20, 5));
    ///
    /// // Render and register in one call
    /// button.render_with_registry(area, &mut buf, &mut registry, 0);
    ///
    /// // Later, check for clicks
    /// if let Some(&idx) = registry.handle_click(5, 0) {
    ///     println!("Button {} clicked!", idx);
    /// }
    /// ```
    pub fn render_with_registry<D: Clone>(
        self,
        area: Rect,
        buf: &mut Buffer,
        registry: &mut ClickRegionRegistry<D>,
        data: D,
    ) {
        let region = self.render_stateful(area, buf);
        registry.register(region.area, data);
    }
}

impl Widget for Button<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let style = self.current_style();
        let text = self.build_text();

        match self.style.variant {
            ButtonVariant::SingleLine | ButtonVariant::Toggle | ButtonVariant::Minimal => {
                let line = Line::from(Span::styled(text, style));
                let paragraph = Paragraph::new(line).alignment(self.alignment);
                paragraph.render(area, buf);
            }

            ButtonVariant::Block => {
                let block = Block::default().borders(Borders::ALL).border_style(style);

                let inner = block.inner(area);
                block.render(area, buf);

                let paragraph = Paragraph::new(text).style(style).alignment(self.alignment);
                paragraph.render(inner, buf);
            }

            ButtonVariant::IconText => {
                let line = Line::from(Span::styled(text, style));
                let paragraph = Paragraph::new(line);
                paragraph.render(area, buf);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_default() {
        let state = ButtonState::default();
        assert!(!state.focused);
        assert!(!state.pressed);
        assert!(state.enabled);
        assert!(!state.toggled);
    }

    #[test]
    fn test_state_enabled() {
        let state = ButtonState::enabled();
        assert!(state.enabled);
        assert!(!state.focused);
    }

    #[test]
    fn test_state_disabled() {
        let state = ButtonState::disabled();
        assert!(!state.enabled);
    }

    #[test]
    fn test_state_toggled() {
        let state = ButtonState::toggled(true);
        assert!(state.toggled);
        assert!(state.enabled);
    }

    #[test]
    fn test_toggle() {
        let mut state = ButtonState::enabled();
        assert!(!state.toggled);

        state.toggle();
        assert!(state.toggled);

        state.toggle();
        assert!(!state.toggled);
    }

    #[test]
    fn test_toggle_disabled() {
        let mut state = ButtonState::disabled();
        state.toggled = false;

        state.toggle();
        assert!(!state.toggled); // Should not change when disabled
    }

    #[test]
    fn test_button_text_single_line() {
        let state = ButtonState::enabled();
        let button = Button::new("Click", &state).variant(ButtonVariant::SingleLine);

        assert_eq!(button.build_text(), " Click ");
    }

    #[test]
    fn test_button_text_with_icon() {
        let state = ButtonState::enabled();
        let button = Button::new("Save", &state).icon("💾");

        assert_eq!(button.build_text(), " 💾 Save ");
    }

    #[test]
    fn test_button_min_width() {
        let state = ButtonState::enabled();

        let button = Button::new("OK", &state).variant(ButtonVariant::SingleLine);
        assert_eq!(button.min_width(), 4); // " OK "

        let button = Button::new("OK", &state).variant(ButtonVariant::Block);
        assert_eq!(button.min_width(), 6); // "OK" + 4 for border
    }

    #[test]
    fn test_button_min_height() {
        let state = ButtonState::enabled();

        let button = Button::new("OK", &state).variant(ButtonVariant::SingleLine);
        assert_eq!(button.min_height(), 1);

        let button = Button::new("OK", &state).variant(ButtonVariant::Block);
        assert_eq!(button.min_height(), 3);
    }

    #[test]
    fn test_render_stateful() {
        let state = ButtonState::enabled();
        let button = Button::new("Test", &state);

        let area = Rect::new(5, 3, 20, 1);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 30, 10));

        let click_region = button.render_stateful(area, &mut buffer);

        // " Test " (6 cols) centered in 20 cols starts 7 cols in
        assert_eq!(click_region.area.x, 12);
        assert_eq!(click_region.area.width, 6);
        assert_eq!(click_region.area.y, 3);
        assert_eq!(click_region.data, ButtonAction::Click);
    }

    #[test]
    fn test_render_with_registry() {
        use crate::traits::ClickRegionRegistry;

        let state = ButtonState::enabled();
        let button = Button::new("Click", &state);
        let area = Rect::new(5, 3, 20, 1);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 30, 10));
        let mut registry: ClickRegionRegistry<&str> = ClickRegionRegistry::new();

        button.render_with_registry(area, &mut buffer, &mut registry, "test_button");

        // Verify registry has the region
        assert_eq!(registry.len(), 1);

        // Verify click detection works - click on the (centered) label
        assert_eq!(registry.handle_click(14, 3), Some(&"test_button"));

        // Verify click outside returns None
        assert_eq!(registry.handle_click(100, 100), None);
    }

    #[test]
    fn test_render_with_registry_multiple_buttons() {
        use crate::traits::ClickRegionRegistry;

        let mut registry: ClickRegionRegistry<usize> = ClickRegionRegistry::new();
        let mut buffer = Buffer::empty(Rect::new(0, 0, 50, 10));

        // Render three buttons
        let state = ButtonState::enabled();

        let button1 = Button::new("OK", &state);
        button1.render_with_registry(Rect::new(0, 0, 10, 1), &mut buffer, &mut registry, 0);

        let button2 = Button::new("Cancel", &state);
        button2.render_with_registry(Rect::new(15, 0, 12, 1), &mut buffer, &mut registry, 1);

        let button3 = Button::new("Help", &state);
        button3.render_with_registry(Rect::new(30, 0, 10, 1), &mut buffer, &mut registry, 2);

        // Verify all buttons are registered
        assert_eq!(registry.len(), 3);

        // Verify clicking each button returns the correct index
        assert_eq!(registry.handle_click(4, 0), Some(&0)); // OK
        assert_eq!(registry.handle_click(18, 0), Some(&1)); // Cancel
        assert_eq!(registry.handle_click(32, 0), Some(&2)); // Help

        // Verify clicking in gaps returns None
        assert_eq!(registry.handle_click(12, 0), None);
    }

    #[test]
    fn test_style_presets() {
        let primary = ButtonStyle::primary();
        assert_eq!(primary.focused_bg, Color::Blue);

        let danger = ButtonStyle::danger();
        assert_eq!(danger.focused_bg, Color::Red);

        let success = ButtonStyle::success();
        assert_eq!(success.focused_bg, Color::Green);
    }

    #[test]
    fn test_style_builder() {
        let style = ButtonStyle::default()
            .variant(ButtonVariant::Toggle)
            .focused(Color::White, Color::Cyan)
            .toggled(Color::Black, Color::Magenta);

        assert_eq!(style.variant, ButtonVariant::Toggle);
        assert_eq!(style.focused_fg, Color::White);
        assert_eq!(style.focused_bg, Color::Cyan);
        assert_eq!(style.toggled_fg, Color::Black);
        assert_eq!(style.toggled_bg, Color::Magenta);
    }

    #[test]
    fn test_current_style_states() {
        // Disabled state
        let state = ButtonState::disabled();
        let button = Button::new("Test", &state);
        let style = button.current_style();
        assert_eq!(style.fg, Some(button.style.disabled_fg));

        // Focused state
        let mut state = ButtonState::enabled();
        state.focused = true;
        let button = Button::new("Test", &state);
        let style = button.current_style();
        assert_eq!(style.fg, Some(button.style.focused_fg));
        assert_eq!(style.bg, Some(button.style.focused_bg));

        // Toggled state
        let mut state = ButtonState::enabled();
        state.toggled = true;
        let button = Button::new("Test", &state).variant(ButtonVariant::Toggle);
        let style = button.current_style();
        assert_eq!(style.fg, Some(button.style.toggled_fg));
        assert_eq!(style.bg, Some(button.style.toggled_bg));
    }

    #[test]
    fn test_click_region_covers_centered_text() {
        let state = ButtonState::enabled();
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
        let region = Button::new("OK", &state).render_stateful(Rect::new(0, 0, 20, 1), &mut buf);
        let ok_x = (0..20).find(|&x| buf[(x, 0)].symbol() == "O").unwrap();
        assert!(
            region.area.x <= ok_x && ok_x < region.area.x + region.area.width,
            "click region {:?} does not contain the rendered label at x={ok_x}",
            region.area
        );
    }

    #[test]
    fn test_click_region_alignment() {
        let state = ButtonState::enabled();
        let area = Rect::new(2, 0, 20, 1);
        let mut buf = Buffer::empty(Rect::new(0, 0, 30, 1));

        let left = Button::new("OK", &state)
            .alignment(Alignment::Left)
            .render_stateful(area, &mut buf);
        assert_eq!(left.area, Rect::new(2, 0, 4, 1));

        let right = Button::new("OK", &state)
            .alignment(Alignment::Right)
            .render_stateful(area, &mut buf);
        assert_eq!(right.area, Rect::new(18, 0, 4, 1));
        assert_eq!(buf[(19, 0)].symbol(), "O");

        let icon_text = Button::new("OK", &state)
            .variant(ButtonVariant::IconText)
            .render_stateful(area, &mut buf);
        assert_eq!(icon_text.area.x, 2);
    }

    #[test]
    fn test_min_width_uses_display_width() {
        let state = ButtonState::enabled();
        let button = Button::new("Save", &state).icon("💾");
        // " 💾 Save " is 9 columns
        assert_eq!(button.min_width(), 9);
    }
}

#[cfg(feature = "tui-pantry")]
pub mod ingredient {
    use super::{Button, ButtonAction, ButtonState, ButtonStyle, ButtonVariant};
    use crate::events::is_left_click;
    use crate::traits::ClickRegion;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::{KeyCode, MouseEvent};
    use ratatui::layout::Rect;
    use std::cell::RefCell;
    use tui_pantry::{Ingredient, PropInfo};

    pub struct ButtonIngredient {
        label: String,
        variant: ButtonVariant,
        style: ButtonStyle,
        state: ButtonState,
        region: RefCell<Option<ClickRegion<ButtonAction>>>,
    }

    impl ButtonIngredient {
        pub fn new(label: &str, variant: ButtonVariant, style: ButtonStyle) -> Self {
            Self {
                label: label.to_string(),
                variant,
                style,
                state: ButtonState::enabled(),
                region: RefCell::new(None),
            }
        }

        /// Activate the button: toggle for Toggle variant, pressed otherwise.
        fn activate(&mut self) {
            if !self.state.enabled {
                return;
            }
            match self.variant {
                ButtonVariant::Toggle => self.state.toggle(),
                _ => self.state.set_pressed(true),
            }
        }
    }

    impl Default for ButtonIngredient {
        fn default() -> Self {
            Self::new("Submit", ButtonVariant::SingleLine, ButtonStyle::primary())
        }
    }

    impl Ingredient for ButtonIngredient {
        fn group(&self) -> &str {
            "Interactive"
        }

        fn name(&self) -> &str {
            match self.variant {
                ButtonVariant::Toggle => "Button - Toggle",
                _ => "Button",
            }
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::button"
        }

        fn description(&self) -> &str {
            "Clickable button with single-line, block, icon+text, toggle and minimal styles"
        }

        fn props(&self) -> &[PropInfo] {
            &[
                PropInfo {
                    name: "label",
                    ty: "&str",
                    description: "Button text",
                },
                PropInfo {
                    name: "variant",
                    ty: "ButtonVariant",
                    description: "SingleLine, Block, IconText, Toggle or Minimal",
                },
                PropInfo {
                    name: "style",
                    ty: "ButtonStyle",
                    description: "Colors for focused, pressed, toggled and disabled states",
                },
            ]
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let region = Button::new(&self.label, &self.state)
                .variant(self.variant)
                .style(self.style.clone())
                .render_stateful(area, buf);
            *self.region.borrow_mut() = Some(region);
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            match code {
                KeyCode::Enter | KeyCode::Char(' ') => {
                    self.activate();
                    true
                }
                _ => false,
            }
        }

        fn handle_mouse(&mut self, event: MouseEvent, _area: Rect) -> bool {
            if !is_left_click(&event) {
                return false;
            }
            let hit = self
                .region
                .borrow()
                .as_ref()
                .map(|r| r.contains(event.column, event.row))
                .unwrap_or(false);
            if hit {
                self.activate();
            }
            hit
        }
    }

    pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
        vec![
            Box::new(ButtonIngredient::new(
                "Submit",
                ButtonVariant::SingleLine,
                ButtonStyle::primary(),
            )),
            Box::new(ButtonIngredient::new(
                "Dark Mode",
                ButtonVariant::Toggle,
                ButtonStyle::default(),
            )),
        ]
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
        fn render_should_draw_label_when_area_fits() {
            let sample = ButtonIngredient::default();
            let area = Rect::new(0, 0, 8, 1); // exact width of " Submit "
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            assert_eq!(buf[(1, 0)].symbol(), "S"); // " Submit "
        }

        #[test]
        fn handle_key_should_toggle_state_when_activate_key_pressed() {
            let mut sample = ButtonIngredient::new(
                "Dark Mode",
                ButtonVariant::Toggle,
                ButtonStyle::default(),
            );
            assert!(!sample.state.toggled);
            assert!(sample.handle_key(KeyCode::Enter));
            assert!(sample.state.toggled);
            assert!(sample.handle_key(KeyCode::Char(' ')));
            assert!(!sample.state.toggled);
        }

        #[test]
        fn handle_mouse_should_press_button_when_left_click_inside_region() {
            let mut sample = ButtonIngredient::default();
            let area = Rect::new(0, 0, 20, 1);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            assert!(!sample.state.pressed);
            assert!(sample.handle_mouse(left_click(2, 0), area));
            assert!(sample.state.pressed);
            // Click outside the stored region is not consumed.
            assert!(!sample.handle_mouse(left_click(2, 5), area));
        }
    }
}
