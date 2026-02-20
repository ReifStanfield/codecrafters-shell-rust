pub enum RedirMode {
    Truncate,
    Append,
}

pub struct ParsedCmd {
    pub argv: Vec<String>,
    pub stdout: Option<(String, RedirMode)>,
}

#[derive(Debug)]
pub enum CmdParseError {
    MissingTarget
}
