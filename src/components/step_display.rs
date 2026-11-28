//! Step display widget
//!
//! A multi-step progress display with expandable sub-steps and output areas.
//!
//! # Example
//!
//! ```rust
//! use ratatui_interact::components::{StepDisplay, StepDisplayState, Step, StepStatus};
//!
//! // Create steps
//! let steps = vec![
//!     Step::new("Build project")
//!         .with_sub_steps(vec!["Compile", "Link", "Package"]),
//!     Step::new("Run tests"),
//!     Step::new("Deploy"),
//! ];
//!
//! // Create state
//! let mut state = StepDisplayState::new(steps);
//!
//! // Update step status
//! state.start_step(0);
//! state.complete_step(0);
//! state.start_step(1);
//! ```

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::utils::display::{pad_to_width, truncate_to_width};

/// Status of a step or sub-step
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepStatus {
    /// Not yet started
    #[default]
    Pending,
    /// Currently running
    Running,
    /// Successfully completed
    Completed,
    /// Failed with error
    Failed,
    /// Skipped
    Skipped,
}

impl StepStatus {
    /// Get the icon for this status
    pub fn icon(&self) -> &'static str {
        match self {
            StepStatus::Pending => "[ ]",
            StepStatus::Running => "[▶]",
            StepStatus::Completed => "[✓]",
            StepStatus::Failed => "[✗]",
            StepStatus::Skipped => "[↷]",
        }
    }

    /// Get the color for this status
    pub fn color(&self) -> Color {
        match self {
            StepStatus::Pending => Color::DarkGray,
            StepStatus::Running => Color::Yellow,
            StepStatus::Completed => Color::Green,
            StepStatus::Failed => Color::Red,
            StepStatus::Skipped => Color::DarkGray,
        }
    }

    /// Get the sub-step icon
    pub fn sub_icon(&self) -> &'static str {
        match self {
            StepStatus::Pending => "○",
            StepStatus::Running => "◐",
            StepStatus::Completed => "●",
            StepStatus::Failed => "✗",
            StepStatus::Skipped => "◌",
        }
    }
}

/// A sub-step within a step
#[derive(Debug, Clone)]
pub struct SubStep {
    /// Name of the sub-step
    pub name: String,
    /// Current status
    pub status: StepStatus,
}

impl SubStep {
    /// Create a new sub-step
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status: StepStatus::Pending,
        }
    }
}

/// A step in the process
#[derive(Debug, Clone)]
pub struct Step {
    /// Name of the step
    pub name: String,
    /// Current status
    pub status: StepStatus,
    /// Sub-steps
    pub sub_steps: Vec<SubStep>,
    /// Whether the output is expanded
    pub expanded: bool,
    /// Output lines
    pub output: Vec<String>,
    /// Output scroll position
    pub scroll: u16,
}

impl Step {
    /// Create a new step
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status: StepStatus::Pending,
            sub_steps: Vec::new(),
            expanded: false,
            output: Vec::new(),
            scroll: 0,
        }
    }

    /// Add sub-steps
    pub fn with_sub_steps(mut self, names: Vec<&str>) -> Self {
        self.sub_steps = names.into_iter().map(SubStep::new).collect();
        self
    }

    /// Add a line to output
    ///
    /// Auto-scrolls to the bottom. The scroll position stored here assumes the
    /// default of [`DEFAULT_MAX_OUTPUT_LINES`] visible lines; when rendering, a
    /// step scrolled to (or past) that bottom position follows the tail for
    /// whatever [`StepDisplayStyle::max_output_lines`] is configured.
    pub fn add_output(&mut self, line: impl Into<String>) {
        self.output.push(line.into());
        // Auto-scroll to bottom
        let visible_lines = DEFAULT_MAX_OUTPUT_LINES;
        if self.output.len() > visible_lines {
            self.scroll = saturate_u16(self.output.len() - visible_lines);
        }
    }

    /// Scroll position to use when showing `visible_lines` output lines.
    ///
    /// A step at the bottom position set by [`add_output`](Self::add_output)
    /// (or with a saturated `scroll`) stays pinned to the tail; any other
    /// position is clamped so the output box is filled.
    fn effective_scroll(&self, visible_lines: usize) -> usize {
        let total = self.output.len();
        let max_scroll = total.saturating_sub(visible_lines);
        let scroll = self.scroll as usize;
        let at_bottom =
            scroll >= total.saturating_sub(DEFAULT_MAX_OUTPUT_LINES) || self.scroll == u16::MAX;
        if at_bottom {
            max_scroll
        } else {
            scroll.min(max_scroll)
        }
    }

    /// Clear output
    pub fn clear_output(&mut self) {
        self.output.clear();
        self.scroll = 0;
    }

    /// Get sub-step progress (completed, total)
    pub fn sub_step_progress(&self) -> (usize, usize) {
        let completed = self
            .sub_steps
            .iter()
            .filter(|s| s.status == StepStatus::Completed)
            .count();
        (completed, self.sub_steps.len())
    }
}

