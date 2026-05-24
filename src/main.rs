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
    Unknown(String),
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let command_str = match self {
            Command::Cd => "cd".to_string(),
            Command::Echo => "echo".to_string(),
            Command::Pwd => "pwd".to_string(),
            Command::Exit => "exit".to_string(),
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
        let command = Command::from_str(trimmed_input).unwrap();

        match command {
            Command::Exit => break,
            _ => println!("{}: command not found", command),
        };
    }
}
