//! What:
//!     Controls for refusing empty,
//!     comment-only and unterminated-comment expressions.
//! Why:
//!     Expression text enters generated Rust source and must not silently print `()`
//!     or swallow the generated program's closing text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as expressionSource from './expression_source.ts';
//! ```

/// What:
///     Every item in `expression_source.rs`.
/// Why:
///     The controls call `validate_expression` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as expressionSource from './expression_source.ts';
/// ```
use super::*;

/// What:
///     Checks that ordinary Rust expressions are accepted.
/// Why:
///     The validator must not refuse normal expressions while scanning for comments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => validateExpression('value()')).not.toThrow();
/// expect(() => validateExpression('1 + 2')).not.toThrow();
/// ```
#[test]
fn ordinary_expressions_are_accepted() {
    for expression in ["value()", "1 + 2", "String::from(\"hello\").as_str()"] {
        assert!(
            validate_expression(expression).is_ok(),
            "ordinary expression was refused: {expression}"
        );
    }
}

/// What:
///     Checks that empty,
///     whitespace-only and comment-only expressions are refused.
/// Why:
///     Such an expression would otherwise compile as an empty block and print `()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const expression of ['', '  ', '// only', '/* only */']) {
///   expect(() => validateExpression(expression)).toThrow('empty');
/// }
/// ```
#[test]
fn empty_and_comment_only_expressions_are_refused() {
    let cases: [&str; 5] = [
        "",
        " \t\n",
        "// only a comment",
        "/* only a comment */",
        "/* outer /* inner */ outer */",
    ];
    for expression in cases {
        let error =
            validate_expression(expression).expect_err("an expression with no code is refused");
        assert!(
            error.to_string().contains("expression cannot be empty"),
            "the refusal explains the empty expression: {error}"
        );
    }
}

/// What:
///     Checks that unterminated block comments are refused and closed comments are accepted.
/// Why:
///     An open block comment would swallow the generated closing braces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => validateExpression('value() /* open')).toThrow('unterminated block comment');
/// expect(validateExpression('value() /* closed */')).toBeUndefined();
/// ```
#[test]
fn unterminated_block_comments_are_refused() {
    let cases: [&str; 3] = [
        "/* unterminated",
        "value() /* unterminated",
        "value() /* outer /* inner */",
    ];
    for expression in cases {
        let error =
            validate_expression(expression).expect_err("an unterminated block comment is refused");
        assert!(
            error.to_string().contains("unterminated block comment"),
            "the refusal names the unterminated comment: {error}"
        );
    }
    assert!(
        validate_expression("value() /* closed */").is_ok(),
        "a closed block comment is allowed"
    );
}

/// What:
///     Checks that comment markers inside strings,
///     raw strings and character literals are expression text.
/// Why:
///     A false comment scan would refuse valid expressions or miss a real unterminated comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(validateExpression('String::from("//")')).toBeUndefined();
/// expect(validateExpression('r#"/* not a comment"#')).toBeUndefined();
/// expect(() => validateExpression('{ let c = \'"\'; /* open')).toThrow('unterminated');
/// ```
#[test]
fn comment_markers_inside_literals_are_not_comments() {
    let accepted: [&str; 13] = [
        "String::from(\"// not a comment\")",
        "String::from(\"/* not a comment\")",
        "r#\"/* not a comment\"#",
        "br#\"// not a comment\"#",
        "b\"// not a comment\"",
        "\"quote \\\" // still text\"",
        r###"r#"quote " inside /* not comment"#"###,
        r###"br#"quote " inside /* not comment"#"###,
        r#"String::from("quote \" /* not comment")"#,
        r"'\n'",
        r"'\''",
        "{ let c = '\"'; 1 }",
        "{ let path: &'static str = \"//\"; path }",
    ];
    for expression in accepted {
        assert!(
            validate_expression(expression).is_ok(),
            "literal text was mistaken for a comment: {expression}"
        );
    }
    let unclosed = "value() /* open";
    assert!(validate_expression(unclosed).is_err());
    let char_unclosed = "{ let quote = '\"'; /* unterminated";
    let error = validate_expression(char_unclosed)
        .expect_err("the comment after a quote character is still scanned");
    assert!(
        error.to_string().contains("unterminated block comment"),
        "the quote character did not hide the open comment: {error}"
    );
}
