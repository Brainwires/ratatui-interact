//! UI Components
//!
//! This module provides reusable interactive UI components that extend ratatui.
//!
//! # Components
//!
//! ## Interactive Components
//! - [`CheckBox`] - Toggleable checkbox with label
//! - [`Input`] - Text input field with cursor
//! - [`TextArea`] - Multi-line text input with cursor and scrolling
//! - [`Button`] - Various button styles
//! - [`Select`] - Dropdown select box with popup options
//! - [`ContextMenu`] - Right-click popup menu with actions and submenus
//! - [`MenuBar`] - Horizontal menu bar with dropdown menus (File, Edit, View, Help style)
//! - [`PopupDialog`] - Container for popup dialogs
//!
//! ## Display Components
//! - [`AnimatedText`] - Animated text with color effects (pulse, wave, rainbow)
//! - [`ParagraphExt`] - Extended paragraph with word-wrapping and scrolling
//! - [`Toast`] - Toast notifications with auto-dismiss
//! - [`Progress`] - Progress bar with label and percentage
//! - [`MarqueeText`] - Scrolling text for long content in limited space
//! - [`Spinner`] - Animated loading/processing indicator with multiple styles
//!
//! ## Navigation Components
//! - [`ListPicker`] - Scrollable list with selection
//! - [`TreeView`] - Collapsible tree view with selection
//! - [`FileExplorer`] - File browser with multi-select
//! - [`Accordion`] - Collapsible sections with single or multiple expansion
//! - [`Breadcrumb`] - Hierarchical navigation path with ellipsis collapsing
//!
//! ## Layout Components
//! - [`TabView`] - Tab bar with switchable content panes
//! - [`SplitPane`] - Resizable split pane with drag-to-resize divider
//!
//! ## Utility Components
//! - [`MousePointer`] - Visual indicator at mouse cursor position
//!
//! ## Dialog Components
//! - [`HotkeyDialog`] - Hotkey configuration dialog with search and categories
//!
//! ## Viewer Components
//! - [`LogViewer`] - Scrollable log viewer with search
//! - [`DiffViewer`] - Diff viewer with unified and side-by-side modes
//! - [`StepDisplay`] - Multi-step progress display

pub mod accordion;
pub mod animated_text;
pub mod breadcrumb;
pub mod button;
pub mod checkbox;
pub mod container;
pub mod context_menu;
pub mod cursor;
pub mod diff_viewer;
pub mod file_explorer;
pub mod hotkey_dialog;
pub mod input;
pub mod list_picker;
pub mod log_viewer;
pub mod marquee;
pub mod menu_bar;
pub mod mouse_pointer;
pub mod paragraph_ext;
pub mod progress;
pub mod scrollable_content;
pub mod select;
pub mod spinner;
pub mod split_pane;
pub mod step_display;
pub mod tab_view;
pub mod textarea;
pub mod toast;
pub mod toast_stack;
pub mod tree_view;

