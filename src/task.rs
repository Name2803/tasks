use std::fs;
use std::fs::File;
use std::io::Write;
use serde_json;
use serde::{Serialize, Deserialize};

use crate::tui_terminal;

#[derive(Serialize, Deserialize, Debug)]
pub struct Task {
    pub id: u32,
    pub task: String,
    pub is_done: bool,
    pub is_active: bool,
}


pub fn show_tasks(tasks: &mut Vec<Task>) -> std::io::Result<()> {
    if tasks.is_empty() {
        println!("You don't have any tasks yet.");
    } else {
        for task in tasks.iter() {
            println!("{}\t{}\t{}", task.id, task.task, task.is_done);
        }
    }
    tui_terminal::tui_init(tasks);
    Ok(())
}


pub fn add_task(tasks: &mut Vec<Task>, id: &mut u32) {
    println!();
    println!("Enter a new task:");

    let input: String = crate::io_utils::read_input();

    let task: Task = Task {
        id: *id,
        task: input.trim().to_string(),
        is_done: false,
        is_active: false,
    };

    tasks.push(task);
    println!("Task added with id {}.", *id);
    *id += 1;
}

pub fn delete_task(tasks: &mut Vec<Task>, id: u32) {
    println!("Tasks:\n");
    show_tasks(tasks);
    println!();
    print!("Enter the id of the task you want to delete: ");

    let input: u32 = crate::io_utils::read_u32();

    if input > id {
        println!("Invalid id: this id is greater than any existing task id.");
        return;
    } else {
        for i in 0..tasks.len() {
            if tasks[i].id == input {
                tasks.remove(i);
                println!("Task deleted!");
                return;
            }
        }
        println!("Task not found.");
        return;
    }
}

pub fn task_done(tasks: &mut Vec<Task>, id: u32) {
    println!("Tasks:\n");
    show_tasks(tasks);
    println!();
    print!("Enter the id of the task that is done: ");

    let input: u32 = crate::io_utils::read_u32();

    if input > id {
        println!("Invalid id: this id is greater than any existing task id.");
        return;
    } else {
        for i in 0..tasks.len() {
            if tasks[i].id == input {
                tasks[i].is_done = true;
                println!("Task {} is marked as done.", tasks[i].id);
                return;
            }
        }
        println!("Task not found.");
        return;
    }
}

pub fn task_undone(tasks: &mut Vec<Task>, id: u32) {
    println!("Tasks:\n");
    show_tasks(tasks);
    println!();
    print!("Enter the id of the task that is not done: ");

    let input: u32 = crate::io_utils::read_u32();

    if input > id {
        println!("Invalid id: this id is greater than any existing task id.");
        return;
    } else {
        for i in 0..tasks.len() {
            if tasks[i].id == input {
                tasks[i].is_done = false;
                println!("Task {} is marked as not done.", tasks[i].id);
                return;
            }
        }
        println!("Task not found.");
        return;
    }
}
 
pub fn close_tasks(tasks: &Vec<Task>) -> std::io::Result<()> {
    if tasks.len() == 0{
        println!("tasks is empty");
        return Ok(());
    }
    else{
        let json = serde_json::to_string_pretty(&tasks).unwrap();

        let mut file = File::create("tasks.json")?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

}

pub fn start_tasks(tasks: &mut Vec<Task>, id: &mut u32) -> std::io::Result<()> {
    let data = fs::read_to_string("tasks.json")?;
    *tasks = serde_json::from_str(&data)?;
    *id = tasks[tasks.len()-1].id + 1;
    println!("{:#?}", tasks);
    Ok(())
}