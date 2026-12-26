//! Unit tests of the Windows sound output callback thread's refusal line.

/// Import the refusal-line builder from the parent module.
/// What:
///     `refusal_line` is the pure rule that turns Windows' refusal code into the one log line.
/// Why:
///     A refusal must leave exactly one line naming the code and keeping the ordinary priority,
/// which a pure rule shows without
///     a sound device or Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refusalLine } from "./soundOutputThreadPriority";
/// ```
use super::refusal_line;

/// What:
///     `fn a_refusal_leaves_one_line_that_names_the_code_and_normal_priority()` checks Windows' refusal text.
/// Why:
///     The requirement is one log line that names the refusal code and says the sound plays at normal priority;
///     the callback logs whatever this function returns and keeps playing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("names the refusal code and keeps normal priority", () => { ... });
/// ```
#[test]
fn a_refusal_leaves_one_line_that_names_the_code_and_normal_priority() {
    // What:     `const ACCESS_DENIED_HRESULT: u32 = 0x8007_0005;` names E_ACCESSDENIED,
    //           the refusal Windows returns when the caller cannot join the task.
    // Why:      Using a named constant makes the test's expected input clear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const accessDeniedHresult = 0x80070005;
    // ```
    const ACCESS_DENIED_HRESULT: u32 = 0x8007_0005;
    // What:     `let line = refusal_line(ACCESS_DENIED_HRESULT);` builds the line the callback would log.
    // Why:      This is the whole output for a refusal that the test checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = refusalLine(accessDeniedHresult);
    // ```
    let line = refusal_line(ACCESS_DENIED_HRESULT);
    // What:     `assert_eq!(line.lines().count(), 1);` counts the lines in the message.
    // Why:      The requirement is one line, not a multi-line block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line.split("\n").length).toBe(1);
    // ```
    assert_eq!(line.lines().count(), 1);
    // What:     `assert!(line.contains(&format!("{ACCESS_DENIED_HRESULT:#010x}")));` looks for the error code.
    // Why:      The person reading the log needs to know which refusal Windows gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain(toHex(accessDeniedHresult));
    // ```
    assert!(line.contains(&format!("{ACCESS_DENIED_HRESULT:#010x}")));
    // What:     `assert!(line.contains("normal priority"));` looks for the fallback sentence.
    // Why:      The line says the sound plays at the priority it had today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain("normal priority");
    // ```
    assert!(line.contains("normal priority"));
}
