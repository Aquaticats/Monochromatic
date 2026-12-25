// Unit tests for the redacted load-error rendering.

use super::LoadError;
use forbidden_regex::CompileError;

#[test]
fn no_rules_renders_fixed_text() {
    assert_eq!(LoadError::NoRules.to_string(), "no rules loaded");
}

#[test]
fn unsupported_flag_names_index_and_flag() {
    let rendered = LoadError::UnsupportedFlag {
        index: 3,
        flag: 'i',
    }
    .to_string();
    assert_eq!(
        rendered,
        "rule 3: unsupported flag 'i'; only 'm' and 'x' are accepted as no-ops",
    );
}

#[test]
fn compile_renders_index_plus_engine_reason() {
    let reason = CompileError::Syntax {
        pos: 7,
        message: "'*' is unsupported; use {1,m}".to_string(),
    };
    let rendered = LoadError::Compile {
        index: 2,
        reason,
    }
    .to_string();
    // The engine's static Display is surfaced verbatim (no pattern text in it).
    assert_eq!(
        rendered,
        "rule 2: syntax error at byte 7: '*' is unsupported; use {1,m}",
    );
}

#[test]
fn precompiled_renders_engine_reason() {
    let reason = CompileError::Invalid {
        message: "unexpected end of input".to_string(),
    };
    let rendered = LoadError::Precompiled {
        reason,
    }
    .to_string();
    assert_eq!(
        rendered,
        "precompiled ruleset failed to load: invalid serialized automaton: unexpected end of input",
    );
}

#[test]
fn near_header_renders_line_number_only() {
    let rendered = LoadError::NearHeader {
        line: 7,
    }
    .to_string();
    assert_eq!(
        rendered,
        "line 7: line starts with '==>' but is not a strict '==> name <==' section header; reshape genuine content as '[=]=>'",
    );
}

#[test]
fn pre_header_content_renders_line_number() {
    let rendered = LoadError::PreHeaderContent {
        line: 2,
    }
    .to_string();
    assert_eq!(rendered, "line 2: content before the first section header",);
}

#[test]
fn empty_section_renders_line_number() {
    let rendered = LoadError::EmptySection {
        line: 4,
    }
    .to_string();
    assert_eq!(rendered, "line 4: section header has no rule body",);
}

#[test]
fn duplicate_name_renders_both_line_numbers() {
    let rendered = LoadError::DuplicateName {
        first_line: 1,
        line: 9,
    }
    .to_string();
    assert_eq!(
        rendered,
        "line 9: duplicate section name first declared at line 1",
    );
}

#[test]
fn tail_variants_debug_holds_no_free_text_field() {
    // Every tail-format variant carries only line-number positions, so the derived
    // Debug is leak-safe by construction like the rest of the type.
    let debugged = format!(
        "{:?}",
        LoadError::DuplicateName {
            first_line: 3,
            line: 8
        }
    );
    assert_eq!(debugged, "DuplicateName { first_line: 3, line: 8 }");
}

#[test]
fn debug_is_derived_and_holds_no_free_text_field() {
    // LoadError carries only an index, a flag char, and the engine's CompileError;
    // none is rule text, so the derived Debug is leak-safe by construction.
    let err = LoadError::Compile {
        index: 0,
        reason: CompileError::EmptyMatchable,
    };
    let debugged = format!("{err:?}");
    assert_eq!(debugged, "Compile { index: 0, reason: EmptyMatchable }");
}

#[test]
fn shared_section_pattern_line_names_both_lines_and_how_to_write_it() {
    let rendered = LoadError::SharedSectionPatternLine {
        header_line: 3,
        line: 5,
    }
    .to_string();
    assert_eq!(
        rendered,
        "line 5: a '/PATTERN/FLAGS' line is not alone in the section opened at line 3, so the whole body would be one pattern; give each rule its own '==> name <==' header, or, inside a pattern of several lines, write a leading '/' as '[/]'",
    );
}

#[test]
fn plain_space_names_the_line_and_how_to_write_a_space() {
    let rendered = LoadError::PlainSpace {
        line: 6,
    }
    .to_string();
    assert_eq!(
        rendered,
        "line 6: a plain space in a '/PATTERN/' is skipped, because the engine is always verbose; write '[ ]' or '\\ ' to match a space, or remove it",
    );
}

#[test]
fn plain_text_lines_name_both_lines_and_how_to_write_them() {
    let rendered = LoadError::PlainTextLines {
        header_line: 3,
        line: 5,
    }
    .to_string();
    assert_eq!(
        rendered,
        "line 5: the section opened at line 3 holds several lines of plain text, so they would all be one word; give each rule its own '==> name <==' header, or, for one long literal over two lines, write a part of it in a '(?:...)' group",
    );
}

#[test]
fn plain_tab_names_the_line_and_how_to_write_a_tab() {
    let rendered = LoadError::PlainTab {
        line: 6,
    }
    .to_string();
    assert_eq!(
        rendered,
        "line 6: a raw tab in a '/PATTERN/' is skipped, because the engine is always verbose; write '\\t' to match a tab, or remove it",
    );
}

#[test]
fn comment_after_pattern_names_the_line_and_where_the_comment_goes() {
    let rendered = LoadError::CommentAfterPattern {
        line: 7,
    }
    .to_string();
    assert_eq!(
        rendered,
        "line 7: a comment after the closing '/' makes the whole line a literal, so the pattern never runs; put the comment on a line of its own",
    );
}
