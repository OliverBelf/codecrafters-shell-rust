use std::fmt::Display;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Command {
    Cd,
    Echo,
    Pwd,
    Exit,
    Clear,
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

            _ => Ok(Command::Unknown(s.to_string())),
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
            _ => println!("{}: command not found", command),
        };
    }
}
