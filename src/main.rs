#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::exit;

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let args: Vec<_> = command.split_whitespace().collect();
        match args[0] {
            "exit" => return,
            "echo" => println!("{}", args[1..].join(" ")),
            _ =>
                println!("{}: command not found", command.trim()),
        }
    }
}
