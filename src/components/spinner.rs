//! Spinner widget for loading/processing indicators
//!
//! An animated spinner with multiple styles and optional label support.
//!
//! # Example
//!
//! ```rust
//! use ratatui_interact::components::{Spinner, SpinnerState, SpinnerStyle, SpinnerFrames};
//! use ratatui::layout::Rect;
//! use ratatui::buffer::Buffer;
//! use ratatui::widgets::Widget;
//!
//! // Create state and advance each frame
//! let mut state = SpinnerState::new();
//!
//! // Simple spinner
//! let spinner = Spinner::new(&state);
//!
//! // With label
//! let spinner = Spinner::new(&state)
//!     .label("Loading...");
//!
//! // Different spinner styles
//! let spinner = Spinner::new(&state)
//!     .frames(SpinnerFrames::Braille)
//!     .label("Processing");
//!
//! // In your event loop, advance the animation
//! state.tick();
//! ```

use std::time::{Duration, Instant};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};
use unicode_width::UnicodeWidthStr;

/// Predefined spinner frame sets
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpinnerFrames {
    /// Classic dots: ⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏
    #[default]
    Dots,
    /// Braille pattern: ⣾ ⣽ ⣻ ⢿ ⡿ ⣟ ⣯ ⣷
    Braille,
    /// Line spinner: | / - \
    Line,
    /// Circle: ◐ ◓ ◑ ◒
    Circle,
    /// Box: ▖ ▘ ▝ ▗
    Box,
    /// Arrow: ← ↖ ↑ ↗ → ↘ ↓ ↙
    Arrow,
    /// Bounce: ⠁ ⠂ ⠄ ⠂
    Bounce,
    /// Grow: ▁ ▃ ▄ ▅ ▆ ▇ █ ▇ ▆ ▅ ▄ ▃
    Grow,
    /// Clock: 🕐 🕑 🕒 🕓 🕔 🕕 🕖 🕗 🕘 🕙 🕚 🕛
    Clock,
    /// Moon: 🌑 🌒 🌓 🌔 🌕 🌖 🌗 🌘
    Moon,
    /// Simple ASCII: . o O @ *
    Ascii,
    /// Toggle: ⊶ ⊷
    Toggle,
}

impl SpinnerFrames {
    /// Get the frames for this spinner style
    pub fn frames(&self) -> &'static [&'static str] {
        match self {
            SpinnerFrames::Dots => &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
            SpinnerFrames::Braille => &["⣾", "⣽", "⣻", "⢿", "⡿", "⣟", "⣯", "⣷"],
            SpinnerFrames::Line => &["|", "/", "-", "\\"],
            SpinnerFrames::Circle => &["◐", "◓", "◑", "◒"],
            SpinnerFrames::Box => &["▖", "▘", "▝", "▗"],
            SpinnerFrames::Arrow => &["←", "↖", "↑", "↗", "→", "↘", "↓", "↙"],
            SpinnerFrames::Bounce => &["⠁", "⠂", "⠄", "⠂"],
            SpinnerFrames::Grow => &["▁", "▃", "▄", "▅", "▆", "▇", "█", "▇", "▆", "▅", "▄", "▃"],
            SpinnerFrames::Clock => &[
                "🕐", "🕑", "🕒", "🕓", "🕔", "🕕", "🕖", "🕗", "🕘", "🕙", "🕚", "🕛",
            ],
            SpinnerFrames::Moon => &["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"],
            SpinnerFrames::Ascii => &[".", "o", "O", "@", "*"],
            SpinnerFrames::Toggle => &["⊶", "⊷"],
        }
    }

    /// Get the recommended interval for this spinner style (in milliseconds)
    pub fn interval_ms(&self) -> u64 {
        match self {
            SpinnerFrames::Dots => 80,
            SpinnerFrames::Braille => 80,
            SpinnerFrames::Line => 100,
            SpinnerFrames::Circle => 100,
            SpinnerFrames::Box => 100,
            SpinnerFrames::Arrow => 100,
            SpinnerFrames::Bounce => 120,
            SpinnerFrames::Grow => 80,
            SpinnerFrames::Clock => 100,
            SpinnerFrames::Moon => 150,
            SpinnerFrames::Ascii => 150,
            SpinnerFrames::Toggle => 200,
        }
    }
}

