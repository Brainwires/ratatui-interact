//! Container component - Popup dialogs with focus management
//!
//! Provides a generic popup dialog container that manages child components,
//! handles Tab navigation, and supports mouse click interactions.
//!
//! # Example
//!
//! ```rust,ignore
//! use ratatui_interact::components::{DialogConfig, DialogState, PopupDialog};
//! use ratatui_interact::traits::ContainerAction;
//!
//! // Create dialog configuration
//! let config = DialogConfig::new("Settings")
//!     .width_percent(50)
//!     .height_percent(40)
//!     .buttons(vec![
//!         ("Cancel".to_string(), ContainerAction::Close),
//!         ("Save".to_string(), ContainerAction::Submit),
//!     ]);
//!
//! // Create dialog state
//! let mut state = DialogState::new(MyContent::default());
//! state.show();
//!
//! // Render in your draw function
//! let mut dialog = PopupDialog::new(&config, &mut state, |frame, area, content| {
//!     // Render your content here
//! });
//! dialog.render(frame);
//! ```

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::{
    state::FocusManager,
    traits::{ClickRegionRegistry, ContainerAction, EventResult},
};

/// Focus targets within a dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DialogFocusTarget {
    /// A child component by index.
    Child(usize),
    /// A dialog button by index.
    Button(usize),
    /// The close button (if present).
    Close,
}

/// State for a dialog.
#[derive(Debug, Clone)]
pub struct DialogState<T> {
    /// Child component state.
    pub children: T,
    /// Focus manager for Tab navigation.
    pub focus: FocusManager<DialogFocusTarget>,
    /// Click regions registry.
    pub click_regions: ClickRegionRegistry<DialogFocusTarget>,
    /// Whether the dialog is visible.
    pub visible: bool,
}

impl<T: Default> Default for DialogState<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> DialogState<T> {
    /// Create a new dialog state.
    pub fn new(children: T) -> Self {
        Self {
            children,
            focus: FocusManager::new(),
            click_regions: ClickRegionRegistry::new(),
            visible: false,
        }
    }

    /// Show the dialog.
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Hide the dialog.
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Toggle dialog visibility.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Check if dialog is visible.
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Register a child for focus navigation.
    pub fn register_child(&mut self, index: usize) {
        self.focus.register(DialogFocusTarget::Child(index));
    }

    /// Register a button for focus navigation.
    pub fn register_button(&mut self, index: usize) {
        self.focus.register(DialogFocusTarget::Button(index));
    }

    /// Get the currently focused target.
    pub fn current_focus(&self) -> Option<&DialogFocusTarget> {
        self.focus.current()
    }

    /// Check if a child is focused.
    pub fn is_child_focused(&self, index: usize) -> bool {
        self.focus.is_focused(&DialogFocusTarget::Child(index))
    }

    /// Check if a button is focused.
    pub fn is_button_focused(&self, index: usize) -> bool {
        self.focus.is_focused(&DialogFocusTarget::Button(index))
    }
}

/// Configuration for a popup dialog.
#[derive(Debug, Clone)]
pub struct DialogConfig {
    /// Dialog title.
    pub title: String,
    /// Width as percentage of screen (0-100).
    pub width_percent: u16,
    /// Height as percentage of screen (0-100).
    pub height_percent: u16,
    /// Minimum width in columns.
    pub min_width: u16,
    /// Minimum height in rows.
    pub min_height: u16,
    /// Maximum width in columns.
    pub max_width: u16,
    /// Maximum height in rows.
    pub max_height: u16,
    /// Border color.
    pub border_color: Color,
    /// Border color when focused.
    pub focused_border_color: Color,
    /// Close dialog on Escape.
    pub close_on_escape: bool,
    /// Close dialog when clicking outside.
    pub close_on_outside_click: bool,
    /// Dialog buttons (label, action).
    pub buttons: Vec<(String, ContainerAction)>,
}

