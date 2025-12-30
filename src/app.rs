use std::fs::File;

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

    // Exit Flag. When true, the app will exit.
    pub exit: bool,
}

pub struct HexEditorState {
    pub file_path: Option<String>,
    pub file_content: Option<Vec<u8>>,
    pub scroll: i32,
    pub cursor: usize,
}

impl Default for HexEditorState {
    fn default() -> Self {
        HexEditorState {
            file_path: None,
            file_content: None,
            scroll: 0,
            cursor: 0,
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
        }
    }
}

impl App {
    pub fn new() -> Self {
        App {
            current_screen: CurrentScreen::Main,
            selected_editor_idx: None,
            editors: Vec::new(),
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
                editor_state.scroll = (editor_state.scroll + delta).max(0);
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


}