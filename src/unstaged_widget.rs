use ratatui::{Frame, layout::Rect, style::Style, widgets::{Block, List, ListDirection, ListItem, ListState}};

use crate::git::{Status, StatusItem, StatusState};

pub struct UnstagedWidget {
    pub active: bool,
    items: Vec<StatusItem>,
    selected_index: u8,
}

impl UnstagedWidget {
    pub fn new(items: Vec<StatusItem>) -> UnstagedWidget {
        Self { active: false, items: items, selected_index: 0 }
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect) {
        let mut items = Vec::new();
        for item in self.items.iter() {
            let style = item.get_style();
            let list_item = ListItem::new(item.path.clone()).style(style);
            items.push(list_item);
        }

        let mut list_state = ListState::default();
        let mut block_style = Style::default();
        if self.active {
            list_state.select(Some(usize::from(self.selected_index)));
            block_style = Style::new().yellow();
        }
        
        let  block = Block::bordered().title("(U)nstaged files").style(block_style);

        let list = List::default()
        .items(items)
        .block(block)
        .style(Style::new().white())
        .highlight_style(Style::new().bold().bg(ratatui::style::Color::White))
        .direction(ListDirection::BottomToTop);

        frame.render_stateful_widget(list, area, &mut list_state);
    }
}