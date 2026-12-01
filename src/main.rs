use std::io::{self, Read};
use std::process::ExitCode;

fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut out = String::from("# Public API\n\n");
    let mut comment = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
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
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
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
