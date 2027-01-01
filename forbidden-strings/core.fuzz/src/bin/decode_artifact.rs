// What:  decode a libFuzzer artifact back into the structured input its target consumed,
//        so a crash/OOM reproducer can be read as the pattern or ruleset for diagnosis.
// Why:   the structured generators turn fuzzer bytes into `PatternAndContent` or
//        `RulesetAndBuffer`; the same bytes decode differently through each generator, so
//        the caller naming the generator is what keeps a line_matches artifact from
//        printing a pattern pair that never existed.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

use arbitrary::{
    Arbitrary,
    Unstructured,
};
// What:     `use anyhow::{Context, Result};` imports helpers for adding messages to
//           fallible operations and returning one application error type.
// Why:      The decoder should report missing arguments or unreadable artifacts
//           without panicking.
use anyhow::{
    Context,
    Result,
    anyhow,
};
use forbidden_regex_fuzz::generators::{
    PatternAndContent,
    RulesetAndBuffer,
};

// What:  the two structured generators a libFuzzer target can feed.
// Why:   a decoder must know which generator made the artifact; the bytes carry no tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArtifactKind {
    // What:  the single pattern plus content line of the roundtrip and differential targets.
    // Why:   those targets feed `PatternAndContent::arbitrary_take_rest`.
    PatternAndContent,
    // What:  the ruleset, buffer and starts array of the line-matches and boolean-face targets.
    // Why:   those targets feed `RulesetAndBuffer::arbitrary_take_rest`.
    RulesetAndBuffer,
}

// What:  translates the caller's generator argument into one of the two kinds.
// Why:   an unknown word must fail with both accepted names instead of silently using one.
fn kind_from_argument(word: &str) -> Result<ArtifactKind> {
    match word {
        "pattern-and-content" => return Ok(ArtifactKind::PatternAndContent),
        "ruleset-and-buffer" => return Ok(ArtifactKind::RulesetAndBuffer),
        other => {
            return Err(anyhow!(
                "unknown generator {other:?}; expected pattern-and-content or ruleset-and-buffer"
            ));
        }
    }
}

// What:  decodes artifact bytes as the chosen generator and returns the lines to print.
// Why:   one function holds the generator choice, so the binary and its tests exercise the
//        same path and a wrong kind can never pass newly as the other generator's input.
fn decode_lines(
    kind: ArtifactKind,
    bytes: &[u8],
) -> std::result::Result<Vec<String>, arbitrary::Error> {
    // libfuzzer-sys feeds the whole input via arbitrary_take_rest; match that here.
    let unstructured = Unstructured::new(bytes);
    match kind {
        ArtifactKind::PatternAndContent => {
            match PatternAndContent::arbitrary_take_rest(unstructured) {
                Ok(parsed) => {
                    let lines = vec![
                        format!("uses_algebra: {}", parsed.pattern.uses_algebra),
                        format!("pattern_len: {}", parsed.pattern.text.len()),
                        format!("content_len: {}", parsed.content.len()),
                        format!("pattern: {:?}", parsed.pattern.text),
                    ];
                    // What:  the success variant of the outer `Result`, carrying the lines.
                    // Why:   the caller prints these lines and reports success.
                    return Ok(lines);
                }
                Err(error) => {
                    // What:  the failure variant of the generator's `Result`, carrying the
                    //        arbitrary decode error.
                    // Why:   the caller prints it as the decode failure of this artifact.
                    return Err(error);
                }
            }
        }
        ArtifactKind::RulesetAndBuffer => {
            match RulesetAndBuffer::arbitrary_take_rest(unstructured) {
                Ok(parsed) => {
                    let lines = vec![
                        format!("patterns_count: {}", parsed.patterns.len()),
                        format!("patterns: {:?}", parsed.patterns),
                        format!("buf_len: {}", parsed.buf.len()),
                        format!("buf: {:?}", parsed.buf),
                        format!("starts_count: {}", parsed.starts.len()),
                        format!("starts: {:?}", parsed.starts),
                    ];
                    // What:  the success variant for a ruleset-plus-buffer artifact.
                    // Why:   the caller prints the ruleset, buffer and starts it names.
                    return Ok(lines);
                }
                Err(error) => {
                    // What:  the failure variant for a ruleset-plus-buffer artifact.
                    // Why:   the caller reports that these bytes did not decode as that generator.
                    return Err(error);
                }
            }
        }
    }
}

