use std::io;
use crossterm::{event::KeyEventKind, terminal, 
    event::KeyCode};
use ratatui::{DefaultTerminal, Frame, 
    layout::{Constraint, Layout, Rect}, 
    style::{Style, Stylize, Color}, 
    symbols::border, 
    text::{Line, Text}, 
    widgets::{Block, Gauge, Widget, Cell, Row, Table}};

use crate::task::Task;

pub fn tui_init(tasks: &mut Vec<Task>) -> io::Result<()> {
    let mut terminal = ratatui::init();

    let mut app = App{
        exit: false,
        tasks,
    };

    let app_result = app.run(&mut terminal);

    ratatui::restore();
    Ok(())
}


pub struct App<'a> {
    exit: bool,
    tasks: &'a mut Vec<Task>,
}


impl<'a> App<'a> {
    fn run (&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            match crossterm::event::read()? {
                crossterm::event::Event::Key(key_event) => self.handle_key_event(key_event)?,
                _ => {}
            }
            terminal.draw(|frame| self.draw(frame))?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_key_event(&mut self, key_event: crossterm::event::KeyEvent) -> io::Result<()> {
        if key_event.kind == KeyEventKind::Press && key_event.code == KeyCode::Char('q') {
            self.exit = true;
        }
        Ok(())
    }
}

impl<'a> Widget for &App<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized, 
        {
            let vertical_layout = Layout::vertical(
                [Constraint::Percentage(10),
                            Constraint::Percentage(80),
                            Constraint::Percentage(10)]
                        );
            let [title_area, gauge_area, event_area] = vertical_layout.areas(area);
            
            //self.exit = true;
            // Render a title in the top of the layout
            
            let instracturctions = Line::from(vec![
                " Quite ".into(),
                "<Q> ".blue().bold()
                ])
                .centered();
            Line::from(instracturctions)
                .render(event_area, buf);

            let mut r_tasks: Vec<Row> = Vec::new();


            for task in self.tasks.iter() {
                r_tasks.push(Row::new(vec![
                          Cell::from(task.task.clone()).style(Style::default().fg(Color::White))
                ]));
            }

            let task_table = Table::new(
                    r_tasks,
                    [Constraint::Percentage(100)],
                )
                .block(
                    Block::bordered()
                .title("Task_table")
                .title_bottom(Line::from("bottom").centered()),
                );
            
            task_table.render(
                Rect { x: gauge_area.left(),
                            y: gauge_area.top(),
                            width: gauge_area.width,
                            height: (self.tasks.len() as u16) + 1}, buf);
        }
}