pub use accordion::{
    Accordion, AccordionMode, AccordionState, AccordionStyle, calculate_height as accordion_height,
    handle_accordion_key, handle_accordion_mouse,
};
pub use animated_text::{
    AnimatedText, AnimatedTextEffect, AnimatedTextState, AnimatedTextStyle, WaveDirection,
};
pub use breadcrumb::{
    Breadcrumb, BreadcrumbAction, BreadcrumbItem, BreadcrumbState, BreadcrumbStyle,
    get_hovered_index as breadcrumb_hovered_index, handle_breadcrumb_key,
    handle_breadcrumb_key_with_style, handle_breadcrumb_mouse,
};
pub use button::{Button, ButtonAction, ButtonState, ButtonStyle, ButtonVariant};
pub use checkbox::{CheckBox, CheckBoxAction, CheckBoxState, CheckBoxStyle};
pub use container::{DialogConfig, DialogFocusTarget, DialogState, PopupDialog};
pub use context_menu::{
    ContextMenu, ContextMenuAction, ContextMenuItem, ContextMenuState, ContextMenuStyle,
    calculate_menu_height, handle_context_menu_key, handle_context_menu_key_with_style,
    handle_context_menu_mouse, is_context_menu_trigger,
};
pub use diff_viewer::{
    DiffData, DiffHunk, DiffLine, DiffLineType, DiffViewMode, DiffViewer, DiffViewerAction,
    DiffViewerState, DiffViewerStyle, handle_diff_viewer_key, handle_diff_viewer_mouse,
};
pub use file_explorer::{
    EntryType, FileEntry, FileExplorer, FileExplorerState, FileExplorerStyle, FooterBuilder,
};
pub use hotkey_dialog::{
    CategoryClickRegion, HotkeyCategory, HotkeyClickRegion, HotkeyDialog, HotkeyDialogAction,
    HotkeyDialogState, HotkeyDialogStyle, HotkeyEntryData, HotkeyFocus, HotkeyProvider,
    handle_hotkey_dialog_key, handle_hotkey_dialog_mouse, is_close_key as hotkey_is_close_key,
    is_navigation_key as hotkey_is_navigation_key, render_hotkey_dialog,
};
pub use input::{Input, InputAction, InputState, InputStyle};
pub use list_picker::{ListPicker, ListPickerState, ListPickerStyle, key_hints_footer};
pub use log_viewer::{LogViewer, LogViewerState, LogViewerStyle, SearchState};
pub use marquee::{
    MarqueeMode, MarqueeState, MarqueeStyle, MarqueeText, ScrollDir, bounce_marquee,
    continuous_marquee,
};
pub use menu_bar::{
    Menu, MenuBar, MenuBarAction, MenuBarClickTarget, MenuBarItem, MenuBarState, MenuBarStyle,
    calculate_dropdown_height as menu_bar_dropdown_height, calculate_menu_bar_height,
    handle_menu_bar_key, handle_menu_bar_key_with_style, handle_menu_bar_mouse,
};
pub use mouse_pointer::{MousePointer, MousePointerState, MousePointerStyle};
pub use paragraph_ext::ParagraphExt;
pub use progress::{Progress, ProgressStyle};
pub use scrollable_content::{
    ScrollableContent, ScrollableContentAction, ScrollableContentState, ScrollableContentStyle,
    handle_scrollable_content_key, handle_scrollable_content_mouse,
};
pub use select::{
    Select, SelectAction, SelectState, SelectStyle, calculate_dropdown_height, handle_select_key,
    handle_select_key_with_visible, handle_select_mouse,
};
pub use spinner::{LabelPosition, Spinner, SpinnerFrames, SpinnerState, SpinnerStyle};
pub use split_pane::{
    Orientation, SplitPane, SplitPaneAction, SplitPaneState, SplitPaneStyle, handle_split_pane_key,
    handle_split_pane_mouse,
};
pub use step_display::{
    Step, StepDisplay, StepDisplayState, StepDisplayStyle, StepStatus, SubStep,
    calculate_height as step_display_height,
};
pub use tab_view::{
    Tab, TabPosition, TabView, TabViewAction, TabViewState, TabViewStyle, handle_tab_view_key,
    handle_tab_view_key_with_tabs, handle_tab_view_mouse,
};
pub use cursor::CursorMode;
pub use textarea::{
    ScrollMode, TabConfig, TextArea, TextAreaAction, TextAreaRender, TextAreaState, TextAreaStyle,
    WrapMode,
};
pub use toast::{Toast, ToastState, ToastStyle};
pub use toast_stack::{
    ToastDismissPolicy, ToastId, ToastItem, ToastOrder, ToastPlacement, ToastStack,
    ToastStackLayout, ToastStackState,
};
pub use tree_view::{FlatNode, TreeNode, TreeStyle, TreeView, TreeViewState, get_selected_id};
