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
    let cases: [&str; 8] = [
        "",
        " \t\n",
        "\u{000B}",
        "\u{0085}",
        "\u{2003}",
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
    let cases: [&str; 7] = [
        "/* unterminated",
        "value() /* unterminated",
        "value() /* outer /* inner */",
        "value() // comment\n/* unterminated",
        "value(\"x\") /* unterminated",
        "{ let r#type = 5; r#type } /* unterminated",
        r#"'\'';'"' /* unterminated"#,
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
    assert!(
        validate_expression("value() // comment\n1").is_ok(),
        "a newline ends a line comment and code after it is scanned"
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
    let accepted: [&str; 15] = [
        "String::from(\"// not a comment\")",
        "String::from(\"/* not a comment\")",
        "r#\"/* not a comment\"#",
        "br#\"// not a comment\"#",
        "cr#\"quote \" inside /* not comment\"#",
        "b\"// not a comment\"",
        "\"quote \\\" // still text\"",
        r###"r#"quote " inside /* not comment"#"###,
        r###"br#"quote " inside /* not comment"#"###,
        r#"String::from("quote \" /* not comment")"#,
        r"'\n'",
        r"'\''",
        "'é'",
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

/// What:
///     Checks that block-body syntax is marked for wrapping and plain expressions are not.
/// Why:
///     Attributes,
///     doc comments,
///     items and statements parse in a block,
///     while borrowed temporaries need the direct match scrutinee.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(expressionNeedsBlock('let x = 5; x + 1')).toBe(true);
/// expect(expressionNeedsBlock('String::from("hello").as_str()')).toBe(false);
/// ```
#[test]
fn block_body_syntax_needs_a_block_wrapper() {
    let wrapped: [&str; 8] = [
        "#[allow(unused)] 1",
        "/// doc\n1",
        "/** doc */ 1",
        "let x = 5; x + 1",
        "fn f() -> u32 { 1 } f()",
        "unsafe fn f() -> u32 { 1 } f()",
        "1;",
        "struct S; S",
    ];
    for expression in wrapped {
        assert!(
            expression_needs_block(expression),
            "block-body syntax needs a wrapper: {expression}"
        );
    }
    let direct: [&str; 6] = [
        "value()",
        "String::from(\"hello\").as_str()",
        "{ let x = 5; x }",
        "vec![1; 2]",
        "if true { 1 } else { 2 }",
        "// plain comment\n1",
    ];
    for expression in direct {
        assert!(
            !expression_needs_block(expression),
            "a direct expression is not wrapped: {expression}"
        );
    }
}
