mod builtins;
use crate::ParseError::{TrailingBackslash, UnclosedDoubleQuote, UnclosedSingleQuote};
use std::io::{self, Write};
use std::mem::take;
use std::os::unix::process::CommandExt;
use std::process::Command;

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let args = match parse_input(&command) {
            Ok(args) => args,
            Err(e) => {
                eprintln!("Parse error: {:?}", e);
                continue;
            }
        };
        if args.is_empty() {
            continue;
        }
        let exe_path = builtins::check_path(&args[0]);
        let builtin_commands = ["exit", "type", "echo", "pwd", "cd"];
        match args[0].as_str() {
            "exit" => return,
            "type" => {
                let Some(target) = args.get(1) else {
                    eprintln!("Type argument not found");
                    continue;
                };
                if builtin_commands.contains(&target.as_str()) {
                    println!("{} is a shell builtin", target);
                } else if let Some(path) = builtins::check_path(target) {
                    println!("{} is {}", target, path.display());
                } else {
                    println!("{} not found", target);
                }
            }
            "cd" => {
                builtins::cd::cd_fn(&args[1..]);
            }
            "pwd" => match builtins::pwd_fn() {
                Ok(path) => {
                    println!("{}", path.display());
                }
                Err(_) => {
                    println!("Could not find current path!");
                }
            },
            "echo" => println!("{}", args[1..].join(" ")),
            _ => {
                if let Some(exe_path) = exe_path {
                    let cmd_args = args.get(1..).unwrap_or(&[]);
                    Command::new(&exe_path)
                        .arg0(&args[0])
                        .args(cmd_args)
                        .status()
                        .unwrap();
                } else {
                    println!("{}: command not found", args[0])
                }
            }
        }
    }
}
#[derive(Debug)]
pub enum ParseError {
    UnclosedSingleQuote,
    UnclosedDoubleQuote,
    TrailingBackslash,
}
fn parse_input(prompt: &str) -> Result<Vec<String>, ParseError> {
    enum State {
        Unquoted,
        Quoted,
        DoubleQuoted,
    }
    let mut state = State::Unquoted;
    let mut result: Vec<String> = Vec::new();
    let mut curr = String::new();
    let mut chars = prompt.chars().peekable();
    while let Some(ch) = chars.next() {
        match state {
            State::Unquoted => match ch {
                c if c.is_whitespace() => {
                    if !curr.is_empty() {
                        result.push(take(&mut curr));
                    }
                }
                '\'' => state = State::Quoted,
                '"' => state = State::DoubleQuoted,
                '\\' => {
                    if let Some(c) = chars.next() {
                        curr.push(c);
                    } else {
                        return Err(TrailingBackslash);
                    }
                }
                _ => curr.push(ch),
            },
            State::Quoted => match ch {
                '\'' => state = State::Unquoted,
                _ => curr.push(ch),
            },
            State::DoubleQuoted => match ch {
                '"' => state = State::Unquoted,
                '\\' => match chars.peek().copied() {
                    Some('"') | Some('\\') => curr.push(chars.next().unwrap()),
                    Some('\n') => {
                        chars.next();
                    }
                    Some(other) => {
                        curr.push(other);
                        chars.next();
                    }
                    None => return Err(TrailingBackslash),
                },
                _ => curr.push(ch),
            },
        }
    }
    match state {
        State::DoubleQuoted => return Err(UnclosedDoubleQuote),
        State::Quoted => return Err(UnclosedSingleQuote),
        State::Unquoted => {}
    }
    if !curr.is_empty() {
        result.push(curr);
    }
    Ok(result)
}
