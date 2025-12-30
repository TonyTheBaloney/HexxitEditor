use std::string;

use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}, widgets::{StatefulWidget}};

use crate::app;

pub struct HexWidget {
    
}

impl Default for HexWidget {
    fn default() -> Self {
        HexWidget {
        }
    }
}


impl StatefulWidget for HexWidget {
    // State is (scroll, cursor)
    type State = app::HexEditorState; 

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let normal_style: Style = Style::default().fg(Color::White).bg(Color::Black);
        let selected_style: Style = Style::default().fg(Color::Green).bg(Color::Black);
        let num_of_rows: u16 = area.height;
        if let Some(content) = &state.file_content {
            for (byte_offset, byte) in content.iter().enumerate() {
            
            let bytes_per_row: u16 = area.width / 3;
            let x: u16 = area.x + (byte_offset as u16 % bytes_per_row) * 3 + 1;
            let y: u16 = area.y + (byte_offset as u16 / bytes_per_row) + (state.scroll as u16);

            if x >= area.x + area.width || y >= area.y + area.height {
                continue; // Skip rendering outside the area
            }
            let style: Style = if byte_offset == state.cursor {
                selected_style
            } else {
                normal_style
            };
            buf.set_string(x, y, format!("{:02X}", byte), style);
        }
        }
        

    }
}