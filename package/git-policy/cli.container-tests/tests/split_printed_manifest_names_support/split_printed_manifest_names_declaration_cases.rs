//! What:
//!  The pure code-region and byte-test declaration reference cases.
//! Why:
//!  These pin every exported reader of the byte-test declaration group,
//!  including the refusals of a malformed,
//!  unclosed and nested body.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as declarations from './the-crate-split-rounds-left-byte-test-declarations.ts';
//! ```

/// Import the reference case runner.
use super::split_printed_manifest_names_runner::run_case;

/// Captured case:
/// codeIn blanks each comment and literal piece with one space.
#[test]
fn code_in_blanks_comments_and_literals() {
    run_case("code-in-blanks-comments-and-literals");
}

/// Captured case:
/// bodyOpensAt answers the first opening brace standing in code.
#[test]
fn body_opens_at_ignores_a_commented_brace() {
    run_case("body-opens-at-ignores-a-commented-brace");
}

/// Captured case:
/// bodyOpensAt answers -1 when no opening brace stands in code.
#[test]
fn body_opens_at_none() {
    run_case("body-opens-at-none");
}

/// Captured case:
/// bodyClosesAt counts nested code braces and ignores braces in literals and comments.
#[test]
fn body_closes_at_nested_braces() {
    run_case("body-closes-at-nested-braces");
}

/// Captured case:
/// bodyClosesAt answers -1 when the body never closes.
#[test]
fn body_closes_at_unclosed() {
    run_case("body-closes-at-unclosed");
}

/// Captured case:
/// parameterIn reads the first parameter name.
#[test]
fn parameter_in_borrowed() {
    run_case("parameter-in-borrowed");
}

/// Captured case:
/// parameterIn takes mut off the parameter name.
#[test]
fn parameter_in_mut() {
    run_case("parameter-in-mut");
}

/// Captured case:
/// parameterIn answers the empty text for a declaration that takes no parameter.
#[test]
fn parameter_in_none() {
    run_case("parameter-in-none");
}

/// Captured case:
/// isOneSignature accepts one declaration signature.
#[test]
fn is_one_signature_yes() {
    run_case("is-one-signature-yes");
}

/// Captured case:
/// isOneSignature refuses a signature holding a semicolon.
#[test]
fn is_one_signature_semicolon() {
    run_case("is-one-signature-semicolon");
}

/// Captured case:
/// isOneSignature refuses a signature holding a second fn.
#[test]
fn is_one_signature_two_fns() {
    run_case("is-one-signature-two-fns");
}

/// Captured case:
/// callOfBody reads a returned call handing over the declaration parameter.
#[test]
fn call_of_body_return_call() {
    run_case("call-of-body-return-call");
}

/// Captured case:
/// callOfBody reads a tail expression call.
#[test]
fn call_of_body_tail_call() {
    run_case("call-of-body-tail-call");
}

/// Captured case:
/// callOfBody answers nothing for a comparison of its own.
#[test]
fn call_of_body_own_comparison() {
    run_case("call-of-body-own-comparison");
}

/// Captured case:
/// callOfBody refuses a call handing over anything but the declaration parameter.
#[test]
fn call_of_body_wrong_argument() {
    run_case("call-of-body-wrong-argument");
}

/// Captured case:
/// callOfBody refuses a body holding more than one statement.
#[test]
fn call_of_body_two_statements() {
    run_case("call-of-body-two-statements");
}

/// Captured case:
/// byteTestDeclarationsIn reads the four declarations of the shared file.
#[test]
fn byte_test_declarations_shared() {
    run_case("byte-test-declarations-shared");
}

/// Captured case:
/// byteTestDeclarationsIn reads a pub declaration whose body is one call of the shared file.
#[test]
fn byte_test_declarations_published_call() {
    run_case("byte-test-declarations-published-call");
}

/// Captured case:
/// byteTestDeclarationsIn reads a declaration whose body is its own comparison.
#[test]
fn byte_test_declarations_own_comparison() {
    run_case("byte-test-declarations-own-comparison");
}

/// Captured case:
/// byteTestDeclarationsIn reads declarations inside a comment and a text literal.
#[test]
fn byte_test_declarations_comment_and_literal() {
    run_case("byte-test-declarations-comment-and-literal");
}

/// Captured case:
/// byteTestDeclarationsIn reads no body for a signature holding a semicolon.
#[test]
fn byte_test_declarations_malformed_signature() {
    run_case("byte-test-declarations-malformed-signature");
}

/// Captured case:
/// byteTestDeclarationsIn reads a declaration whose body never closes.
#[test]
fn byte_test_declarations_unclosed_body() {
    run_case("byte-test-declarations-unclosed-body");
}

/// Captured case:
/// byteTestDeclarationsIn reads a declaration with nested code braces as no one call.
#[test]
fn byte_test_declarations_nested_braces() {
    run_case("byte-test-declarations-nested-braces");
}

/// Captured case:
/// byteTestDeclarationsIn reads a mut parameter and a call handing the bare name.
#[test]
fn byte_test_declarations_mut_parameter() {
    run_case("byte-test-declarations-mut-parameter");
}
