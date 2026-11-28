//! Pantry ingredient sample for the hotkey dialog component.
//!
//! Provides [`HotkeyDialogIngredient`], a tui-pantry sample that renders the
//! frame-based [`super::HotkeyDialog`] widget into a raw buffer and delegates
//! keyboard/mouse input to the component's free handler functions.

use super::{
    HotkeyCategory, HotkeyDialogState, HotkeyDialogStyle, HotkeyEntryData, HotkeyProvider,
    handle_hotkey_dialog_key, handle_hotkey_dialog_mouse, render_hotkey_dialog,
};
use crate::components::is_context_menu_trigger;
use crate::events::is_left_click;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use std::cell::RefCell;
use tui_pantry::{Ingredient, PropInfo};

/// Sample hotkey category enum used by the dialog ingredient.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum SampleCategory {
    #[default]
    Global,
    Navigation,
    Editing,
}

impl HotkeyCategory for SampleCategory {
    fn all() -> &'static [Self] {
        &[Self::Global, Self::Navigation, Self::Editing]
    }

    fn display_name(&self) -> &str {
        match self {
            Self::Global => "Global",
            Self::Navigation => "Navigation",
            Self::Editing => "Editing",
        }
    }

    fn icon(&self) -> &str {
        match self {
            Self::Global => "*",
            Self::Navigation => ">",
            Self::Editing => "~",
        }
    }

    fn next(&self) -> Self {
        match self {
            Self::Global => Self::Navigation,
            Self::Navigation => Self::Editing,
            Self::Editing => Self::Global,
        }
    }

    fn prev(&self) -> Self {
        match self {
            Self::Global => Self::Editing,
            Self::Navigation => Self::Global,
            Self::Editing => Self::Navigation,
        }
    }
}

/// Sample provider with a fixed set of hotkey entries per category.
struct SampleProvider;

impl HotkeyProvider for SampleProvider {
    type Category = SampleCategory;

    fn entries_for_category(&self, category: Self::Category) -> Vec<HotkeyEntryData> {
        match category {
            SampleCategory::Global => vec![
                HotkeyEntryData::global("Ctrl+C", "Quit application").fixed(),
                HotkeyEntryData::global("F1", "Show this help dialog"),
                HotkeyEntryData::global("Ctrl+S", "Save current file"),
            ],
            SampleCategory::Navigation => vec![
                HotkeyEntryData::new("Tab", "Focus next pane", "Navigation"),
                HotkeyEntryData::new("Shift+Tab", "Focus previous pane", "Navigation"),
                HotkeyEntryData::new("Ctrl+P", "Quick open file", "Navigation").fixed(),
            ],
            SampleCategory::Editing => vec![
                HotkeyEntryData::new("Ctrl+Z", "Undo last change", "Editing"),
                HotkeyEntryData::new("Ctrl+Y", "Redo change", "Editing"),
                HotkeyEntryData::new("F2", "Rename symbol", "Editing"),
            ],
        }
    }

