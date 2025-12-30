use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
};
use tui_textarea::TextArea;

use crate::app::{self, App};
pub mod command_bar;
pub mod hex_widget;

pub fn ui(frame: &mut Frame, app: &mut App) {
    let size: Rect = frame.area();

    match app.current_screen {
        app::CurrentScreen::Main => {
            let block: ratatui::widgets::Block<'_> = ratatui::widgets::Block::default()
                .title("Hexxit Main Screen")
                .borders(ratatui::widgets::Borders::ALL);
            frame.render_widget(block, size);
            // Render hex widget inside the block
            let inner_area: Rect = Rect {
                x: size.x + 1,
                y: size.y + 1,
                width: size.width - 2,
                height: size.height - 2,
            };
            let idx = app.selected_editor_idx.unwrap_or(0);
            if let Some(editor_state) = app.editors.get_mut(idx) {
                let hex_widget: hex_widget::HexWidget = hex_widget::HexWidget::default();
                frame.render_stateful_widget(hex_widget, inner_area, editor_state);
            }
        }
        _ => {
            let block: ratatui::widgets::Block<'_> = ratatui::widgets::Block::default()
                .title("Hexxit No UI Yet")
                .borders(ratatui::widgets::Borders::ALL);
            frame.render_widget(block, size);
        }
    }
}

/// helper function to create a centered rect using up certain percentage of the available rect `r`
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // Cut the given rectangle into three vertical pieces
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    // Then cut the middle vertical piece into three width-wise pieces
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1] // Return the middle chunk
}
