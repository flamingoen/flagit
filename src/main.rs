use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame, layout::{Constraint, Direction, Layout}, style::{Color, Style}, widgets::{Block, Borders, Paragraph}
};
use crate::{staged_widget::StagedWidget, unstaged_Widget::UnstagedWidget};

mod unstaged_Widget;
mod git;
mod staged_widget;

fn main()  -> io::Result<()>{
    let terminal = ratatui::init();
    let app = App::new();
    let app_result = app.run(terminal);
    ratatui::restore();
    if app_result.is_err() {
        panic!("error");
    }
    app_result
}

pub struct App {
    exit: bool,
    unstaged_widget: UnstagedWidget,
    staged_widget: StagedWidget
}

impl App {
    /// runs the application's main loop until the user quits
    pub fn run(mut self, mut terminal: DefaultTerminal) -> io::Result<()> {
        self.init();
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn new() -> Self {
        let status = git::status();
        Self 
        { 
            exit: false,
            unstaged_widget: UnstagedWidget::new(status.unstaged),
            staged_widget: StagedWidget::new(status.staged)
        }
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event);
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('u') => { 
                self.reset_active();
                self.unstaged_widget.active = true;
            }
            KeyCode::Char('s') => { 
                self.reset_active();
                self.staged_widget.active = true;
            }
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
    
    fn draw(&self, frame: &mut Frame<'_>) {
        let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Min(0),
            Constraint::Min(0),
        ])
        .split(frame.area());

        self.unstaged_widget.draw(frame, layout[0]);
        self.staged_widget.draw(frame, layout[1]);
    }
    
    fn init(&self) {
        git::status();
    }
    
    fn reset_active(&mut self) {
        self.unstaged_widget.active = false;
        self.staged_widget.active = false;
    }
}