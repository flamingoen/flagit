use crossterm::event::{ KeyCode, KeyEvent};
use ratatui::{Frame};

use crate::{files::{Files, FilesState}};

pub struct App {
    pub exit: bool,
    files: Files,
}

impl  App {

    pub fn init(&mut self) {
        self.files.update();
    }

    pub fn new() -> Self {
        Self 
        { 
            exit: false,
            files: Files::new(),
        }
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('u') => self.files.set_sate(FilesState::Unstaged),
            KeyCode::Char('s') => self.files.set_sate(FilesState::Staged),
            KeyCode::Esc => self.files.set_sate(FilesState::None),
            _ => {}
        }
        self.files.handle_key_event(key_event);
    }

    fn exit(&mut self) {
        self.exit = true;
    }
    
    pub fn draw(&self, frame: &mut Frame<'_>) {
        self.files.draw(frame, frame.area());
    }
}