/// State for step display widget
#[derive(Debug, Clone)]
pub struct StepDisplayState {
    /// Steps
    pub steps: Vec<Step>,
    /// Currently focused step index
    pub focused_step: Option<usize>,
    /// Console scroll position
    pub scroll: u16,
}

impl StepDisplayState {
    /// Create a new step display state
    pub fn new(steps: Vec<Step>) -> Self {
        Self {
            steps,
            focused_step: None,
            scroll: 0,
        }
    }

    /// Get total progress (0.0 to 1.0)
    pub fn progress(&self) -> f64 {
        if self.steps.is_empty() {
            return 0.0;
        }
        let completed = self
            .steps
            .iter()
            .filter(|s| s.status == StepStatus::Completed)
            .count();
        completed as f64 / self.steps.len() as f64
    }

    /// Get current step index (first non-completed)
    pub fn current_step(&self) -> usize {
        self.steps
            .iter()
            .position(|s| s.status != StepStatus::Completed && s.status != StepStatus::Skipped)
            .unwrap_or(self.steps.len())
    }

    /// Start a step
    pub fn start_step(&mut self, index: usize) {
        if let Some(step) = self.steps.get_mut(index) {
            step.status = StepStatus::Running;
            step.expanded = true;
        }
    }

    /// Complete a step
    pub fn complete_step(&mut self, index: usize) {
        if let Some(step) = self.steps.get_mut(index) {
            step.status = StepStatus::Completed;
        }
    }

    /// Fail a step
    pub fn fail_step(&mut self, index: usize) {
        if let Some(step) = self.steps.get_mut(index) {
            step.status = StepStatus::Failed;
        }
    }

    /// Skip a step
    pub fn skip_step(&mut self, index: usize) {
        if let Some(step) = self.steps.get_mut(index) {
            step.status = StepStatus::Skipped;
        }
    }

    /// Start a sub-step
    pub fn start_sub_step(&mut self, step_index: usize, sub_index: usize) {
        if let Some(step) = self.steps.get_mut(step_index)
            && let Some(sub) = step.sub_steps.get_mut(sub_index)
        {
            sub.status = StepStatus::Running;
        }
    }

    /// Complete a sub-step
    pub fn complete_sub_step(&mut self, step_index: usize, sub_index: usize) {
        if let Some(step) = self.steps.get_mut(step_index)
            && let Some(sub) = step.sub_steps.get_mut(sub_index)
        {
            sub.status = StepStatus::Completed;
        }
    }

    /// Add output to a step
    pub fn add_output(&mut self, step_index: usize, line: impl Into<String>) {
        if let Some(step) = self.steps.get_mut(step_index) {
            step.add_output(line);
        }
    }

    /// Toggle expansion of a step
    pub fn toggle_expanded(&mut self, index: usize) {
        if let Some(step) = self.steps.get_mut(index) {
            step.expanded = !step.expanded;
        }
    }

    /// Scroll output for a step
    pub fn scroll_output(&mut self, index: usize, delta: i32) {
        if let Some(step) = self.steps.get_mut(index) {
            let max_scroll =
                saturate_u16(step.output.len().saturating_sub(DEFAULT_MAX_OUTPUT_LINES));
            let new_scroll = (step.scroll as i32)
                .saturating_add(delta)
                .clamp(0, max_scroll as i32);
            step.scroll = new_scroll as u16;
        }
    }
}

/// Default number of visible output lines per step.
///
/// [`Step::add_output`] and [`StepDisplayState::scroll_output`] compute scroll
/// positions relative to this value, since the state does not know the style.
pub const DEFAULT_MAX_OUTPUT_LINES: usize = 5;

