
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::{env, fs, io};
use std::env::{current_dir, set_current_dir};
use std::fs::OpenOptions;
use std::io::Write;
use std::mem::take;
use std::os::unix::prelude::CommandExt;
use std::process::Command;

pub struct Output {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit: bool,
}

impl Output {
    pub fn new() -> Self {
        Self {
            stdout: vec![],
            stderr: vec![],
            exit: false,
        }
    }
    pub fn exit() -> Self {
        Self {
            exit: true,
            ..Self::new()
        }
    }
    pub fn out(string: impl AsRef<[u8]>) -> Self {
        Self {
            stdout: string.as_ref().to_vec(),
            ..Self::new()
        }
    }
    pub fn err(string: impl AsRef<[u8]>) -> Self {
        Self {
            stderr: string.as_ref().to_vec(),
            ..Self::new()
        }
    }

}

pub fn execute(args: &[&str]) -> Output {
    match args {
        [] => Output::new(),
        [head @ .., (">>" | "1>>"), path] => {
            let mut output = execute(head);

            if let Ok(mut f) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = f.write_all(&take(&mut output.stdout));
            }

            output
        }
        [head @ .., (">" | "1>"), path] => {
            let mut output = execute(head);

            if let Ok(mut f) = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(path)
            {
                let _ = f.write_all(&take(&mut output.stdout));
            }

            output
        }
        [head @ .., "2>>", path] => {
            let mut output = execute(head);

            if let Ok(mut f) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = f.write_all(&take(&mut output.stderr));
            }

            output
        }
        [head @ ..,"2>", path] => {
            let mut output = execute(head);

            if let Ok(mut f) = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(path)
            {
                let _ = f.write_all(&take(&mut output.stderr));
            }

            output
        }
        ["exit"] | ["exit", "0"] => Output::exit(),
        ["pwd"] => {
            match current_dir() {
                Ok(dir) => Output::out(format!("{}\n", dir.display())),
                Err(e) => Output::err(format!("pwd: {}", e)),
            }
        }
        ["cd", path] => {
            let target = if *path == "~" {
                std::env::var("HOME").unwrap_or_else(|_| "/".to_string())
            } else {
                path.to_string()
            };
            match set_current_dir(&target) {
                    Ok(path) => Output::new(),
                    Err(_) => Output::err(format!("cd: {}: No such file or directory\n", path)),
                }
            }
        ["cd"] => {
            match set_current_dir(env::var("HOME").unwrap_or_else(|_| "/".to_string())) {
                Ok(path) => Output::new(),
                Err(_) => Output::err(format!("cd: {}: No such file or directory", env::var("HOME").unwrap_or_else(|_| "/".to_string()))),
            }
        }
        ["type", target] => {
            let builtins = ["type", "cd", "pwd", "echo", "exit"];
            if builtins.contains(target) {
                Output::out(format!("{} is a shell builtin\n", target))
            } else if let Some(t) = check_path(target) {
                Output::out(format!("{} is {}\n", target, t.display()))
            } else {
                Output::err(format!("{} not found\n", target))
            }
        }
        [cmd, rest @ ..] => {
            if let Some(exe_path) = check_path(cmd) {
                match Command::new(exe_path).arg0(cmd).args(rest).output() {
                    Ok(p) => Output { stdout: p.stdout, stderr: p.stderr, exit: false },
                    Err(e) => Output::err(format!("{}: {} \n",cmd, e)),
                }
                } else {
                Output::err(format!("{}: command not found\n", cmd))
            }
        }
        }
    }

pub fn is_executable(path: &PathBuf) -> bool {
    match path.metadata() {
        Ok(metadata) => {
            let mode = metadata.permissions().mode();
            mode & 0o111 != 0
        }
        Err(_) => false,
    }
}
pub fn check_path(identifier: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|paths| {
        env::split_paths(&paths).find_map(|path| {
            let full_path = path.join(identifier);
            if full_path.is_file() && is_executable(&full_path) {
                Some(full_path)
            } else {
                None
            }
        })
    })
}
