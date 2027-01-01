//! What:
//!  Source sentinel checks for the live TypeScript base image module.
//! Why:
//!  While `native-test-base.ts` lives the TypeScript test reads its source;
//!  the Rust guard keeps those markers visible and refuses a hardcoded nightly date
//!  until the runtime marker-lock case replaces the source assertion.

/// Return only the code portions of a TypeScript text,
/// dropping comments.
pub fn typescript_code_text(text: &str) -> String {
    let mut code_lines: Vec<String> = Vec::new();
    let mut inside_block_comment: bool = false;
    for line in text.split('\n') {
        let mut remaining: &str = line;
        let mut kept: String = String::new();
        loop {
            if inside_block_comment {
                match remaining.find("*/") {
                    Some(end_index) => {
                        remaining = &remaining[end_index + 2..];
                        inside_block_comment = false;
                    }
                    None => break,
                }
            } else {
                let block_start: Option<usize> = remaining.find("/*");
                let line_start: Option<usize> = remaining.find("//");
                match (block_start, line_start) {
                    (Some(block_index), Some(line_index)) if line_index < block_index => {
                        kept.push_str(&remaining[..line_index]);
                        break;
                    }
                    (Some(block_index), _) => {
                        kept.push_str(&remaining[..block_index]);
                        remaining = &remaining[block_index + 2..];
                        inside_block_comment = true;
                    }
                    (None, Some(line_index)) => {
                        kept.push_str(&remaining[..line_index]);
                        break;
                    }
                    (None, None) => {
                        kept.push_str(remaining);
                        break;
                    }
                }
            }
        }
        code_lines.push(kept);
    }
    return code_lines.join("\n");
}

/// Problems a module source has against the required markers and date token.
pub fn source_sentinel_problems(
    text: &str,
    required_substrings: &[String],
    forbidden_code_token: &str,
) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    for required in required_substrings {
        if !text.contains(required.as_str()) {
            problems.push(format!("no {required} in module"));
        }
    }
    let code_text: String = typescript_code_text(text);
    if code_text.contains(forbidden_code_token) {
        problems.push(format!(
            "date literal {forbidden_code_token} in module code"
        ));
    }
    return problems;
}