/// Convert to `u16`, saturating at `u16::MAX`.
fn saturate_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// Style for step display
#[derive(Debug, Clone)]
pub struct StepDisplayStyle {
    /// Output box border color when focused
    pub focused_border: Color,
    /// Output box border color when not focused
    pub unfocused_border: Color,
    /// Maximum visible output lines
    pub max_output_lines: usize,
}

impl Default for StepDisplayStyle {
    fn default() -> Self {
        Self {
            focused_border: Color::Cyan,
            unfocused_border: Color::DarkGray,
            max_output_lines: DEFAULT_MAX_OUTPUT_LINES,
        }
    }
}

impl From<&crate::theme::Theme> for StepDisplayStyle {
    fn from(theme: &crate::theme::Theme) -> Self {
        let p = &theme.palette;
        Self {
            focused_border: p.border_accent,
            unfocused_border: p.border_disabled,
            max_output_lines: DEFAULT_MAX_OUTPUT_LINES,
        }
    }
}

/// Step display widget
pub struct StepDisplay<'a> {
    state: &'a StepDisplayState,
    style: StepDisplayStyle,
}

impl<'a> StepDisplay<'a> {
    /// Create a new step display
    pub fn new(state: &'a StepDisplayState) -> Self {
        Self {
            state,
            style: StepDisplayStyle::default(),
        }
    }

    /// Set the style
    pub fn style(mut self, style: StepDisplayStyle) -> Self {
        self.style = style;
        self
    }

    /// Apply a theme to derive the style
    pub fn theme(self, theme: &crate::theme::Theme) -> Self {
        self.style(StepDisplayStyle::from(theme))
    }

    /// Build content lines
    fn build_lines(&self, area: Rect) -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        let full_width = area.width as usize;

        for (idx, step) in self.state.steps.iter().enumerate() {
            // Step header
            let icon_color = step.status.color();
            let step_style = match step.status {
                StepStatus::Running => Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
                StepStatus::Failed => Style::default().fg(Color::Red),
                StepStatus::Completed => Style::default().fg(Color::Green),
                _ => Style::default().fg(Color::White),
            };

            let header_suffix = if !step.sub_steps.is_empty() {
                let (completed, total) = step.sub_step_progress();
                format!(" ({}/{})", completed, total)
            } else {
                String::new()
            };

            lines.push(Line::from(vec![
                Span::styled(
                    format!("{} ", step.status.icon()),
                    Style::default().fg(icon_color),
                ),
                Span::styled(format!("Step {}: ", idx + 1), step_style),
                Span::styled(step.name.clone(), step_style),
                Span::styled(header_suffix, Style::default().fg(Color::DarkGray)),
            ]));

            // Sub-steps (if running or expanded)
            if !step.sub_steps.is_empty() && (step.expanded || step.status == StepStatus::Running) {
                for sub in &step.sub_steps {
                    let sub_color = sub.status.color();
                    let sub_style = match sub.status {
                        StepStatus::Running => Style::default().fg(Color::Yellow),
                        StepStatus::Completed => Style::default().fg(Color::Green),
                        StepStatus::Failed => Style::default().fg(Color::Red),
                        StepStatus::Skipped => Style::default().fg(Color::DarkGray),
                        _ => Style::default().fg(Color::White),
                    };

                    lines.push(Line::from(vec![
                        Span::raw("    "),
                        Span::styled(
                            format!("{} ", sub.status.sub_icon()),
                            Style::default().fg(sub_color),
                        ),
                        Span::styled(sub.name.clone(), sub_style),
                    ]));
                }
            }

            // Output frame (if expanded and has output)
            if step.expanded && !step.output.is_empty() {
                let is_focused = self.state.focused_step == Some(idx);
                let border_color = if is_focused {
                    self.style.focused_border
                } else {
                    self.style.unfocused_border
                };

                let border_width = full_width.saturating_sub(6);
                let content_width = full_width.saturating_sub(8);

                // Top border
                lines.push(Line::from(Span::styled(
                    format!("  ┌{:─<width$}┐  ", " Output ", width = border_width),
                    Style::default().fg(border_color),
                )));

                // Output content
                let visible_lines = self.style.max_output_lines;
                let scroll = step.effective_scroll(visible_lines);
                let total = step.output.len();

                for i in 0..visible_lines {
                    let line_idx = scroll + i;
                    let content = if line_idx < total {
                        truncate_to_width(&step.output[line_idx], content_width)
                    } else {
                        String::new()
                    };

                    let padded = pad_to_width(&content, content_width);
                    lines.push(Line::from(vec![
                        Span::styled("  │ ", Style::default().fg(border_color)),
                        Span::styled(padded, Style::default().fg(Color::Gray)),
                        Span::styled(" │  ", Style::default().fg(border_color)),
                    ]));
                }

                // Bottom border with scroll info
                let scroll_info = if total > visible_lines {
                    format!(
                        " [{}/{} lines] ",
                        (scroll + visible_lines).min(total),
                        total
                    )
                } else {
                    String::new()
                };

                lines.push(Line::from(Span::styled(
                    format!("  └{:─<width$}┘  ", scroll_info, width = border_width),
                    Style::default().fg(border_color),
                )));

                // Empty line after output
                lines.push(Line::from(""));
            }
        }