impl Default for DialogConfig {
    fn default() -> Self {
        Self {
            title: String::new(),
            width_percent: 60,
            height_percent: 50,
            min_width: 40,
            min_height: 10,
            max_width: 120,
            max_height: 40,
            border_color: Color::Blue,
            focused_border_color: Color::Cyan,
            close_on_escape: true,
            close_on_outside_click: true,
            buttons: vec![
                ("Cancel".to_string(), ContainerAction::Close),
                ("OK".to_string(), ContainerAction::Submit),
            ],
        }
    }
}

impl DialogConfig {
    /// Create a new dialog configuration with title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Default::default()
        }
    }

    /// Set the width percentage.
    pub fn width_percent(mut self, percent: u16) -> Self {
        self.width_percent = percent.min(100);
        self
    }

    /// Set the height percentage.
    pub fn height_percent(mut self, percent: u16) -> Self {
        self.height_percent = percent.min(100);
        self
    }

    /// Set minimum dimensions.
    pub fn min_size(mut self, width: u16, height: u16) -> Self {
        self.min_width = width;
        self.min_height = height;
        self
    }

    /// Set maximum dimensions.
    pub fn max_size(mut self, width: u16, height: u16) -> Self {
        self.max_width = width;
        self.max_height = height;
        self
    }

    /// Set the border color.
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = color;
        self
    }

    /// Set the focused border color.
    pub fn focused_border_color(mut self, color: Color) -> Self {
        self.focused_border_color = color;
        self
    }

    /// Set close on escape behavior.
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Set close on outside click behavior.
    pub fn close_on_outside_click(mut self, close: bool) -> Self {
        self.close_on_outside_click = close;
        self
    }

    /// Set dialog buttons.
    pub fn buttons(mut self, buttons: Vec<(String, ContainerAction)>) -> Self {
        self.buttons = buttons;
        self
    }

    /// Apply a theme to update colors from the palette.
    pub fn theme(mut self, theme: &crate::theme::Theme) -> Self {
        let p = &theme.palette;
        self.border_color = p.border;
        self.focused_border_color = p.border_accent;
        self
    }

    /// Add a single button.
    pub fn add_button(mut self, label: impl Into<String>, action: ContainerAction) -> Self {
        self.buttons.push((label.into(), action));
        self
    }

    /// Clear all buttons.
    pub fn no_buttons(mut self) -> Self {
        self.buttons.clear();
        self
    }

    /// Set only OK button.
    pub fn ok_only(mut self) -> Self {
        self.buttons = vec![("OK".to_string(), ContainerAction::Close)];
        self
    }

    /// Set OK and Cancel buttons.
    pub fn ok_cancel(mut self) -> Self {
        self.buttons = vec![
            ("Cancel".to_string(), ContainerAction::Close),
            ("OK".to_string(), ContainerAction::Submit),
        ];
        self
    }

    /// Set Yes and No buttons.
    pub fn yes_no(mut self) -> Self {
        self.buttons = vec![
            ("No".to_string(), ContainerAction::Close),
            ("Yes".to_string(), ContainerAction::Submit),
        ];
        self
    }
}

/// Generic popup dialog container.
///
/// Manages rendering, focus, and event handling for a popup dialog.
pub struct PopupDialog<'a, T, F>
where
    F: FnMut(&mut Frame, Rect, &mut T),
{
    config: &'a DialogConfig,
    state: &'a mut DialogState<T>,
    content_renderer: F,
    /// Screen size seen by the last `render` call on this instance.
    last_screen: Option<Rect>,
}

