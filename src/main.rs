#[allow(unused_imports)]
use std::io::{self, Write};
use std::str::FromStr;
use std::{fmt::Display, path::Path};

use is_executable::IsExecutable;

#[derive(Debug, PartialEq)]
enum Command {
    Cd,
    Echo,
    Pwd,
    Exit,
    Clear,
    Type,
    Unknown(String),
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let command_str = match self {
            Command::Cd => "cd".to_string(),
            Command::Echo => "echo".to_string(),
            Command::Pwd => "pwd".to_string(),
            Command::Exit => "exit".to_string(),
            Command::Clear => "clear".to_string(),
            Command::Type => "type".to_string(),
            Command::Unknown(s) => s.to_string(),
        };

        write!(f, "{}", command_str)
    }
}

impl FromStr for Command {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "cd" => Ok(Command::Cd),
            "echo" => Ok(Command::Echo),
            "pwd" => Ok(Command::Pwd),
            "exit" => Ok(Command::Exit),
            "clear" => Ok(Command::Clear),
            "type" => Ok(Command::Type),

            _ => Ok(Command::Unknown(s.to_string())),
        }
    }
}

fn is_valid_command(text: &str) -> bool {
    match Command::from_str(text) {
        Ok(Command::Unknown(_)) => false,
        Ok(_) => true,
        Err(_) => false,
    }
}

fn check_path(text: &str) -> Option<String> {
    let path = std::env::var("PATH").unwrap();
    let split_path = path.split(':');
    for path in split_path {
        let full_path = format!("{}/{}", path, text);
        let final_path = Path::new(&full_path);
        // if final_path.exists() && final_path.is_file() {
        if final_path.is_executable() {
            return Some(full_path);
        }
    }
    None
}

fn type_text(text: &str) -> () {
    if is_valid_command(text) {
        println!("{} is a shell builtin", text)
    } else {
        if let Some(path) = check_path(text) {
            println!("{} is {}", text, path);
        } else {
            println!("{}: not found", text)
        }
    }
}
fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let trimmed_input = input.trim();
        let parts = trimmed_input.split_once(char::is_whitespace);

        let (command_text, remainder_text) = match parts {
            Some((cmd, args)) => (cmd, args),
            None => (trimmed_input, ""),
        };

        let command = Command::from_str(command_text).unwrap();
        match command {
            Command::Exit => break,
            Command::Echo => println!("{}", remainder_text),
            Command::Clear => print!("{esc}[2J{esc}[1;1H", esc = 27 as char),
            Command::Type => type_text(remainder_text),
            _ => println!("{}: command not found", command),
        };
    }
}
