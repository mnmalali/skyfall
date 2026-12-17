use std::io::{self, Write};

use std::process::Command;

fn prompt(label: &str) -> io::Result<String> {
    print!("{label}");
    io::stdout().flush()?;
    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    Ok(value.trim().to_owned())
}

pub fn run() -> io::Result<()> {
    println!("Skyfall for Windows\n");
    loop {
        let app = prompt("Open the target app and enter its process name (Enter to exit): ")?;
        if app.is_empty() {
            return Ok(());
        }
        let task = prompt("Type a task, or enter /voice to dictate: ")?;
        #[cfg(windows)]
        let task = if task == "/voice" {
            match super::voice::dictate() {
                Ok(words) if !words.trim().is_empty() => {
                    println!("Heard: {words}");
                    words
                }
                Ok(_) => {
                    println!("No speech recognized.");
                    continue;
                }
                Err(error) => {
                    eprintln!("Windows dictation unavailable: {error}");
                    continue;
                }
            }
        } else {
            task
        };
        if task.is_empty() {
            continue;
        }
        println!("Skyfall will share the selected app's windows and text with your configured planner.");
        println!("Run permits typing and clicking inside {app}. Press Esc twice to stop.");
        let mode = match prompt("Run, preview, or cancel? ")?.to_lowercase().as_str() {
            "run" => "background",
            "preview" => "dry-run",
            _ => continue,
        };
        let status = Command::new(std::env::current_exe()?)
            .args(["--mode", mode, "--private", &app, "--text", &task])
            .env("SKYFALL_REQUIRE_OWNER", "1")
            .status()?;
        if !status.success() {
            eprintln!("Skyfall stopped ({status}).");
        }
    }
}
