use std::collections::HashMap;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("failed to read standard input");

    match score_board(&input) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    }
}

fn score_board(input: &str) -> Result<String, String> {
    let mut scores: HashMap<String, i64> = HashMap::new();

    for (index, raw_line) in input.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let mut parts = line.split_whitespace();
        let name = parts
            .next()
            .ok_or_else(|| format!("line {}: missing participant", index + 1))?;
        let delta = parts
            .next()
            .ok_or_else(|| format!("line {}: missing score", index + 1))?
            .parse::<i64>()
            .map_err(|_| format!("line {}: invalid score", index + 1))?;

        if parts.next().is_some() {
            return Err(format!("line {}: too many fields", index + 1));
        }

        *scores.entry(name.to_owned()).or_insert(0) += delta;
    }

    let mut entries: Vec<(String, i64)> = scores.into_iter().collect();
    entries.sort_by(|(name_a, score_a), (name_b, score_b)| {
        score_b.cmp(score_a).then_with(|| name_a.cmp(name_b))
    });

    Ok(entries
        .into_iter()
        .map(|(name, score)| format!("{name} {score}"))
        .collect::<Vec<_>>()
        .join("\n"))
}

#[cfg(test)]
mod tests {
    use super::score_board;

    #[test]
    fn aggregates_and_sorts_scores() {
        let input = "alice 10\nbob 3\nalice -2\ncarol 8\n";
        let output = score_board(input).expect("expected valid input");
        assert_eq!(output, "alice 8\ncarol 8\nbob 3");
    }

    #[test]
    fn ignores_blank_lines() {
        let input = "\n\nalice 1\n\nbob 2\n";
        let output = score_board(input).expect("expected valid input");
        assert_eq!(output, "bob 2\nalice 1");
    }

    #[test]
    fn rejects_invalid_lines() {
        let err = score_board("alice nope\n").expect_err("expected error");
        assert_eq!(err, "line 1: invalid score");
    }
}
