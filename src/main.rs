use std::io::{self, Read};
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
    let source = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    rewrite(input, &source, old, new)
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
        assert_eq!(
            run(
                include_str!("../examples/input.txt"),
                &[
                    "amount".to_owned(),
                    "total".to_owned(),
                    "examples/sample.atto".to_owned()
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
                "examples/sample.atto".to_owned()
            ]
        )
        .is_err());
    }
}
