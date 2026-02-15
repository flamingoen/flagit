use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Frame, layout::{Constraint, Direction, Layout, Rect}, style::Style, widgets::{Block, List, ListDirection, ListItem, ListState}};

use crate::git::{self, Status, StatusItem};

pub struct Files {
    unstaged: Vec<StatusItem>,
    staged: Vec<StatusItem>,
    selected_staged_index: usize,
    selected_unstaged_index: usize,
    file_state: FilesState,
}

pub enum FilesState {
    None,
    Unstaged,
    Staged,
}

impl Files {

    pub fn new() -> Self {
        Self { 
            unstaged: Vec::new(), 
            staged: Vec::new(), 
            selected_staged_index: 0, 
            selected_unstaged_index: 0, 
            file_state: FilesState::None }
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect){
        let block_style = Style::default();
        
        let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Min(0),
            Constraint::Min(0),
            ])
            .split(area);
        
        let mut unstaged_list_state = ListState::default();
        let mut staged_list_state = ListState::default();

        match self.file_state {
            FilesState::None => { }
            FilesState::Staged => staged_list_state.select(Some(self.selected_staged_index)),
            FilesState::Unstaged => unstaged_list_state.select(Some(self.selected_unstaged_index)),
        }
        
        let mut unstaged_files = Vec::new();
        for item in self.unstaged.iter() {
            let style = item.get_style();
            let list_item = ListItem::new(item.path.clone()).style(style);
            unstaged_files.push(list_item);
        }
        let unstaged_block = Block::bordered().title("Unstaged files [U]").style(block_style);
        let unstaged_list = List::default()
            .items(unstaged_files)
            .block(unstaged_block)
            .style(Style::new().white())
            .highlight_style(Style::new().bold().bg(ratatui::style::Color::White))
            .direction(ListDirection::BottomToTop);
        frame.render_stateful_widget(unstaged_list, layout[0], &mut unstaged_list_state);
    
        let mut staged_files = Vec::new();
        for item in self.staged.iter() {
            let style = item.get_style();
            let list_item = ListItem::new(item.path.clone()).style(style);
            staged_files.push(list_item);
        }
        let stagedblock = Block::bordered().title("Staged files [S]").style(block_style);
        let staged_list = List::default()
            .items(staged_files)
            .block(stagedblock)
            .style(Style::new().white())
            .highlight_style(Style::new().bold().bg(ratatui::style::Color::White))
            .direction(ListDirection::BottomToTop);

        frame.render_stateful_widget(staged_list, layout[1], &mut staged_list_state);
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent){
        match key_event.code {
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            KeyCode::Enter => {
                match self.file_state {
                    FilesState::Unstaged => self.add_select_file(),
                    FilesState::Staged => self.unstage_select_file(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn move_up(&mut self) {
        match self.file_state {
            FilesState::None => { }
            FilesState::Staged => {
                if self.selected_staged_index >= self.staged.len() - 1 {
                    return;
                }
                self.selected_staged_index += 1;
            },
            FilesState::Unstaged => {
                if self.selected_unstaged_index >= self.unstaged.len() - 1 {
                    return;
                }
                self.selected_unstaged_index += 1;
            },
        }
    }
    
    fn move_down(&mut self) {
        match self.file_state {
            FilesState::None => { }
            FilesState::Staged => {
                if self.selected_staged_index <= 0 {
                    return;
                }
                self.selected_staged_index -= 1;
            },
            FilesState::Unstaged => {
                if self.selected_unstaged_index <= 0 {
                    return;
                }
                self.selected_unstaged_index -= 1;
            },
        }
    }

    pub fn update(&mut self) {
        let status = git::status();

        self.unstaged.clear();
        self.staged.clear();

        for staged in status.staged {
            self.staged.push(staged);
        }

        for unstaged in status.unstaged {
            self.unstaged.push(unstaged);
        }
    }
    
    pub fn set_sate(&mut self, file_state: FilesState) {
        self.file_state = file_state;
    }
    
    fn add_select_file(&mut self) {
        let selected = self.unstaged.get(self.selected_unstaged_index);
        match selected {
            Some(selected) => git::add(selected.path.to_string()),
            _ => {}
        }
        self.update();
    }
    
    fn unstage_select_file(&mut self) {
        let selected = self.staged.get(self.selected_staged_index);
        match selected {
            Some(selected) => git::unstage(selected.path.to_string()),
            _ => {}
        }
        self.update();
    }

}