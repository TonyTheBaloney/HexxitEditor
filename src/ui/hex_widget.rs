use core::num;
use std::{string, u16::MAX};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::StatefulWidget,
};

use crate::app;

pub struct HexWidget {}

impl Default for HexWidget {
    fn default() -> Self {
        HexWidget {}
    }
}

impl StatefulWidget for HexWidget {
    // State is (scroll, cursor)
    type State = app::HexEditorState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        // Store area in state for later use
        state.area = Some(area);

        let normal_style: Style = Style::default().fg(Color::White).bg(Color::Black);
        let selected_style: Style = Style::default().fg(Color::Green).bg(Color::Black);
        let num_of_rows: u16 = area.height; // Leave space for borders
        if let Some(content) = &state.file_content {
            // For each row, we can fit area.width / 3 bytes (2 hex digits + 1 space)
            // We need to also include the offset column which takes 8 characters + 1 space
            const MAX_BYTES_PER_ROW: u16 = 16;
            let max_area_x: u16 = (area.width / 3) - 8;
            let num_of_bytes_per_row: u16 = max_area_x & !MAX_BYTES_PER_ROW; // Round down to nearest multiple of 16
            for row in 0..num_of_rows {
                let y: u16 = area.y + row;
                let starting_offset: usize = ((row as i32 - state.scroll) as usize) * (num_of_bytes_per_row as usize);
                if starting_offset >= content.len() {
                    break;
                }

                buf.set_string(
                    area.x,
                    y,
                    format!("{:08X} |", starting_offset),
                    normal_style,
                );

                // Then render the respective bytes
                for byte_idx in 0..num_of_bytes_per_row {
                    let content_idx: usize = starting_offset + (byte_idx as usize);
                    if content_idx >= content.len() {
                        break;
                    }
                    let byte: u8 = content[content_idx];
                    let x: u16 = area.x + 8 + byte_idx * 3 + 3;
                    let style: Style = if content_idx == state.cursor {
                        selected_style
                    } else {
                        normal_style
                    };
                    buf.set_string(x, y, format!("{:02X}", byte), style);
                }
             
            }
        }
    }
}
