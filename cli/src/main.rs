mod input;
use std::io;
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}
fn number<T: std::str::FromStr>(value: &str, line: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("line {line}: invalid number {value}"))
}

fn identifier(s: &str) -> bool {
    if s.len() > 256 {
        return false;
    }
    let mut bytes = s.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn rewrite(input: &str, source: &str, old: &str, new: &str) -> Result<String, String> {
    if !identifier(old) || !identifier(new) {
        return Err("expected ASCII identifiers".into());
    }
    let mut ranges = Vec::new();
    for (line, f) in rows(input) {
        let [a, b] = f.as_slice() else {
            return Err(format!("line {line}: expected START END"));
        };
        let (a, b): (usize, usize) = (number(a, line)?, number(b, line)?);
        let token_byte =
            |byte: &u8| byte.is_ascii_alphanumeric() || *byte == b'_' || !byte.is_ascii();
        if source.get(a..b) != Some(old)
            || a.checked_sub(1)
                .and_then(|i| source.as_bytes().get(i))
                .is_some_and(token_byte)
            || source.as_bytes().get(b).is_some_and(token_byte)
        {
            return Err(format!("line {line}: stale span"));
        }
        ranges.push((a, b));
    }
    if ranges.is_empty() {
        return Err("no occurrence spans supplied".into());
    }
    ranges.sort_unstable();
    if source.len() + ranges.len() * new.len().saturating_sub(old.len()) > 4 * 1024 * 1024 {
        return Err("rename output exceeds 4 MiB".into());
    }
    let mut out = String::new();
    let mut tail = 0;
    for (a, b) in ranges {
        if a < tail {
            return Err("overlapping occurrence spans".into());
        }
        out.push_str(&source[tail..a]);
        out.push_str(new);
        tail = b;
    }
    out.push_str(&source[tail..]);
    Ok(out)
}
fn run(input: &str, args: &[String]) -> Result<String, String> {
    let [old, new, path] = args else {
        return Err("usage: atto-refactor OLD NEW SOURCE".into());
    };
    let source = input::text(
        input::open_file(path).map_err(|e| e.to_string())?,
        1024 * 1024,
    )
    .map_err(|e| format!("{path}: {e}"))?;
    rewrite(input, &source, old, new)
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
        assert_eq!(
            run(
                include_str!("../../examples/input.txt"),
                &[
                    "amount".to_owned(),
                    "total".to_owned(),
                    concat!(env!("CARGO_MANIFEST_DIR"), "/../examples/sample.atto").to_owned()
                ]
            )
            .unwrap(),
            "val total = total;\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run(
            "4 10\n4 10",
            &[
                "amount".to_owned(),
                "total".to_owned(),
                concat!(env!("CARGO_MANIFEST_DIR"), "/../examples/sample.atto").to_owned()
            ]
        )
        .is_err());
    }
}
