        use std::{env, io, os};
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
            use std::path::PathBuf;

            pub fn cd_fn(new_path: PathBuf) {
               match env::current_dir() {
                   Ok(curr_path) => {
                       match env::set_current_dir(&new_path) {
                           Ok(_) => {
                              return;
                           }
                           Err(_) => {
                               println!("cd: {}: No such file or directory", &new_path.display());
                            return;
                           }
                       }
                   },
                   Err(_) => println!("Could not get current directory!")
               }
            }
        }