impl<'a, T, F> PopupDialog<'a, T, F>
where
    F: FnMut(&mut Frame, Rect, &mut T),
{
    /// Create a new popup dialog.
    ///
    /// # Arguments
    ///
    /// * `config` - Dialog configuration
    /// * `state` - Dialog state
    /// * `content_renderer` - Closure to render dialog content
    pub fn new(
        config: &'a DialogConfig,
        state: &'a mut DialogState<T>,
        content_renderer: F,
    ) -> Self {
        Self {
            config,
            state,
            content_renderer,
            last_screen: None,
        }
    }

    /// Calculate dialog area centered on screen.
    pub fn calculate_area(&self, screen: Rect) -> Rect {
        let percent_of = |total: u16, percent: u16| -> u16 {
            (total as u32 * percent as u32 / 100).min(u16::MAX as u32) as u16
        };
        let width = percent_of(screen.width, self.config.width_percent)
            .max(self.config.min_width)
            .min(self.config.max_width)
            .min(screen.width.saturating_sub(4));

        let height = percent_of(screen.height, self.config.height_percent)
            .max(self.config.min_height)
            .min(self.config.max_height)
            .min(screen.height.saturating_sub(4));

        let x = screen.x + (screen.width.saturating_sub(width)) / 2;
        let y = screen.y + (screen.height.saturating_sub(height)) / 2;

        Rect::new(x, y, width, height)
    }

    /// Render the popup.
    pub fn render(&mut self, frame: &mut Frame) {
        if !self.state.visible {
            return;
        }

        let screen = frame.area();
        self.last_screen = Some(screen);
        let area = self.calculate_area(screen);

        // Clear click regions before rendering
        self.state.click_regions.clear();

        // Clear area behind popup
        frame.render_widget(Clear, area);

        // Render border and title
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(self.config.focused_border_color))
            .title(format!(" {} ", self.config.title))
            .title_alignment(Alignment::Center);

        let inner = block.inner(area);
        frame.render_widget(block, area);

        // Split inner area for content and buttons
        let button_height = if self.config.buttons.is_empty() { 0 } else { 2 };
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(button_height)])
            .split(inner);

        // Render content
        (self.content_renderer)(frame, chunks[0], &mut self.state.children);

        // Render buttons
        if !self.config.buttons.is_empty() {
            self.render_buttons(frame, chunks[1]);
        }
    }

    fn render_buttons(&mut self, frame: &mut Frame, area: Rect) {
        let button_count = self.config.buttons.len();
        if button_count == 0 {
            return;
        }

        let total_button_width: u16 = self
            .config
            .buttons
            .iter()
            .map(|(label, _)| Self::button_width(label))
            .fold(0u16, |acc, w| acc.saturating_add(w))
            .saturating_add((button_count as u16).saturating_sub(1).saturating_mul(2));

        let start_x = area.x + (area.width.saturating_sub(total_button_width)) / 2;
        let mut x = start_x;

        for (idx, (label, _action)) in self.config.buttons.iter().enumerate() {
            let is_focused = self.state.is_button_focused(idx);
            let btn_width = Self::button_width(label);
            // Clip buttons to the available area
            let right = area.x.saturating_add(area.width);
            if x >= right {
                break;
            }
            let btn_area = Rect::new(x, area.y, btn_width.min(right - x), 1);

            let style = if is_focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White).bg(Color::DarkGray)
            };

            let button_text = format!(" {} ", label);
            let paragraph = Paragraph::new(Span::styled(button_text, style));
            frame.render_widget(paragraph, btn_area);

            // Register click region
            self.state
                .click_regions
                .register(btn_area, DialogFocusTarget::Button(idx));

            x = x.saturating_add(btn_width).saturating_add(2);
        }
    }

    /// Width of a rendered button: the label plus one space of padding on
    /// each side (matches the `" {label} "` text drawn by `render_buttons`).
    fn button_width(label: &str) -> u16 {
        use unicode_width::UnicodeWidthStr;
        (label.width() as u16).saturating_add(2)
    }

    /// Handle keyboard event.
    pub fn handle_key(&mut self, key: KeyEvent) -> EventResult {
        if !self.state.visible {
            return EventResult::NotHandled;
        }

        match key.code {
            KeyCode::Esc if self.config.close_on_escape => {
                self.state.hide();
                EventResult::Action(ContainerAction::Close)
            }
            KeyCode::Tab if !key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.state.focus.next();
                EventResult::Consumed
            }
            KeyCode::BackTab => {
                self.state.focus.prev();
                EventResult::Consumed
            }
            KeyCode::Tab if key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.state.focus.prev();
                EventResult::Consumed
            }
            KeyCode::Enter => {
                if let Some(DialogFocusTarget::Button(idx)) = self.state.focus.current()
                    && let Some((_, action)) = self.config.buttons.get(*idx)
                {
                    let action = action.clone();
                    if action.is_close() {
                        self.state.hide();
                    }
                    return EventResult::Action(action);
                }
                EventResult::NotHandled
            }
            _ => EventResult::NotHandled,
        }
    }

    /// Handle mouse event.
    ///
    /// This method does not know the real screen size. It uses the screen
    /// seen by the last [`render`](Self::render) call on this same
    /// `PopupDialog` instance, falling back to an 80x24 screen otherwise, so
    /// hit-testing is wrong whenever the dialog is constructed anew for
    /// event handling (the usual pattern).
    #[deprecated(
        since = "0.5.4",
        note = "assumes an 80x24 screen unless rendered by the same instance; use `handle_mouse_with_screen` instead"
    )]
    pub fn handle_mouse(&mut self, mouse: MouseEvent) -> EventResult {
        let screen = self.last_screen.unwrap_or(Rect::new(0, 0, 80, 24));
        self.handle_mouse_with_screen(mouse, screen)
    }

    /// Handle mouse event with screen dimensions.
    pub fn handle_mouse_with_screen(&mut self, mouse: MouseEvent, screen: Rect) -> EventResult {
        if !self.state.visible {
            return EventResult::NotHandled;
        }

        let area = self.calculate_area(screen);

        if let MouseEventKind::Down(MouseButton::Left) = mouse.kind {
            let col = mouse.column;
            let row = mouse.row;

            // Check if click is outside dialog
            if self.config.close_on_outside_click
                && (col < area.x
                    || col >= area.x + area.width
                    || row < area.y
                    || row >= area.y + area.height)
            {
                self.state.hide();
                return EventResult::Action(ContainerAction::Close);
            }

            // Check click regions (same as handle_mouse)
            if let Some(target) = self.state.click_regions.handle_click(col, row) {
                match target {
                    DialogFocusTarget::Button(idx) => {
                        if let Some((_, action)) = self.config.buttons.get(*idx) {
                            let action = action.clone();
                            if action.is_close() {
                                self.state.hide();
                            }
                            return EventResult::Action(action);
                        }
                    }
                    DialogFocusTarget::Child(idx) => {
                        self.state.focus.set(DialogFocusTarget::Child(*idx));
                        return EventResult::Consumed;
                    }
                    DialogFocusTarget::Close => {
                        self.state.hide();
                        return EventResult::Action(ContainerAction::Close);
                    }
                }
            }
        }

        EventResult::NotHandled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialog_state_default() {
        let state: DialogState<()> = DialogState::default();
        assert!(!state.visible);
        assert!(state.focus.is_empty());
    }

    #[test]
    fn test_dialog_state_visibility() {
        let mut state: DialogState<()> = DialogState::new(());

        assert!(!state.is_visible());

        state.show();
        assert!(state.is_visible());

        state.hide();
        assert!(!state.is_visible());

        state.toggle();
        assert!(state.is_visible());

        state.toggle();
        assert!(!state.is_visible());
    }

    #[test]
    fn test_dialog_state_focus_registration() {
        let mut state: DialogState<()> = DialogState::new(());

        state.register_child(0);
        state.register_child(1);
        state.register_button(0);
        state.register_button(1);

        assert!(state.is_child_focused(0)); // First registered is focused

        state.focus.next();
        assert!(state.is_child_focused(1));

        state.focus.next();
        assert!(state.is_button_focused(0));
    }

    #[test]
    fn test_dialog_config_default() {
        let config = DialogConfig::default();
        assert_eq!(config.width_percent, 60);
        assert_eq!(config.height_percent, 50);
        assert!(config.close_on_escape);
        assert!(config.close_on_outside_click);
        assert_eq!(config.buttons.len(), 2);
    }

    #[test]
    fn test_dialog_config_builder() {
        let config = DialogConfig::new("Test Dialog")
            .width_percent(80)
            .height_percent(60)
            .close_on_escape(false)
            .close_on_outside_click(false);

        assert_eq!(config.title, "Test Dialog");
        assert_eq!(config.width_percent, 80);
        assert_eq!(config.height_percent, 60);
        assert!(!config.close_on_escape);
        assert!(!config.close_on_outside_click);
    }

    #[test]
    fn test_dialog_config_buttons() {
        let config = DialogConfig::new("Test").ok_only();
        assert_eq!(config.buttons.len(), 1);
        assert_eq!(config.buttons[0].0, "OK");

        let config = DialogConfig::new("Test").ok_cancel();
        assert_eq!(config.buttons.len(), 2);

        let config = DialogConfig::new("Test").yes_no();
        assert_eq!(config.buttons.len(), 2);
        assert_eq!(config.buttons[0].0, "No");
        assert_eq!(config.buttons[1].0, "Yes");

        let config = DialogConfig::new("Test").no_buttons();
        assert!(config.buttons.is_empty());
    }

    #[test]
    fn test_dialog_config_custom_buttons() {
        let config = DialogConfig::new("Test")
            .no_buttons()
            .add_button("Apply", ContainerAction::custom("apply"))
            .add_button("Close", ContainerAction::Close);

        assert_eq!(config.buttons.len(), 2);
        assert_eq!(config.buttons[0].0, "Apply");
        assert_eq!(config.buttons[1].1, ContainerAction::Close);
    }

    #[test]
    fn test_calculate_area() {
        let config = DialogConfig::new("Test")
            .width_percent(50)
            .height_percent(50);
        let mut state: DialogState<()> = DialogState::new(());

        let dialog = PopupDialog::new(&config, &mut state, |_, _, _| {});

        let screen = Rect::new(0, 0, 100, 50);
        let area = dialog.calculate_area(screen);

        assert_eq!(area.width, 50); // 50% of 100
        assert_eq!(area.height, 25); // 50% of 50
        assert_eq!(area.x, 25); // Centered: (100 - 50) / 2
        assert_eq!(area.y, 12); // Centered: (50 - 25) / 2
    }

    #[test]
    fn test_calculate_area_constrained() {
        let config = DialogConfig::new("Test")
            .width_percent(100)
            .height_percent(100)
            .max_size(60, 30);
        let mut state: DialogState<()> = DialogState::new(());

        let dialog = PopupDialog::new(&config, &mut state, |_, _, _| {});

        let screen = Rect::new(0, 0, 100, 50);
        let area = dialog.calculate_area(screen);

        // Should be constrained to max size
        assert_eq!(area.width, 60);
        assert_eq!(area.height, 30);
    }

    #[test]
    fn test_dialog_focus_target_equality() {
        assert_eq!(DialogFocusTarget::Child(0), DialogFocusTarget::Child(0));
        assert_ne!(DialogFocusTarget::Child(0), DialogFocusTarget::Child(1));
        assert_ne!(DialogFocusTarget::Child(0), DialogFocusTarget::Button(0));
        assert_eq!(DialogFocusTarget::Close, DialogFocusTarget::Close);
    }

    fn left_click(col: u16, row: u16) -> MouseEvent {
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: col,
            row,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    #[allow(deprecated)]
    fn test_handle_mouse_uses_rendered_screen() {
        use ratatui::{Terminal, backend::TestBackend};
        let cfg = DialogConfig::new("t");
        let mut state: DialogState<()> = DialogState::new(());
        state.show();
        let mut term = Terminal::new(TestBackend::new(200, 60)).unwrap();
        let mut dlg = PopupDialog::new(&cfg, &mut state, |_, _, _| {});
        term.draw(|f| dlg.render(f)).unwrap();
        let area = dlg.calculate_area(Rect::new(0, 0, 200, 60));
        // click in the middle of the visible dialog must not close it
        let r = dlg.handle_mouse(left_click(
            area.x + area.width / 2,
            area.y + area.height / 2,
        ));
        assert_ne!(r, EventResult::Action(ContainerAction::Close));
    }

    #[test]
    fn test_handle_mouse_with_screen_inside_and_outside() {
        let cfg = DialogConfig::new("t");
        let mut state: DialogState<()> = DialogState::new(());
        state.show();
        let screen = Rect::new(0, 0, 200, 60);
        let mut dlg = PopupDialog::new(&cfg, &mut state, |_, _, _| {});
        let area = dlg.calculate_area(screen);
        let r = dlg.handle_mouse_with_screen(
            left_click(area.x + area.width / 2, area.y + area.height / 2),
            screen,
        );
        assert_ne!(r, EventResult::Action(ContainerAction::Close));
        let r = dlg.handle_mouse_with_screen(left_click(0, 0), screen);
        assert_eq!(r, EventResult::Action(ContainerAction::Close));
    }

    #[test]
    fn test_button_regions_match_drawn_width() {
        use ratatui::{Terminal, backend::TestBackend};
        let cfg = DialogConfig::new("t").ok_cancel();
        let mut state: DialogState<()> = DialogState::new(());
        state.show();
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let mut dlg = PopupDialog::new(&cfg, &mut state, |_, _, _| {});
        term.draw(|f| dlg.render(f)).unwrap();
        for (region, (label, _)) in state.click_regions.regions().iter().zip(&cfg.buttons) {
            assert_eq!(region.area.width as usize, label.len() + 2);
        }
    }
}

#[cfg(feature = "tui-pantry")]
pub mod ingredient {
    use super::{DialogConfig, DialogState, PopupDialog};
    use crate::events::is_left_click;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};
    use ratatui::layout::{Position, Rect};
    use ratatui::style::{Color, Style};
    use ratatui::widgets::Paragraph;
    use std::cell::RefCell;
    use tui_pantry::{Ingredient, PropInfo};

    fn render_via_frame(area: Rect, buf: &mut Buffer, draw: impl FnOnce(&mut ratatui::Frame)) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let backend = ratatui::backend::TestBackend::new(area.width, area.height);
        let mut terminal = ratatui::Terminal::new(backend).expect("test backend");
        terminal.draw(|frame| draw(frame)).expect("draw");
        let src = terminal.backend().buffer();
        for y in 0..area.height {
            for x in 0..area.width {
                buf[(area.x + x, area.y + y)] = src[(x, y)].clone();
            }
        }
    }

    pub struct PopupDialogIngredient {
        config: DialogConfig,
        state: RefCell<DialogState<String>>,
        area: RefCell<Rect>,
    }

    impl PopupDialogIngredient {
        pub fn new() -> Self {
            let config = DialogConfig::new("Welcome")
                .width_percent(60)
                .height_percent(50)
                .ok_only();
            let mut state = DialogState::new(
                "PopupDialog centers a bordered modal on screen.\n\nTab cycles focus, Enter activates the focused button, Esc closes."
                    .to_string(),
            );
            state.show();
            state.register_button(0);
            Self {
                config,
                state: RefCell::new(state),
                area: RefCell::new(Rect::new(0, 0, 0, 0)),
            }
        }
    }

    impl Default for PopupDialogIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for PopupDialogIngredient {
        fn group(&self) -> &str {
            "Interactive"
        }

        fn name(&self) -> &str {
            "PopupDialog - Popup Dialog"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::container"
        }

        fn description(&self) -> &str {
            "Centered modal popup dialog with title, content area and footer buttons"
        }

        fn props(&self) -> &[PropInfo] {
            &[
                PropInfo {
                    name: "title",
                    ty: "&str",
                    description: "Dialog title centered on the top border",
                },
                PropInfo {
                    name: "width_percent",
                    ty: "u16",
                    description: "Dialog width as a percentage of the screen (0-100)",
                },
                PropInfo {
                    name: "buttons",
                    ty: "Vec<(String, ContainerAction)>",
                    description: "Footer buttons with their actions; this sample shows OK only",
                },
            ]
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            *self.area.borrow_mut() = area;
            let config = &self.config;
            let mut state = self.state.borrow_mut();
            render_via_frame(area, buf, |frame| {
                let mut dialog = PopupDialog::new(config, &mut *state, |frame, content_area, content| {
                    frame.render_widget(
                        Paragraph::new(content.as_str()).style(Style::default().fg(Color::Gray)),
                        content_area,
                    );
                });
                dialog.render(frame);
            });
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            let key = KeyEvent::new(code, KeyModifiers::NONE);
            let mut state = self.state.borrow_mut();
            let mut dialog = PopupDialog::new(&self.config, &mut *state, |_, _, _| {});
            dialog.handle_key(key).is_consumed()
        }

        fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
            if !is_left_click(&event) {
                return false;
            }
            let pos = Position::new(event.column, event.row);
            if !area.contains(pos) {
                return false;
            }
            let screen = {
                let stored = self.area.borrow();
                if stored.width == 0 || stored.height == 0 {
                    area
                } else {
                    *stored
                }
            };
            // Click regions were registered in frame coordinates relative to the
            // render area, so translate the absolute mouse position into that space.
            let local = MouseEvent {
                kind: event.kind,
                column: event.column.saturating_sub(screen.x),
                row: event.row.saturating_sub(screen.y),
                modifiers: event.modifiers,
            };
            let frame_screen = Rect::new(0, 0, screen.width, screen.height);
            let mut state = self.state.borrow_mut();
            let mut dialog = PopupDialog::new(&self.config, &mut *state, |_, _, _| {});
            dialog
                .handle_mouse_with_screen(local, frame_screen)
                .is_consumed()
        }
    }

    pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
        vec![Box::new(PopupDialogIngredient::new())]
    }

    #[cfg(all(test, feature = "tui-pantry"))]
    mod tests {
        use super::*;
        use ratatui::crossterm::event::{MouseButton, MouseEventKind};

        fn left_click(col: u16, row: u16) -> MouseEvent {
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: col,
                row,
                modifiers: KeyModifiers::NONE,
            }
        }

        #[test]
        fn ingredients_should_return_one_popup_dialog_sample_when_called() {
            let samples = ingredients();
            assert_eq!(samples.len(), 1);
            assert_eq!(
                samples[0].source(),
                "ratatui_interact::components::container"
            );
            assert_eq!(samples[0].group(), "Interactive");
            assert!(samples[0].interactive());
        }

        #[test]
        fn render_should_draw_border_title_and_ok_button_when_area_is_rendered() {
            let sample = PopupDialogIngredient::new();
            let area = Rect::new(0, 0, 40, 12);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            // 60% of 40 -> 24, raised to min_width 40, clamped to 40 - 4 = 36 wide;
            // 50% of 12 -> 6, raised to min_height 10, clamped to 12 - 4 = 8 tall;
            // centered at (2, 2).
            assert_eq!(buf[(2, 2)].symbol(), "┌");
            // Title " Welcome " centered between the borders on the top row.
            assert_eq!(buf[(16, 2)].symbol(), "W");
            // Content paragraph starts at the inner top-left corner.
            assert_eq!(buf[(3, 3)].symbol(), "P");
            // OK button rendered in the footer row, centered.
            assert_eq!(buf[(18, 7)].symbol(), "O");
            assert_eq!(buf[(19, 7)].symbol(), "K");
        }

        #[test]
        fn handle_mouse_should_close_dialog_when_ok_button_left_clicked() {
            let mut sample = PopupDialogIngredient::new();
            let area = Rect::new(0, 0, 40, 12);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            assert!(sample.state.borrow().is_visible());
            assert!(sample.handle_mouse(left_click(18, 7), area));
            assert!(!sample.state.borrow().is_visible());
            // Once hidden, further input is no longer consumed.
            assert!(!sample.handle_mouse(left_click(18, 7), area));
        }
    }
}
