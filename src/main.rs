use std::io;

use crossterm::event::{self, Event, KeyEventKind};
use ratatui::{DefaultTerminal};

use crate::app::App;

mod git;
mod app;
mod files;

fn main() -> io::Result<()>{
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {

    let mut app = App::new();

    app.init();

    while !app.exit {
        draw(terminal, &app)?;
        handle_events(&mut app)?;
    }
    Ok(()) 
}

fn draw(terminal: &mut DefaultTerminal, app: &App) ->  io::Result<()>{
    terminal.draw(|frame| app.draw(frame))?;
    Ok(())
}

fn handle_events(app: &mut App) -> io::Result<()> {
    match event::read()? {
        Event::Key(key_event) => handle_key_event(app, key_event),
        _ => {}
    };
    Ok(())
}

fn handle_key_event(app: &mut App, key_event: event::KeyEvent) {
    match key_event.kind {
        KeyEventKind::Press => app.handle_key_event(key_event),
        _ => {}
    }
}