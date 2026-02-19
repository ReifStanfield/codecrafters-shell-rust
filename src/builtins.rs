    use std::env;
    use std::path::PathBuf;
    pub fn type_fn(identifier: &str) -> Option<PathBuf> {
       env::var_os("PATH").and_then(|paths| {
           env::split_paths(&paths).
               find_map(|path| {
                   let full_path = path.join(identifier);
                   if full_path.is_file() {
                       Some(full_path)
                   }
                   else {
                       None
                   }
               })
       })
   }
