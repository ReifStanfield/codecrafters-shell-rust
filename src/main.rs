mod builtins;
use std::env;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let args: Vec<_> = command.split_whitespace().collect();
        let builtin_commands = ["exit", "type", "echo"];
        match args[0] {
            "exit" => return,
            "type" => if builtin_commands.contains(&args[1]) {
                println!("{} is a shell builtin", args[1]);
            }
                else {
                    match builtins::r#type::type_fn(args[1]) {
                        Some(path) => println!("{} is {}", args[1], path.display()),
                        None => println!("{} not found", args[1])
                        }
                    }
            "echo" => println!("{}", args[1..].join(" ")),
            _ =>
                println!("{}: command not found", command.trim()),
        }
    }
}
