use std::{default, process::Command};
use ratatui::style::Style;

pub struct Status {
    pub unstaged: Vec<StatusItem>,
    pub staged: Vec<StatusItem>
}

pub struct StatusItem {
    pub state: StatusState,
    pub path: String
}
impl StatusItem {
    pub fn get_style(&self) -> Style {
        match self.state {
            StatusState::Untracked => Style::new().dark_gray(),
            StatusState::Added => Style::new().green(),
            StatusState::Unknown => Style::new(),
        }
    }
}

pub enum StatusState {
    Unknown,
    Untracked,
    Added
}

pub fn status() -> Status {
    let output = Command::new("git")
        .arg("status")
        .arg("-z")
        .arg("-u")
        .output()
        .expect("Failed to execute command");

    let status = String::from_utf8_lossy(&output.stdout).to_string();
    let mut unstaged = Vec::new();
    let mut staged = Vec::new();
    for line in status.split(char::from(0x00))  {
        let chars: Vec<char> = line.chars().collect();

        if chars.len() == 0 {
            continue;
        }

        let x = chars[0];
        let y = chars[1];
        let path = line.split_at(3).1;

        let state = get_state(x);
        let item = StatusItem { state: state, path: path.to_string()};
        
        match get_state(x) {
            StatusState::Added => staged.push(item),
            StatusState::Untracked |
            StatusState::Unknown => unstaged.push(item),
        }
    }
    Status { staged: staged, unstaged: unstaged }
}

fn get_state(code: char) -> StatusState {
    match code {
        '?' => StatusState::Untracked,
        'A' => StatusState::Added,
        _ => StatusState::Unknown,
    }
}