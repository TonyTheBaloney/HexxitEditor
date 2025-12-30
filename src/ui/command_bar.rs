
use std::string;

use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}, widgets::StatefulWidget};


// A one line command bar at the bottom of the screen
pub struct CommandBar {
    command: String,
    cursor_position: usize,
}

impl StatefulWidget for CommandBar {
    type State = ();

    fn render(self, area: Rect, buf: &mut Buffer, _state: &mut Self::State) {
        let normal_style: Style = Style::default().fg(Color::White).bg(Color::Black);
        // Box drawing characters for the command bar
        let string_to_display: &str = if self.command.len() > area.width as usize {
            &self.command[..area.width as usize]
        } else {
            &self.command
        };
        buf.set_string(area.x, area.y, string_to_display, normal_style);
    }
}