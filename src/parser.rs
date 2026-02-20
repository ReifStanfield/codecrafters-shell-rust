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

pub fn parse_redirs(tokens: Vec<String>) -> Result<ParsedCmd, CmdParseError> {
    let mut argv = Vec::new();
    let mut stdout = None;
    let mut i = 0;

    while i < tokens.len() {
        match tokens[i].as_str() {
            ">" | "1>" | ">>" => {
                let mode = if tokens[i] == ">>" {
                    RedirMode::Append
                } else {
                    RedirMode::Truncate
                };
                let Some(target) = tokens.get(i+1) else {
                    return Err(CmdParseError::MissingTarget);
                };
                stdout = Some((tokens[i].clone(), mode));
                i += 2;
            },
            _ => {
                argv.push(tokens[i].clone());
                i += 1;
            }
        }
    }
    Ok(ParsedCmd { argv, stdout })

}