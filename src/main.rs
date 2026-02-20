mod builtins;
use crate::ParseError::{TrailingBackslash, UnclosedDoubleQuote, UnclosedSingleQuote};
use std::io::{self, Write};
use std::mem::take;
use crate::builtins::execute;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let tokens = input_tokenizer(&command).unwrap();
        let argv: Vec<&str> = tokens.iter().map(|s| s.as_str()).collect();

        let output = execute(&argv);

        use std::io::Write;
        io::stdout().write_all(&output.stdout).ok();
        io::stderr().write_all(&output.stderr).ok();

        if output.exit { break; }
    }
}
#[derive(Debug)]
pub enum ParseError {
    UnclosedSingleQuote,
    UnclosedDoubleQuote,
    TrailingBackslash,
}
fn input_tokenizer(prompt: &str) -> Result<Vec<String>, ParseError> {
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
                '>' =>
                    {
                        if !curr.is_empty() {
                            result.push(take(&mut curr));
                        }
                        if matches!(chars.peek(), Some('>')) {
                            chars.next();
                            result.push(">>".to_string())
                        }
                        else {
                            result.push(">".to_string());
                        }
                    }
                '1' => {
                    if matches!(chars.peek(), Some('>')) {
                        if !curr.is_empty() {
                            result.push(take(&mut curr));
                        }
                        chars.next();
                        if matches!(chars.peek(), Some('>')) {
                            chars.next();
                            result.push("1>>".to_string())
                        } else {
                            result.push("1>".to_string());
                        }
                    } else {
                        // Normal '1' character
                        curr.push('1');
                    }
                }
                '2' => {
                    if matches!(chars.peek(), Some('>')) {
                        if !curr.is_empty() {
                            result.push(take(&mut curr));
                        }
                        chars.next();
                        if matches!(chars.peek(), Some('>')) {
                            chars.next();
                            result.push("2>>".to_string())
                        } else {
                            result.push("2>".to_string());
                        }
                    } else {
                        // Normal '2' character
                        curr.push('2');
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