/// State for the spinner animation
#[derive(Debug, Clone)]
pub struct SpinnerState {
    /// Current frame index
    pub frame: usize,
    /// Last tick time
    last_tick: Option<Instant>,
    /// Frame interval
    interval: Duration,
    /// Whether the spinner is active
    pub active: bool,
}

impl Default for SpinnerState {
    fn default() -> Self {
        Self::new()
    }
}

impl SpinnerState {
    /// Create a new spinner state
    pub fn new() -> Self {
        Self {
            frame: 0,
            last_tick: None,
            interval: Duration::from_millis(80),
            active: true,
        }
    }

    /// Create a new spinner state with a specific interval
    pub fn with_interval(interval_ms: u64) -> Self {
        Self {
            frame: 0,
            last_tick: None,
            interval: Duration::from_millis(interval_ms),
            active: true,
        }
    }

    /// Create a new spinner state configured for specific frames
    pub fn for_frames(frames: SpinnerFrames) -> Self {
        Self::with_interval(frames.interval_ms())
    }

    /// Set the frame interval
    pub fn set_interval(&mut self, interval_ms: u64) {
        self.interval = Duration::from_millis(interval_ms);
    }

    /// Advance to the next frame if enough time has passed
    ///
    /// The frame counter is not bounded by a frame count here; rendering takes it
    /// modulo the number of frames of the configured [`SpinnerFrames`], so this
    /// works for any frame set. Use [`tick_with_frames`](Self::tick_with_frames)
    /// if you need `frame` to stay within a specific range.
    ///
    /// Returns true if the frame changed
    pub fn tick(&mut self) -> bool {
        if !self.active || !self.interval_elapsed() {
            return false;
        }
        self.frame = self.frame.wrapping_add(1);
        true
    }

    /// Advance to the next frame with a specific frame count
    ///
    /// Returns true if the frame changed
    pub fn tick_with_frames(&mut self, frame_count: usize) -> bool {
        if !self.active || frame_count == 0 || !self.interval_elapsed() {
            return false;
        }
        self.frame = (self.frame % frame_count + 1) % frame_count;
        true
    }

    /// Check whether the frame interval has elapsed, recording the tick time if so.
    ///
    /// The first call only starts the clock and returns false.
    fn interval_elapsed(&mut self) -> bool {
        let now = Instant::now();

        match self.last_tick {
            Some(last) if now.duration_since(last) >= self.interval => {
                self.last_tick = Some(now);
                true
            }
            None => {
                self.last_tick = Some(now);
                false
            }
            _ => false,
        }
    }

    /// Force advance to the next frame
    pub fn next_frame(&mut self, frame_count: usize) {
        if frame_count > 0 {
            self.frame = (self.frame + 1) % frame_count;
        }
    }

    /// Reset to the first frame
    pub fn reset(&mut self) {
        self.frame = 0;
        self.last_tick = None;
    }

    /// Start the spinner
    pub fn start(&mut self) {
        self.active = true;
    }

    /// Stop the spinner
    pub fn stop(&mut self) {
        self.active = false;
    }

    /// Check if the spinner is active
    pub fn is_active(&self) -> bool {
        self.active
    }
}

/// Label position relative to the spinner
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelPosition {
    /// Label appears before (left of) the spinner
    Before,
    /// Label appears after (right of) the spinner
    #[default]
    After,
}