fn main() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    // What:     `context(...)` converts a missing CLI argument into an `anyhow` error.
    // Why:      The user needs a usage message instead of an `expect` panic.
    let path = arguments.next().context(
        "usage: decode_artifact <artifact-path> <pattern-and-content|ruleset-and-buffer>",
    )?;
    // What:     the required generator argument, naming which structured type consumed the bytes.
    // Why:      without it the same bytes could silently print another generator's pattern pair.
    let kind_word = arguments.next().context(
        "usage: decode_artifact <artifact-path> <pattern-and-content|ruleset-and-buffer>",
    )?;
    let kind = kind_from_argument(&kind_word)?;
    // What:     `with_context(...)` adds the artifact path to any read error.
    // Why:      A failing run should name the file that could not be decoded.
    let bytes = std::fs::read(&path).with_context(|| format!("read artifact {path}"))?;
    // println (not tracing): decode_artifact is a one-shot reproducer decoder; its stdout
    // output IS its purpose (read a crash artifact back as a pattern for diagnosis). The
    // library under fuzz (forbidden-regex) carries tracing.
    match decode_lines(kind, &bytes) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
        }
        Err(error) => println!("decode failed: {error:?}"),
    }
    return Ok(());
}

// What:  unit tests for decoder selection and rendering.
// Why:   the same bytes decode through both generators, so only a test naming the generator
//        can show the line_matches choice reaches `RulesetAndBuffer` and not the old pair.
#[cfg(test)]
mod tests {
    use super::*;

    // What:  a made-up artifact byte stream (a boundary input, not a capture from another
    //        program) that is long enough to draw every field of either generator.
    // Why:   deterministic bytes keep the test's generator outputs stable without a PRNG.
    fn artifact_bytes() -> Vec<u8> {
        return (0..4096usize)
            .map(|offset| return (offset as u8) ^ ((offset >> 8) as u8))
            .collect();
    }

    // What:  the generator word selects the ruleset decoder and prints its fields.
    // Why:   before the selection existed this artifact printed a pattern pair instead.
    #[test]
    fn ruleset_and_buffer_argument_decodes_a_line_matches_artifact() {
        let kind = kind_from_argument("ruleset-and-buffer").expect("ruleset kind is accepted");
        let lines = decode_lines(kind, &artifact_bytes()).expect("bytes decode as a ruleset");
        assert!(
            lines
                .iter()
                .any(|line| return line.starts_with("patterns_count: ")),
            "ruleset decode lines name no patterns count: {lines:?}"
        );
        assert!(
            lines.iter().any(|line| return line.starts_with("buf: ")),
            "ruleset decode lines name no buffer: {lines:?}"
        );
        assert!(
            lines.iter().any(|line| return line.starts_with("starts: ")),
            "ruleset decode lines name no starts array: {lines:?}"
        );
    }

    // What:  the same bytes through the old default still decode as a pattern pair, with
    //        other output, proving the generator choice changes what is printed.
    // Why:   the issue's silent mis-decode is exactly the two interpretations differing.
    #[test]
    fn generator_choice_changes_the_printed_interpretation() {
        let bytes = artifact_bytes();
        let pattern_lines = decode_lines(ArtifactKind::PatternAndContent, &bytes)
            .expect("bytes decode as a pattern and content");
        let ruleset_lines = decode_lines(ArtifactKind::RulesetAndBuffer, &bytes)
            .expect("bytes decode as a ruleset and buffer");
        assert!(
            pattern_lines
                .iter()
                .any(|line| return line.starts_with("pattern: ")),
            "pattern decode lines name no pattern: {pattern_lines:?}"
        );
        assert!(
            !pattern_lines
                .iter()
                .any(|line| return line.starts_with("patterns_count: ")),
            "pattern decode used the ruleset lines: {pattern_lines:?}"
        );
        assert!(
            !ruleset_lines
                .iter()
                .any(|line| return line.starts_with("pattern: ")),
            "ruleset decode used the pattern lines: {ruleset_lines:?}"
        );
    }

    // What:  an unknown generator word fails naming both accepted generators.
    // Why:   a misspelling must not fall through to one decoder silently.
    #[test]
    fn unknown_generator_word_names_both_accepted_generators() {
        let error = kind_from_argument("line-matches").expect_err("unknown word is refused");
        let message = format!("{error}");
        assert!(message.contains("pattern-and-content"), "{message}");
        assert!(message.contains("ruleset-and-buffer"), "{message}");
    }
}
