mod input;
use std::io;
use std::process::ExitCode;

fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut out = String::from("# Public API\n\n");
    let mut comment = Vec::new();
    let mut block_depth = 0usize;
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        let already_in_block = block_depth != 0;
        if already_in_block || line.starts_with("/*") {
            let bytes = line.as_bytes();
            let mut pos = 0;
            while pos + 1 < bytes.len() {
                match &bytes[pos..pos + 2] {
                    b"/*" => {
                        block_depth += 1;
                        pos += 2;
                    }
                    b"*/" if block_depth > 0 => {
                        block_depth -= 1;
                        pos += 2;
                        if block_depth == 0 {
                            break;
                        }
                    }
                    _ => pos += 1,
                }
            }
            comment.clear();
            continue;
        }
        if let Some(doc) = line.strip_prefix("///") {
            comment.push(doc.trim());
            continue;
        }
        if let Some(rest) = line.strip_prefix("pub fnc ") {
            let signature = line
                .split_once('{')
                .map_or(line, |(head, _)| head.trim_end());
            let name = rest
                .split_once('(')
                .map(|(name, _)| name.trim())
                .filter(|name| {
                    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                })
                .ok_or_else(|| {
                    format!("line {}: missing function name or opening paren", index + 1)
                })?;
            if !signature.contains(')') || signature.contains('`') {
                return Err(format!("line {}: unsupported signature", index + 1));
            }
            out.push_str(&format!("## {name}\n\n```atto\n{signature}\n```\n\n"));
            for line in &comment {
                out.push_str(line);
                out.push('\n')
            }
            if !comment.is_empty() {
                out.push('\n')
            }
        }
        comment.clear();
    }
    if block_depth != 0 {
        return Err("unterminated block comment".into());
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(run(include_str!("../examples/input.txt"), &[]).unwrap(), "# Public API\n\n## add\n\n```atto\npub fnc add(int x, int y): int\n```\n\nAdd two amounts.\n\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("pub fnc render(", &[]).is_err());
    }
}
