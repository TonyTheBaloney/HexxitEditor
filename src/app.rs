use std::fs::File;

use ratatui::layout::Rect;

use crate::editor;

pub enum CurrentScreen {
    Main,
    Settings,
    Editing,
}

pub struct App {
    pub current_screen: CurrentScreen,

    // File editing
    pub editors: Vec<HexEditorState>,
    pub selected_editor_idx: Option<usize>,
    pub command_line: Option<CommandLineState>,

    // Exit Flag. When true, the app will exit.
    pub exit: bool,
}

pub struct HexEditorState {
    pub file_path: Option<String>,
    pub file_content: Option<Vec<u8>>,
    pub scroll: i32,
    pub cursor: usize,
    pub area: Option<Rect>,
}

pub struct CommandLineState {
    pub command: String,
    pub cursor_position: usize,
}

impl Default for HexEditorState {
    fn default() -> Self {
        HexEditorState {
            file_path: None,
            file_content: None,
            scroll: 0,
            cursor: 0,
            area: None,

        }
    }
}
impl HexEditorState {
    pub fn new(file_path: &str, content: Vec<u8>) -> Self {
        HexEditorState {
            file_path: Some(file_path.to_string()),
            file_content: Some(content),
            scroll: 0,
            cursor: 0,
            area: None,
        }
    }
}

impl App {
    pub fn new() -> Self {
        App {
            current_screen: CurrentScreen::Main,
            selected_editor_idx: None,
            editors: Vec::new(),
            command_line: None,
            exit: false,
        }
    }

    pub fn open_file(&mut self, file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let editor: editor::FileEditor = editor::FileEditor::open(file_path)?;
        let content: Vec<u8> = editor.read_bytes()?;

        let hex_editor_state: HexEditorState = HexEditorState::new(file_path, content);
        self.editors.push(hex_editor_state);
        self.selected_editor_idx = Some(self.editors.len() - 1);
        
        Ok(())
    }

    pub fn save_file(_file: &File) -> Result<(), std::io::Error> {
        Ok(())
    }

    pub fn scroll_current_editor(&mut self, delta: i32) {
        if let Some(idx) = self.selected_editor_idx {
            if let Some(editor_state) = self.editors.get_mut(idx) {
                editor_state.scroll = editor_state.scroll.saturating_add(delta).min(0);
            }
        }
    }

    pub fn move_current_editor(&mut self, delta: isize) {
        if let Some(idx) = self.selected_editor_idx {
            if let Some(editor_state) = self.editors.get_mut(idx) {
                let new_cursor = if delta.is_negative() {
                    editor_state.cursor.saturating_sub(delta.wrapping_abs() as usize)
                } else {
                    editor_state.cursor.saturating_add(delta as usize)
                };
                editor_state.cursor = new_cursor;
            }
        }
    }

    pub fn move_to_current_editor(&mut self, position: usize) {
        if let Some(idx) = self.selected_editor_idx {
            if let Some(editor_state) = self.editors.get_mut(idx) {
                editor_state.cursor = position;
            }
        }
    }

    pub fn open_command_line(&mut self) {
        self.command_line = Some(CommandLineState {
            command: String::new(),
            cursor_position: 0,
        });
    }

    pub fn close_command_line(&mut self) {
        self.command_line = None;
    }

    /**
     * Finds the first occurrence of the query string in the current editor's content.
     * Returns the index of the first occurrence, or None if not found.
     */
    pub fn find_current_editor(&self, query: &str) -> Option<usize> {
        if let Some(idx) = self.selected_editor_idx {
            if let Some(editor_state) = self.editors.get(idx) {
                if let Some(content) = &editor_state.file_content {
                    for (i, &byte) in content.iter().enumerate() {
                        if byte as char == query.chars().next().unwrap() {
                            return Some(i);
                        }
                    }
                }
            }
        }
        None
    }


}