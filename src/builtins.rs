        use std::{env, io };
        use std::os::unix::fs::PermissionsExt;
        use std::path::PathBuf;

        pub fn is_executable(path: &PathBuf) -> bool {
            match path.metadata() {
                Ok(metadata) => {
                    let mode = metadata.permissions().mode();
                    mode & 0o111 != 0
                },
                Err(_) => false
            }
        }
        pub fn check_path(identifier: &str) -> Option<PathBuf> {
            env::var_os("PATH").and_then(|paths| {
                env::split_paths(&paths).
                    find_map(|path| {
                        let full_path = path.join(identifier);
                        if full_path.is_file() && is_executable(&full_path) {
                            Some(full_path)
                        } else {
                            None
                        }
                    })
            })
        }
        pub fn pwd_fn() -> Result<PathBuf, io::Error> {
            env::current_dir()
        }

        pub mod cd {
            use std::env;
            use std::env::home_dir;
            use std::path::PathBuf;

            pub fn cd_fn(args: &[String]) {
                let target = match args.get(0).map(String::as_str) {
                    None | Some("~") => {
                        env::var("HOME")
                            .map(PathBuf::from)
                            .unwrap_or_else(|_| PathBuf::from("/"))
                    }

                    Some(path) if path.starts_with("~/") => {
                        let home = env::var("HOME")
                            .map(PathBuf::from)
                            .unwrap_or_else(|_| PathBuf::from("/"));

                        home.join(&path[2..])
                    }

                    Some(path) => PathBuf::from(path),
                };

                if let Err(_) = env::set_current_dir(&target) {
                    eprintln!("cd: {}: No such file or directory", target.display());
                }
            }
        }