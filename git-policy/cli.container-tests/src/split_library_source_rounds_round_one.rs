//! What:
//!  Round one of the crate split:
//!  the named changes of step 2 read as item declarations.
//! Why:
//!  A name in a comment,
//!  doc line,
//!  string or `use` line is no declaration,
//!  and the copy-file change is read against the signature the plan states.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-code-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundOne } from './the-crate-split-rounds-left-code-readings.ts';
//! ```

/// Import the shared reading records.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    RoundReading,
};
/// Import the item declaration reader.
use crate::split_syntax_in_code_declarations::declaration_of;
/// Import the comment and literal blanker.
use crate::split_syntax_in_code_scans::text_outside_its_comments_and_literals;

/// The sentence every round one line ends with.
///
/// What:
///     the closing sentence of each round one finding line,
///     saying the round reads declarations and not where a moved item stands;
///     its sibling a per-finding sentence would repeat the same words.
/// Why:
///     every line the round reports says what the round does not check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadRoundOne = 'it reads a declaration of each name and not where a moved item stands';
/// ```
const UNREAD_ROUND_ONE: &str =
    "it reads a declaration of each name and not where a moved item stands";
/// The return type the copy-file change's signature must name.
///
/// What:
///     `io::Error`,
///     the error type the copy-file function must return;
///     its sibling `Option` would name a return that never fails.
/// Why:
///     only a declaration whose signature contains this text counts as the copy-file change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copyFileReturns = 'io::Error';
/// ```
const COPY_FILE_RETURNS: &str = "io::Error";

/// What:
///  One change of step 2 as the round reads it.
/// Why:
///  A change is a declaration name and optionally a return spelling its signature must carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepTwoChange = { readonly name: string; readonly returns?: string };
/// ```
struct StepTwoChange {
    /// The item name the declaration must spell.
    name: &'static str,
    /// The return spelling the signature must carry,
    /// absent when any declaration of the name counts.
    returns: Option<&'static str>,
}

/// The five named changes of step 2,
/// in the plan's order.
///
/// What:
///     the five declarations step 2 names,
///     each with the return spelling its signature owes;
///     its sibling the plan's prose would need the reader to pick the names by hand.
/// Why:
///     the round checks every listed change against the crate's code in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepTwoChanges: StepTwoChange[] = [
///   { name: 'worktree_command_facts' },
///   { name: 'copy_file_exclusive', returns: 'io::Error' },
///   { name: 'rename_noreplace' },
///   { name: 'engine_failure_hint' },
///   { name: 'push_hint_field' },
/// ];
/// ```
const STEP_TWO_CHANGES: [StepTwoChange; 5] = [
    StepTwoChange {
        name: "worktree_command_facts",
        returns: None,
    },
    StepTwoChange {
        name: "copy_file_exclusive",
        returns: Some(COPY_FILE_RETURNS),
    },
    StepTwoChange {
        name: "rename_noreplace",
        returns: None,
    },
    StepTwoChange {
        name: "engine_failure_hint",
        returns: None,
    },
    StepTwoChange {
        name: "push_hint_field",
        returns: None,
    },
];

/// Whether one named change is declared as step 2 states it in any code text.
///
/// What:
///     scans each code text for a declaration of the change's name
///     whose signature holds the required return spelling when one is named;
///     its sibling a plain text search would count a mention in a comment as a declaration.
/// Why:
///     a change counts done only when the code declares the item it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDeclared(codes: string[], change: StepTwoChange): boolean {
///   return codes.some((code) => {
///     const declared = declarationOf(code, change.name);
///     return declared !== undefined && (change.returns === undefined || declared.signature.includes(change.returns));
///   });
/// }
/// ```
fn is_declared(
    codes: &[String],
    change: &StepTwoChange,
) -> bool {
    for code in codes {
        // The declaration of the item on a line of this code, when one stands.
        let found = declaration_of(code.as_str(), change.name);
        let Some(declared) = found else {
            continue;
        };
        if let Some(returns) = change.returns
            && !declared.signature.contains(returns)
        {
            continue;
        }
        return true;
    }
    return false;
}

/// What:
///  Round one,
///  `refactor/git-policy-cli-split-single-item-moves`:
///  the rest of step 2.
/// Why:
///  Done means every step 2 name is declared and the copy-file change returns the stated error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = roundOne({ sources });
/// ```
pub fn round_one(sources: &CrateSources) -> RoundReading {
    // Each file's code,
    // with comments and literals blanked.
    let mut codes: Vec<String> = Vec::new();
    for text in sources.texts.values() {
        codes.push(text_outside_its_comments_and_literals(text.as_str()));
    }
    // The changes no source file declares as step 2 states them.
    let mut absent: Vec<&str> = Vec::new();
    for change in &STEP_TWO_CHANGES {
        if !is_declared(&codes, change) {
            absent.push(change.name);
        }
    }
    // Whether every named change is present.
    let done: bool = absent.is_empty();
    // The sentence naming done or each absent change.
    let reason: String = if done {
        format!(
            "every one of the {} named changes of step 2 is declared in the code, and the copy-file change returns {COPY_FILE_RETURNS}; {UNREAD_ROUND_ONE}",
            STEP_TWO_CHANGES.len()
        )
    } else {
        format!(
            "{} of {} named changes are not declared as step 2 states them: {}; {UNREAD_ROUND_ONE}",
            absent.len(),
            STEP_TWO_CHANGES.len(),
            absent.join(", ")
        )
    };
    return RoundReading {
        number: 1,
        round: "split-single-item-moves".to_string(),
        done,
        read: ReadReading {
            count: sources.sources.len(),
            noun: "source files".to_string(),
        },
        reason,
        tool_failure: None,
    };
}
