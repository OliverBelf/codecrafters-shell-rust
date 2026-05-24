#[allow(unused_imports)]
use std::io::{self, Write};
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Command {
    Cd,
    Echo,
    Pwd,
    Unknown,
}

impl FromStr for Command {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "cd" => Ok(Command::Cd),
            "echo" => Ok(Command::Echo),
            "pwd" => Ok(Command::Pwd),
            _ => Ok(Command::Unknown),
        }
    }
}
fn main() {
    print!("$ ");
    io::stdout().flush().unwrap();
    let mut command = String::new();
    io::stdin().read_line(&mut command).unwrap();

    match command {
        _ => println!("{}: command not found", command.trim()),
    };
}