        lines
    }
}

impl Widget for StepDisplay<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let lines = self.build_lines(area);
        let para = Paragraph::new(lines).scroll((self.state.scroll, 0));
        para.render(area, buf);
    }
}

/// Calculate total height needed for step display
pub fn calculate_height(state: &StepDisplayState, style: &StepDisplayStyle) -> u16 {
    let mut height = 0u16;

    for step in &state.steps {
        height = height.saturating_add(1); // Step header

        // Sub-steps
        if !step.sub_steps.is_empty() && (step.expanded || step.status == StepStatus::Running) {
            height = height.saturating_add(saturate_u16(step.sub_steps.len()));
        }

        // Output frame
        if step.expanded && !step.output.is_empty() {
            height = height.saturating_add(2); // borders
            height = height.saturating_add(saturate_u16(style.max_output_lines));
            height = height.saturating_add(1); // empty line after
        }
    }

    height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_step_status_icons() {
        assert_eq!(StepStatus::Pending.icon(), "[ ]");
        assert_eq!(StepStatus::Running.icon(), "[▶]");
        assert_eq!(StepStatus::Completed.icon(), "[✓]");
        assert_eq!(StepStatus::Failed.icon(), "[✗]");
        assert_eq!(StepStatus::Skipped.icon(), "[↷]");
    }

    #[test]
    fn test_step_status_sub_icons() {
        assert_eq!(StepStatus::Pending.sub_icon(), "○");
        assert_eq!(StepStatus::Running.sub_icon(), "◐");
        assert_eq!(StepStatus::Completed.sub_icon(), "●");
        assert_eq!(StepStatus::Failed.sub_icon(), "✗");
        assert_eq!(StepStatus::Skipped.sub_icon(), "◌");
    }

    #[test]
    fn test_step_status_colors() {
        assert_eq!(StepStatus::Pending.color(), Color::DarkGray);
        assert_eq!(StepStatus::Running.color(), Color::Yellow);
        assert_eq!(StepStatus::Completed.color(), Color::Green);
        assert_eq!(StepStatus::Failed.color(), Color::Red);
        assert_eq!(StepStatus::Skipped.color(), Color::DarkGray);
    }

    #[test]
    fn test_step_new() {
        let step = Step::new("Build");
        assert_eq!(step.name, "Build");
        assert_eq!(step.status, StepStatus::Pending);
        assert!(step.sub_steps.is_empty());
        assert!(!step.expanded);
        assert!(step.output.is_empty());
    }

    #[test]
    fn test_step_with_sub_steps() {
        let step = Step::new("Build").with_sub_steps(vec!["Compile", "Link", "Package"]);
        assert_eq!(step.sub_steps.len(), 3);
        assert_eq!(step.sub_steps[0].name, "Compile");
        assert_eq!(step.sub_steps[1].name, "Link");
        assert_eq!(step.sub_steps[2].name, "Package");
    }

    #[test]
    fn test_step_progress() {
        let step = Step::new("Test").with_sub_steps(vec!["A", "B", "C"]);
        let (completed, total) = step.sub_step_progress();
        assert_eq!(completed, 0);
        assert_eq!(total, 3);
    }

    #[test]
    fn test_step_add_output() {
        let mut step = Step::new("Test");
        step.add_output("Line 1");
        step.add_output("Line 2");
        assert_eq!(step.output.len(), 2);
        assert_eq!(step.output[0], "Line 1");
    }

    #[test]
    fn test_step_clear_output() {
        let mut step = Step::new("Test");
        step.add_output("Line 1");
        step.add_output("Line 2");
        step.scroll = 1;
        step.clear_output();
        assert!(step.output.is_empty());
        assert_eq!(step.scroll, 0);
    }

    #[test]
    fn test_step_auto_scroll() {
        let mut step = Step::new("Test");
        // Add more than 5 lines to trigger auto-scroll
        for i in 0..10 {
            step.add_output(format!("Line {}", i));
        }
        // scroll should be updated to show latest content
        assert!(step.scroll > 0);
    }

    #[test]
    fn test_sub_step_new() {
        let sub = SubStep::new("Compile");
        assert_eq!(sub.name, "Compile");
        assert_eq!(sub.status, StepStatus::Pending);
    }

    #[test]
    fn test_state_new() {
        let steps = vec![Step::new("Step 1"), Step::new("Step 2")];
        let state = StepDisplayState::new(steps);
        assert_eq!(state.steps.len(), 2);
        assert!(state.focused_step.is_none());
        assert_eq!(state.scroll, 0);
    }

    #[test]
    fn test_state_progress() {
        let steps = vec![
            Step::new("Step 1"),
            Step::new("Step 2"),
            Step::new("Step 3"),
            Step::new("Step 4"),
        ];
        let mut state = StepDisplayState::new(steps);

        assert_eq!(state.progress(), 0.0);

        state.complete_step(0);
        assert!((state.progress() - 0.25).abs() < 0.01);

        state.complete_step(1);
        assert!((state.progress() - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_state_progress_empty() {
        let state = StepDisplayState::new(vec![]);
        assert_eq!(state.progress(), 0.0);
    }

    #[test]
    fn test_state_current_step() {
        let steps = vec![
            Step::new("Step 1"),
            Step::new("Step 2"),
            Step::new("Step 3"),
        ];
        let mut state = StepDisplayState::new(steps);

        assert_eq!(state.current_step(), 0);

        state.complete_step(0);
        assert_eq!(state.current_step(), 1);

        state.skip_step(1);
        assert_eq!(state.current_step(), 2);
    }

    #[test]
    fn test_state_operations() {
        let steps = vec![Step::new("Test")];
        let mut state = StepDisplayState::new(steps);

        state.start_step(0);
        assert_eq!(state.steps[0].status, StepStatus::Running);
        assert!(state.steps[0].expanded);

        state.add_output(0, "Line 1");
        assert_eq!(state.steps[0].output.len(), 1);

        state.complete_step(0);
        assert_eq!(state.steps[0].status, StepStatus::Completed);
    }

    #[test]
    fn test_state_fail_step() {
        let steps = vec![Step::new("Test")];
        let mut state = StepDisplayState::new(steps);

        state.fail_step(0);
        assert_eq!(state.steps[0].status, StepStatus::Failed);
    }

    #[test]
    fn test_state_skip_step() {
        let steps = vec![Step::new("Test")];
        let mut state = StepDisplayState::new(steps);

        state.skip_step(0);
        assert_eq!(state.steps[0].status, StepStatus::Skipped);
    }

    #[test]
    fn test_state_sub_step_operations() {
        let steps = vec![Step::new("Test").with_sub_steps(vec!["A", "B"])];
        let mut state = StepDisplayState::new(steps);

        state.start_sub_step(0, 0);
        assert_eq!(state.steps[0].sub_steps[0].status, StepStatus::Running);

        state.complete_sub_step(0, 0);
        assert_eq!(state.steps[0].sub_steps[0].status, StepStatus::Completed);
    }

    #[test]
    fn test_state_toggle_expanded() {
        let steps = vec![Step::new("Test")];
        let mut state = StepDisplayState::new(steps);

        assert!(!state.steps[0].expanded);
        state.toggle_expanded(0);
        assert!(state.steps[0].expanded);
        state.toggle_expanded(0);
        assert!(!state.steps[0].expanded);
    }

    #[test]
    fn test_state_scroll_output() {
        let mut step = Step::new("Test");
        for i in 0..20 {
            step.add_output(format!("Line {}", i));
        }
        let steps = vec![step];
        let mut state = StepDisplayState::new(steps);
        state.steps[0].scroll = 0;

        state.scroll_output(0, 5);
        assert_eq!(state.steps[0].scroll, 5);

        state.scroll_output(0, -3);
        assert_eq!(state.steps[0].scroll, 2);

        // Should not go negative
        state.scroll_output(0, -10);
        assert_eq!(state.steps[0].scroll, 0);
    }

    #[test]
    fn test_state_invalid_index() {
        let steps = vec![Step::new("Test")];
        let mut state = StepDisplayState::new(steps);

        // These should not panic with invalid indices
        state.start_step(10);
        state.complete_step(10);
        state.fail_step(10);
        state.skip_step(10);
        state.add_output(10, "test");
        state.toggle_expanded(10);
        state.scroll_output(10, 5);
        state.start_sub_step(10, 0);
        state.complete_sub_step(10, 0);
    }

    #[test]
    fn test_step_display_style_default() {
        let style = StepDisplayStyle::default();
        assert_eq!(style.focused_border, Color::Cyan);
        assert_eq!(style.unfocused_border, Color::DarkGray);
        assert_eq!(style.max_output_lines, 5);
    }

    #[test]
    fn test_calculate_height() {
        let steps = vec![
            Step::new("Step 1"),
            Step::new("Step 2").with_sub_steps(vec!["A", "B"]),
        ];
        let mut state = StepDisplayState::new(steps);
        let style = StepDisplayStyle::default();

        // Initially just 2 headers
        let height = calculate_height(&state, &style);
        assert_eq!(height, 2);

        // Expand step 2 with sub-steps
        state.start_step(1);
        let height = calculate_height(&state, &style);
        assert!(height > 2); // Should include sub-steps
    }

    #[test]
    fn test_step_display_render() {
        let steps = vec![
            Step::new("Build").with_sub_steps(vec!["Compile", "Link"]),
            Step::new("Test"),
        ];
        let state = StepDisplayState::new(steps);
        let display = StepDisplay::new(&state);

        let mut buf = Buffer::empty(Rect::new(0, 0, 60, 20));
        display.render(Rect::new(0, 0, 60, 20), &mut buf);
        // Should not panic
    }

    #[test]
    fn test_add_output_scroll_saturates_instead_of_wrapping() {
        let mut step = Step::new("build");
        for i in 0..70_000 {
            step.add_output(format!("line {i}"));
        }
        // `scroll` is a u16: it must saturate rather than wrap around
        assert_eq!(step.scroll, u16::MAX);
        // ...and rendering still follows the tail
        assert_eq!(step.effective_scroll(5), 70_000 - 5);
    }

    #[test]
    fn test_autoscroll_respects_max_output_lines() {
        let mut state = StepDisplayState::new(vec![Step::new("build")]);
        state.start_step(0);
        for i in 0..8 {
            state.add_output(0, format!("line{i}"));
        }
        let style = StepDisplayStyle {
            max_output_lines: 10,
            ..Default::default()
        };
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 20));
        StepDisplay::new(&state)
            .style(style)
            .render(buf.area, &mut buf);
        let all: String = (0..20)
            .map(|y| (0..40).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n")
            .collect();
        assert!(all.contains("line0"), "line0 scrolled away:\n{all}");
        assert!(all.contains("line7"));
    }

    #[test]
    fn test_autoscroll_follows_tail_with_fewer_visible_lines() {
        let mut state = StepDisplayState::new(vec![Step::new("build")]);
        state.start_step(0);
        for i in 0..8 {
            state.add_output(0, format!("line{i}"));
        }
        let style = StepDisplayStyle {
            max_output_lines: 2,
            ..Default::default()
        };
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 10));
        StepDisplay::new(&state)
            .style(style)
            .render(buf.area, &mut buf);
        let all: String = (0..10)
            .map(|y| (0..40).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n")
            .collect();
        assert!(all.contains("line6") && all.contains("line7"), "{all}");
        assert!(!all.contains("line5"), "{all}");
    }

    #[test]
    fn test_calculate_height_saturates() {
        let mut state = StepDisplayState::new(vec![Step::new("a")]);
        state.steps[0].expanded = true;
        state.steps[0].add_output("x");
        let style = StepDisplayStyle {
            max_output_lines: 70_000,
            ..Default::default()
        };
        assert_eq!(calculate_height(&state, &style), u16::MAX);
    }
}

#[cfg(feature = "tui-pantry")]
pub mod ingredient {
    use super::{Step, StepDisplay, StepDisplayState, StepStatus};
    use crate::events::is_left_click;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::{KeyCode, MouseEvent};
    use ratatui::layout::{Position, Rect};
    use ratatui::widgets::Widget;
    use std::cell::RefCell;
    use tui_pantry::{Ingredient, PropInfo};

    pub struct StepDisplayIngredient {
        state: RefCell<StepDisplayState>,
    }

    impl StepDisplayIngredient {
        pub fn new() -> Self {
            let steps = vec![
                Step::new("Build project").with_sub_steps(vec!["Compile", "Link", "Package"]),
                Step::new("Run tests").with_sub_steps(vec!["Unit tests", "Integration tests"]),
                Step::new("Deploy"),
            ];
            let mut state = StepDisplayState::new(steps);
            state.start_step(0);
            state.complete_sub_step(0, 0);
            state.add_output(0, "Compiling crate ratatui-interact...");
            Self {
                state: RefCell::new(state),
            }
        }
    }

    impl Default for StepDisplayIngredient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Ingredient for StepDisplayIngredient {
        fn group(&self) -> &str {
            "Viewer"
        }

        fn name(&self) -> &str {
            "StepDisplay"
        }

        fn source(&self) -> &str {
            "ratatui_interact::components::step_display"
        }

        fn description(&self) -> &str {
            "Multi-step progress display with expandable sub-steps and per-step output areas"
        }

        fn props(&self) -> &[PropInfo] {
            &[
                PropInfo {
                    name: "steps",
                    ty: "Vec<Step>",
                    description: "Ordered steps with optional sub-steps and output lines",
                },
                PropInfo {
                    name: "style",
                    ty: "StepDisplayStyle",
                    description: "Border colors and maximum visible output lines",
                },
            ]
        }

        fn render(&self, area: Rect, buf: &mut Buffer) {
            let state = self.state.borrow();
            StepDisplay::new(&state).render(area, buf);
        }

        fn interactive(&self) -> bool {
            true
        }

        fn handle_key(&mut self, code: KeyCode) -> bool {
            if code != KeyCode::Enter {
                return false;
            }
            let mut state = self.state.borrow_mut();
            let idx = state.current_step();
            if idx >= state.steps.len() {
                return false;
            }
            match state.steps[idx].status {
                StepStatus::Pending => state.start_step(idx),
                StepStatus::Running => state.complete_step(idx),
                _ => {}
            }
            true
        }

        fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
            if !is_left_click(&event) {
                return false;
            }
            if !area.contains(Position::new(event.column, event.row)) {
                return false;
            }
            let mut state = self.state.borrow_mut();
            let idx = state.current_step();
            state.toggle_expanded(idx);
            true
        }
    }

    pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
        vec![Box::new(StepDisplayIngredient::new())]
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
                "ratatui_interact::components::step_display"
            );
        }

        #[test]
        fn render_should_draw_step_names_when_rendered() {
            let sample = StepDisplayIngredient::new();
            let area = Rect::new(0, 0, 60, 20);
            let mut buf = Buffer::empty(area);
            sample.render(area, &mut buf);
            let mut content = String::new();
            for y in 0..area.height {
                for x in 0..area.width {
                    content.push_str(buf[(x, y)].symbol());
                }
            }
            assert!(content.contains("Step 1"));
            assert!(content.contains("Build project"));
            assert!(content.contains("Deploy"));
        }

        #[test]
        fn handle_key_should_advance_current_step_when_enter_pressed() {
            let mut sample = StepDisplayIngredient::new();
            assert_eq!(sample.state.borrow().steps[0].status, StepStatus::Running);
            assert!(sample.handle_key(KeyCode::Enter));
            assert_eq!(sample.state.borrow().steps[0].status, StepStatus::Completed);
            assert!(sample.handle_key(KeyCode::Enter));
            assert_eq!(sample.state.borrow().steps[1].status, StepStatus::Running);
            assert!(!sample.handle_key(KeyCode::Char('a')));
        }
    }
}
