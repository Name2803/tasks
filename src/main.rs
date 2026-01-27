use task::*;
use menu::print_menu;
use std::io;

use crossterm::{event::KeyEventKind, terminal, 
    event::KeyCode};
use ratatui::{DefaultTerminal, Frame, 
    layout::{Constraint, Layout, Rect}, 
    style::{Style, Stylize, Color}, 
    symbols::border, 
    text::{Line, Text}, 
    widgets::{Block, Gauge, Widget, Cell, Row, Table}};


mod task;
mod menu;
mod io_utils;
mod tui_terminal;


fn main() {

    //tui_terminal::tui_init();
    


    let mut tasks: Vec<Task> = Vec::new();
    let mut id: u32 = 3;

    if let Err(e) = start_tasks(&mut tasks, &mut id) {
        eprintln!("Failed to read tasks: {}", e);
    }
    else {
        for task in tasks.iter() {
            println!("{}", task.task);
        }
    }
    show_tasks(&mut tasks);
}