/// Style configuration for spinners
#[derive(Debug, Clone)]
pub struct SpinnerStyle {
    /// Spinner frames to use
    pub frames: SpinnerFrames,
    /// Style for the spinner character
    pub spinner_style: Style,
    /// Style for the label text
    pub label_style: Style,
    /// Position of the label
    pub label_position: LabelPosition,
    /// Separator between spinner and label
    pub separator: &'static str,
}

impl Default for SpinnerStyle {
    fn default() -> Self {
        Self {
            frames: SpinnerFrames::Dots,
            spinner_style: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            label_style: Style::default().fg(Color::White),
            label_position: LabelPosition::After,
            separator: " ",
        }
    }
}

impl From<&crate::theme::Theme> for SpinnerStyle {
    fn from(theme: &crate::theme::Theme) -> Self {
        let p = &theme.palette;
        Self {
            frames: SpinnerFrames::Dots,
            spinner_style: Style::default()
                .fg(p.secondary)
                .add_modifier(Modifier::BOLD),
            label_style: Style::default().fg(p.text),
            label_position: LabelPosition::After,
            separator: " ",
        }
    }
}

impl SpinnerStyle {
    /// Create a new spinner style with specific frames
    pub fn new(frames: SpinnerFrames) -> Self {
        Self {
            frames,
            ..Default::default()
        }
    }

    /// Set the spinner frames
    pub fn frames(mut self, frames: SpinnerFrames) -> Self {
        self.frames = frames;
        self
    }

    /// Set the spinner color
    pub fn color(mut self, color: Color) -> Self {
        self.spinner_style = self.spinner_style.fg(color);
        self
    }

    /// Set the label style
    pub fn label_style(mut self, style: Style) -> Self {
        self.label_style = style;
        self
    }

    /// Set the label position
    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// Set the separator between spinner and label
    pub fn separator(mut self, separator: &'static str) -> Self {
        self.separator = separator;
        self
    }

    /// Success style (green spinner)
    pub fn success() -> Self {
        Self {
            spinner_style: Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
            ..Default::default()
        }
    }

    /// Warning style (yellow spinner)
    pub fn warning() -> Self {
        Self {
            spinner_style: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            ..Default::default()
        }
    }

    /// Error style (red spinner)
    pub fn error() -> Self {
        Self {
            spinner_style: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ..Default::default()
        }
    }

    /// Info style (blue spinner)
    pub fn info() -> Self {
        Self {
            spinner_style: Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
            ..Default::default()
        }
    }

    /// Minimal style (dimmed)
    pub fn minimal() -> Self {
        Self {
            spinner_style: Style::default().fg(Color::DarkGray),
            label_style: Style::default().fg(Color::DarkGray),
            ..Default::default()
        }
    }
}

/// A spinner widget for loading/processing indicators
///
/// Displays an animated spinner character with an optional label.
#[derive(Debug, Clone)]
pub struct Spinner<'a> {
    /// Reference to the spinner state
    state: &'a SpinnerState,
    /// Optional label text
    label: Option<&'a str>,
    /// Style configuration
    style: SpinnerStyle,
}

impl<'a> Spinner<'a> {
    /// Create a new spinner with the given state
    pub fn new(state: &'a SpinnerState) -> Self {
        Self {
            state,
            label: None,
            style: SpinnerStyle::default(),
        }
    }

    /// Set the label text
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Set the spinner frames
    pub fn frames(mut self, frames: SpinnerFrames) -> Self {
        self.style.frames = frames;
        self
    }

    /// Set the style
    pub fn style(mut self, style: SpinnerStyle) -> Self {
        self.style = style;
        self
    }

    /// Apply a theme to derive the style
    pub fn theme(self, theme: &crate::theme::Theme) -> Self {
        self.style(SpinnerStyle::from(theme))
    }

    /// Set the spinner color
    pub fn color(mut self, color: Color) -> Self {
        self.style.spinner_style = self.style.spinner_style.fg(color);
        self
    }

    /// Set the label position
    pub fn label_position(mut self, position: LabelPosition) -> Self {
        self.style.label_position = position;
        self
    }

