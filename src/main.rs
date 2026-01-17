//use core::task;


mod task;
mod menu;
mod io_utils;

use task::*;
use menu::print_menu;

fn main() {
    /*println!(
        "Список задач: {} и {}",
        "\x1b[1;32mготово\x1b[0m",
        "\x1b[31mне готово\x1b[0m"
    );
    return;*/

    let mut tasks: Vec<Task> = Vec::new();
    let mut id: u32 = 3;

    if let Err(e) = start_tasks(&mut tasks, &mut id) {
        eprintln!("Failed to read tasks: {}", e);
    }

    loop {
        print_menu();

        let command: String = io_utils::read_input();
        
        // check which function we need to call
        match command.trim() {
            "show"  => show_tasks(&tasks),
            "add"   => add_task(&mut tasks, &mut id),
            "del"   => delete_task(&mut tasks, id),
            "done"  => task_done(&mut tasks, id),
            "udon"  => task_undone(&mut tasks, id),
            "end"   => {
                if let Err(e) = close_tasks(&tasks) {
                    eprintln!("Failed to save tasks: {}", e);
                }
                break;
            }
            _       => println!("Unknown command!\nTry again:")
        }
    }
}
