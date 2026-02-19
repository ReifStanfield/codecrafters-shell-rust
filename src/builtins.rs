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