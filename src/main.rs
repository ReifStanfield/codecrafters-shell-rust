mod builtins;
use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let args: Vec<_> = command.split_whitespace().collect();
        let exe_path = builtins::check_path(&args[0]);
        let builtin_commands = ["exit", "type", "echo", "pwd", "cd"];
        match args[0] {
            "exit" => return,
            "type" => if builtin_commands.contains(&args[1]) {
                println!("{} is a shell builtin", args[1]);
            }
                else {
                    match builtins::check_path(args[1]) {
                        Some(path) => println!("{} is {}", args[1], path.display()),
                        None => println!("{} not found", args[1])
                        }
                    }
            "cd" => {
                builtins::cd::cd_fn(PathBuf::from(args[1]));
            }
            "pwd" => {
                match builtins::pwd_fn() {
                    Ok(path) => {
                        println!("{}", path.display());
                    }
                    Err(_) => {
                        println!("Could not find current path!");
                    }

                }
            }
            "echo" => println!("{}", args[1..].join(" ")),
            _ => {
                if let Some(exe_path) = exe_path {
                    let cmd_args = args.get(1..).unwrap_or(&[]);
                    Command::new(&exe_path).arg0(&args[0]).args(cmd_args).status().unwrap();
                }
                else {
                    println!("{}: command not found", args[0])
                }
            }
        }
    }
}
