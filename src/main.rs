use serde_json;
use std::fs;
use std::io::{self, Write};
fn main() {
    print_todo();

    let mut tasks: Vec<String> = match load_from_file("save.json") {
        Ok(value) => {
            println!("Loaded {} tasks.", value.len());
            value
        }
        Err(_) => Vec::new(),
    };

    take_input(&mut tasks);
}

fn print_todo() {
    println!(
        " \n\n
     __________      ________               ___________        ________
    |____  ____|    /        \\              ||         \\      /        \\
         ||        |    __    |             ||    __    |    |    __    |
         ||        |   |  |   |    ______   ||   |  |   |    |   |  |   |
         ||        |   |__|   |             ||   |__|   |    |   |__|   |
         ||        |          |             ||          |    |          |
         ||         \\________/              ||_________/      \\________/
    Commands: adda <task>, list, quit\n\n
    "
    );
}

fn take_input(tasks: &mut Vec<String>) {
    loop {
        print!("- ");
        io::stdout().flush().unwrap();
        let mut input: String = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let trimmed_input = input.trim();

        if trimmed_input.starts_with("adda ") {
            tasks.push(trimmed_input[5..].to_string());
        } else if trimmed_input == "list" {
            write_output(tasks);
        } else if trimmed_input == "quit" {
            println!("Saving your tasks...");
            match save_to_file(tasks, "save.json") {
                Ok(_) => {
                    println!("Success!");
                    break;
                }

                Err(e) => {
                    println!("Error saving files!\n{e}");
                }
            }
        } else {
            println!("Unknown command!");
        }
    }
}

fn save_to_file(tasks: &mut Vec<String>, filename: &str) -> io::Result<()> {
    let json_data = serde_json::to_string_pretty(tasks)?;
    fs::write(filename, json_data)?;
    Ok(())
}

fn load_from_file(filename: &str) -> io::Result<Vec<String>> {
    let json_data = fs::read_to_string(filename).unwrap_or_default();
    if json_data.is_empty() {
        return Ok(Vec::new());
    }
    let tasks: Vec<String> = serde_json::from_str(&json_data)?;
    Ok(tasks)
}

fn write_output(tasks: &[String]) {
    for x in tasks {
        println!("+ {x}");
    }
}