    fn search(&self, query: &str) -> Vec<(Self::Category, HotkeyEntryData)> {
        let q = query.to_lowercase();
        Self::Category::all()
            .iter()
            .flat_map(|category| {
                self.entries_for_category(*category)
                    .into_iter()
                    .filter(|entry| {
                        entry.key_combination.to_lowercase().contains(&q)
                            || entry.action.to_lowercase().contains(&q)
                            || entry.context.to_lowercase().contains(&q)
                    })
                    .map(|entry| (*category, entry))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// Sample pantry ingredient rendering the hotkey dialog.
///
/// All mutable state lives behind [`RefCell`] because the pantry's
/// `Ingredient::render` takes `&self`.
pub struct HotkeyDialogIngredient {
    state: RefCell<HotkeyDialogState<SampleCategory>>,
    provider: SampleProvider,
    style: HotkeyDialogStyle,
    area: RefCell<Rect>,
}

impl HotkeyDialogIngredient {
    pub fn new() -> Self {
        Self {
            state: RefCell::new(HotkeyDialogState::new()),
            provider: SampleProvider,
            style: HotkeyDialogStyle::default()
                .title(" Hotkey Configuration ")
                .search_placeholder("Type to filter hotkeys..."),
            area: RefCell::new(Rect::new(0, 0, 0, 0)),
        }
    }
}

impl Default for HotkeyDialogIngredient {
    fn default() -> Self {
        Self::new()
    }
}

/// Render a frame-based widget into a raw buffer by drawing through a
/// `TestBackend`-backed terminal sized to `area` and copying the cells over.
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

impl Ingredient for HotkeyDialogIngredient {
    fn group(&self) -> &str {
        "Dialog"
    }

    fn name(&self) -> &str {
        "HotkeyDialog - Hotkey Dialog"
    }

    fn source(&self) -> &str {
        "ratatui_interact::components::hotkey_dialog"
    }

    fn description(&self) -> &str {
        "Modal hotkey configuration dialog with search filtering, category navigation and mouse support"
    }

    fn props(&self) -> &[PropInfo] {
        &[
            PropInfo {
                name: "state",
                ty: "HotkeyDialogState<SampleCategory>",
                description: "Search query, focus, selection, scroll and click regions",
            },
            PropInfo {
                name: "provider",
                ty: "SampleProvider",
                description: "Hotkey entries per category plus case-insensitive search",
            },
            PropInfo {
                name: "style",
                ty: "HotkeyDialogStyle",
                description: "Dialog title, colors, modal size and search placeholder",
            },
        ]
    }

    fn render(&self, area: Rect, buf: &mut Buffer) {
        *self.area.borrow_mut() = area;
        let mut state = self.state.borrow_mut();
        let provider = &self.provider;
        let style = &self.style;
        render_via_frame(area, buf, |frame| {
            // The dialog computes its modal area from frame.area(), so draw
            // with a screen matching the ingredient area dimensions.
            let _screen = Rect::new(0, 0, area.width, area.height);
            render_hotkey_dialog(frame, &mut state, provider, style);
        });
    }

    fn interactive(&self) -> bool {
        true
    }

    fn handle_key(&mut self, code: KeyCode) -> bool {
        let key = KeyEvent::new(code, KeyModifiers::NONE);
        handle_hotkey_dialog_key(&mut self.state.borrow_mut(), key);
        // The dialog is modal: it consumes every key while open.
        true
    }

    fn handle_mouse(&mut self, event: MouseEvent, area: Rect) -> bool {
        let render_area = {
            let stored = self.area.borrow();
            if stored.width == 0 || stored.height == 0 {
                area
            } else {
                *stored
            }
        };
        if !render_area.contains(Position::new(event.column, event.row)) {
            return false;
        }
        if is_context_menu_trigger(&event) {
            return false;
        }
        let is_click = is_left_click(&event);
        let is_scroll = matches!(
            event.kind,
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
        );
        if !is_click && !is_scroll {
            return false;
        }
        // Click regions are recorded relative to the rendered screen at (0, 0),
        // so translate absolute terminal coordinates into that space.
        let local = MouseEvent {
            kind: event.kind,
            column: event.column.saturating_sub(render_area.x),
            row: event.row.saturating_sub(render_area.y),
            modifiers: event.modifiers,
        };
        handle_hotkey_dialog_mouse(&mut self.state.borrow_mut(), local);
        true
    }
}

pub fn ingredients() -> Vec<Box<dyn Ingredient>> {
    vec![Box::new(HotkeyDialogIngredient::new())]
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
    fn render_should_draw_modal_border_title_and_categories_when_rendered_into_buffer() {
        let sample = HotkeyDialogIngredient::new();
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        sample.render(area, &mut buf);
        // Default style: 70x20 modal centered in 80x24 -> origin (5, 2).
        assert_eq!(buf[(5, 2)].symbol(), "┌"); // top-left border corner
        assert_eq!(buf[(7, 2)].symbol(), "H"); // title " Hotkey Configuration "
        assert_eq!(buf[(7, 7)].symbol(), ">"); // selected category prefix
        assert_eq!(buf[(11, 7)].symbol(), "G"); // "Global" category name
    }

    #[test]
    fn handle_key_should_switch_category_when_down_arrow_pressed() {
        let mut sample = HotkeyDialogIngredient::new();
        // Default focus is the category list.
        assert!(sample.handle_key(KeyCode::Down));
        assert_eq!(
            sample.state.borrow().selected_category,
            SampleCategory::Navigation
        );
        assert!(sample.handle_key(KeyCode::Up));
        assert_eq!(
            sample.state.borrow().selected_category,
            SampleCategory::Global
        );
    }

    #[test]
    fn handle_mouse_should_select_category_when_category_row_left_clicked() {
        let mut sample = HotkeyDialogIngredient::new();
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        sample.render(area, &mut buf); // populates the click regions
        let region = sample
            .state
            .borrow()
            .category_click_regions
            .iter()
            .find(|r| r.category == SampleCategory::Editing)
            .expect("editing category region")
            .area;
        assert!(sample.handle_mouse(left_click(region.x + 1, region.y), area));
        assert_eq!(
            sample.state.borrow().selected_category,
            SampleCategory::Editing
        );
        // Clicks outside the rendered area are ignored.
        assert!(!sample.handle_mouse(left_click(200, 200), area));
    }
}
