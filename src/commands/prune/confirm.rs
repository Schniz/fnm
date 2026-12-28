use std::io::Write;

/// Whether `answer` (one line read from stdin) confirms the prompt.
pub fn is_yes(answer: &str) -> bool {
    let answer = answer.trim_end_matches(['\n', '\r']);
    matches!(answer, "y" | "Y" | "yes" | "Yes" | "YES")
}

/// Prints `prompt` to stdout and reads one line from stdin.
/// Returns `false` on EOF or on any answer that isn't a yes.
pub fn ask(prompt: &str) -> bool {
    println!("{prompt}");
    // The answer can still be read if flushing fails.
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    match std::io::stdin().read_line(&mut answer) {
        Ok(0) | Err(_) => false,
        Ok(_) => is_yes(&answer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accepts_yes() {
        for answer in ["y", "Y", "yes", "Yes", "YES", "y\n", "y\r\n", "YES\r\n"] {
            assert!(is_yes(answer), "{answer:?} should be a yes");
        }
    }

    #[test]
    fn test_rejects_anything_else() {
        for answer in [
            "",
            "\n",
            "n",
            "N",
            "no",
            "yy",
            "y ",
            " y",
            "yEs",
            "YeS",
            "yes please",
        ] {
            assert!(!is_yes(answer), "{answer:?} should not be a yes");
        }
    }
}