    /// Get the current frame character
    fn current_frame(&self) -> &'static str {
        let frames = self.style.frames.frames();
        let idx = self.state.frame % frames.len();
        frames[idx]
    }

    /// Calculate the display width of the spinner (including label)
    pub fn display_width(&self) -> usize {
        let frame_width = self.current_frame().width();
        match self.label {
            Some(label) => frame_width + self.style.separator.width() + label.width(),
            None => frame_width,
        }
    }
}

impl Widget for Spinner<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let frame = self.current_frame();
        let mut x = area.x;
        let y = area.y;

        match (self.label, self.style.label_position) {
            (Some(label), LabelPosition::Before) => {
                // Label first, then separator, then spinner
                let (end_x, _) =
                    buf.set_stringn(x, y, label, area.width as usize, self.style.label_style);
                x = end_x;

                let sep_width = self.style.separator.width() as u16;
                if x + sep_width <= area.x + area.width {
                    buf.set_string(x, y, self.style.separator, Style::default());
                    x += sep_width;
                }

                let frame_width = frame.width() as u16;
                if x + frame_width <= area.x + area.width {
                    buf.set_string(x, y, frame, self.style.spinner_style);
                }
            }
            (Some(label), LabelPosition::After) => {
                // Spinner first, then separator, then label
                let frame_width = frame.width() as u16;
                if x + frame_width <= area.x + area.width {
                    buf.set_string(x, y, frame, self.style.spinner_style);
                    x += frame_width;
                }

                let sep_width = self.style.separator.width() as u16;
                if x + sep_width <= area.x + area.width {
                    buf.set_string(x, y, self.style.separator, Style::default());
                    x += sep_width;
                }

                // Truncate the label to whatever room is left
                let remaining = (area.x + area.width).saturating_sub(x);
                if remaining > 0 {
                    buf.set_stringn(x, y, label, remaining as usize, self.style.label_style);
                }
            }
            (None, _) => {
                // Just the spinner
                buf.set_string(x, y, frame, self.style.spinner_style);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spinner_state_new() {
        let state = SpinnerState::new();
        assert_eq!(state.frame, 0);
        assert!(state.active);
    }

    #[test]
    fn test_spinner_state_for_frames() {
        let state = SpinnerState::for_frames(SpinnerFrames::Braille);
        assert_eq!(state.interval, Duration::from_millis(80));
    }

    #[test]
    fn test_spinner_state_next_frame() {
        let mut state = SpinnerState::new();
        assert_eq!(state.frame, 0);

        state.next_frame(5);
        assert_eq!(state.frame, 1);

        state.next_frame(5);
        assert_eq!(state.frame, 2);

        // Wrap around
        state.frame = 4;
        state.next_frame(5);
        assert_eq!(state.frame, 0);
    }

    #[test]
    fn test_spinner_state_reset() {
        let mut state = SpinnerState::new();
        state.frame = 5;
        state.reset();
        assert_eq!(state.frame, 0);
    }

    #[test]
    fn test_spinner_state_start_stop() {
        let mut state = SpinnerState::new();
        assert!(state.is_active());

        state.stop();
        assert!(!state.is_active());

        state.start();
        assert!(state.is_active());
    }

    #[test]
    fn test_spinner_frames() {
        assert_eq!(SpinnerFrames::Dots.frames().len(), 10);
        assert_eq!(SpinnerFrames::Braille.frames().len(), 8);
        assert_eq!(SpinnerFrames::Line.frames().len(), 4);
        assert_eq!(SpinnerFrames::Circle.frames().len(), 4);
        assert_eq!(SpinnerFrames::Arrow.frames().len(), 8);
        assert_eq!(SpinnerFrames::Clock.frames().len(), 12);
        assert_eq!(SpinnerFrames::Moon.frames().len(), 8);
    }

    #[test]
    fn test_spinner_frames_interval() {
        assert_eq!(SpinnerFrames::Dots.interval_ms(), 80);
        assert_eq!(SpinnerFrames::Line.interval_ms(), 100);
        assert_eq!(SpinnerFrames::Moon.interval_ms(), 150);
    }

    #[test]
    fn test_spinner_style_presets() {
        let success = SpinnerStyle::success();
        assert_eq!(success.spinner_style.fg, Some(Color::Green));

        let warning = SpinnerStyle::warning();
        assert_eq!(warning.spinner_style.fg, Some(Color::Yellow));

        let error = SpinnerStyle::error();
        assert_eq!(error.spinner_style.fg, Some(Color::Red));

        let info = SpinnerStyle::info();
        assert_eq!(info.spinner_style.fg, Some(Color::Blue));
    }

    #[test]
    fn test_spinner_display_width() {
        let state = SpinnerState::new();

        let spinner = Spinner::new(&state);
        assert!(spinner.display_width() > 0);

        let spinner_with_label = Spinner::new(&state).label("Loading");
        assert!(spinner_with_label.display_width() > spinner.display_width());
    }

    #[test]
    fn test_spinner_current_frame() {
        let mut state = SpinnerState::new();
        let spinner = Spinner::new(&state).frames(SpinnerFrames::Line);

        // Frame 0 should be "|"
        assert_eq!(spinner.current_frame(), "|");

        state.frame = 1;
        let spinner = Spinner::new(&state).frames(SpinnerFrames::Line);
        assert_eq!(spinner.current_frame(), "/");

        state.frame = 2;
        let spinner = Spinner::new(&state).frames(SpinnerFrames::Line);
        assert_eq!(spinner.current_frame(), "-");

        state.frame = 3;
        let spinner = Spinner::new(&state).frames(SpinnerFrames::Line);
        assert_eq!(spinner.current_frame(), "\\");
    }

    #[test]
    fn test_spinner_render() {
        let state = SpinnerState::new();
        let spinner = Spinner::new(&state).label("Loading...");

        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
        spinner.render(Rect::new(0, 0, 20, 1), &mut buf);
        // Just verify it doesn't panic
    }

    #[test]
    fn test_spinner_render_label_before() {
        let state = SpinnerState::new();
        let spinner = Spinner::new(&state)
            .label("Status:")
            .label_position(LabelPosition::Before);

        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
        spinner.render(Rect::new(0, 0, 20, 1), &mut buf);
        // Just verify it doesn't panic
    }

    #[test]
    fn test_spinner_render_empty_area() {
        let state = SpinnerState::new();
        let spinner = Spinner::new(&state);

        let mut buf = Buffer::empty(Rect::new(0, 0, 0, 0));
        spinner.render(Rect::new(0, 0, 0, 0), &mut buf);
        // Should not panic on empty area
    }

    #[test]
    fn test_tick_reaches_all_clock_frames() {
        let mut state = SpinnerState::with_interval(0);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..100 {
            state.tick();
            seen.insert(state.frame % SpinnerFrames::Clock.frames().len());
        }
        assert_eq!(seen.len(), 12, "frames seen: {seen:?}");
    }

    #[test]
    fn test_tick_with_frames_stays_in_range() {
        let mut state = SpinnerState::with_interval(0);
        state.frame = 25;
        state.tick_with_frames(4); // starts the clock
        state.tick_with_frames(4);
        assert!(state.frame < 4);
    }

    #[test]
    fn test_label_wider_than_area_is_truncated() {
        let state = SpinnerState::new();
        let mut buf = Buffer::empty(Rect::new(0, 0, 8, 1));
        Spinner::new(&state)
            .label("Loading files")
            .render(buf.area, &mut buf);
        let row: String = (0..8).map(|x| buf[(x, 0)].symbol().to_string()).collect();
        assert!(row.contains("Lo"), "label not drawn at all: {row:?}");

        let mut buf = Buffer::empty(Rect::new(0, 0, 8, 1));
        Spinner::new(&state)
            .label("Loading files")
            .label_position(LabelPosition::Before)
            .render(buf.area, &mut buf);
        let row: String = (0..8).map(|x| buf[(x, 0)].symbol().to_string()).collect();
        assert_eq!(row, "Loading ");
    }
}

#[cfg(feature = "tui-pantry")]
pub mod ingredient {
    use super::{Spinner, SpinnerFrames, SpinnerState, SpinnerStyle};
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::widgets::Widget;
    use std::cell::RefCell;
    use tui_pantry::{Ingredient, PropInfo};

    pub struct SpinnerIngredient {
        label: &'static str,
        state: RefCell<SpinnerState>,
        style: SpinnerStyle,
        pub props: [PropInfo; 3],
    }

    impl SpinnerIngredient {
        pub fn new() -> Self {
            Self {
                label: "Loading...",
                state: RefCell::new(SpinnerState::new()),
                style: SpinnerStyle::new(SpinnerFrames::Dots),
                props: props(),
            }
        }
    }

    impl Default for SpinnerIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for SpinnerIngredient {
        fn group(&self) -> &str {
            "Display"
        }

        fn name(&self) -> &str {
            "Spinner"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::spinner"
        }

        fn description(&self) -> &str {
            "Animated spinner with braille dot frames and an optional label"
        }

        fn props(&self) -> &[PropInfo] {
            &self.props
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let frame_count = self.style.frames.frames().len();
            self.state.borrow_mut().tick_with_frames(frame_count);
            let state = self.state.borrow();
            Spinner::new(&state)
                .label(self.label)
                .frames(self.style.frames)
                .style(self.style.clone())
                .render(area, buf);
        }

        fn animated(&self) -> bool {
            true
        }
    }

    fn props() -> [PropInfo; 3] {
        [
            PropInfo {
                name: "label",
                ty: "&str",
                description: "Optional label text shown next to the spinner",
            },
            PropInfo {
                name: "frames",
                ty: "SpinnerFrames",
                description: "Spinner frame set (Dots, Braille, Line, ...)",
            },
            PropInfo {
                name: "style",
                ty: "SpinnerStyle",
                description: "Spinner and label colors, label position and separator",
            },
        ]
    }

    pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
        vec![Box::new(SpinnerIngredient::new())]
    }

    #[cfg(all(test, feature = "tui-pantry"))]
    mod tests {
        use super::*;

        #[test]
        fn ingredients_should_return_one_sample_when_called() {
            let samples = ingredients();
            assert_eq!(samples.len(), 1);
            assert_eq!(
                samples[0].source(),
                "ratatui_interact::components::spinner"
            );
        }

        #[test]
        fn animated_should_be_true_when_ingredient_is_spinner() {
            let sample = SpinnerIngredient::new();
            assert!(sample.animated());
        }

        #[test]
        fn render_should_draw_first_frame_and_label_when_area_fits() {
            let sample = SpinnerIngredient::new();
            let area = Rect::new(0, 0, 20, 1);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            assert_eq!(buf[(0, 0)].symbol(), "⠋");
            let row: String = (0..area.width)
                .map(|x| buf[(x, 0)].symbol().to_string())
                .collect();
            assert!(row.contains("Loading..."));
        }

        #[test]
        fn render_should_advance_frame_when_interval_elapsed() {
            let sample = SpinnerIngredient::new();
            sample.state.borrow_mut().set_interval(0);
            let area = Rect::new(0, 0, 20, 1);
            let mut buf = Buffer::empty(area);
            // First render initializes the tick clock without advancing
            sample.render(area, &mut buf);
            assert_eq!(sample.state.borrow().frame, 0);
            // Second render with a zero interval advances the frame
            sample.render(area, &mut buf);
            assert!(sample.state.borrow().frame > 0);
        }
    }
}
