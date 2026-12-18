//! What:
//!  The two sentences a head destroy's own refusal prints:
//!  a destroy the pool did not take,
//!  with every name the pool still answers,
//!  and a destroy every ask answered with a holder until the act's own bound passed.
//! Why:
//!  The clone still stands in both,
//!  and the plan records the request its head word names,
//!  so a person reads what the pool answered and what the next removal will do with it.
//!  Both are built from values rather than from the stop,
//!  so they sit here and the file that walks every stop keeps to its own subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theHeadDestroyWasRefusedSentence(errno, names);
//! ```

/// What:
///  The sentence of a head destroy the pool did not take,
///  with every name the pool still answers.
/// Why:
///  The names are what a person has to look at,
///  and the errno says whether the kernel named a cause at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theHeadDestroyWasRefusedSentence(errno, names): string
/// ```
fn an_errno_number(number: u32) -> Option<i32> {
    return i32::try_from(number).ok();
}

pub(super) fn the_head_destroy_was_refused_sentence(
    errno: Option<u32>,
    names: &[String],
) -> String {
    // With only the add grants, OpenZFS refused an unmounted clone with EPERM.
    // A holder that survives the retry has its own diagnostic.
    let advice: &str = match errno.and_then(an_errno_number) {
        Some(libc::EPERM | libc::EACCES) => {
            "The kernel denied permission. Run `git monochromatic-git-policy-cli doctor` as the account removing the worktree and check the delegation report. Ask the administrator to verify `mount` and `destroy` on descendants of the clone container. If both grants are present, check the system's access rules for this account."
        }
        _ => {
            "Check the pool's error and the remaining snapshots. If anything still holds the clone, release it."
        }
    };
    return format!(
        "the head destroy of this clone did not take it (errno {}), and every name the pool still answers is:\n{}\n{advice} Keep the removal plan. After correcting the problem, run the removal again to resume that plan without repeating completed steps.",
        match errno {
            Some(held) => held.to_string(),
            None => String::from("none"),
        },
        if names.is_empty() {
            String::from("  no snapshot of this clone is left")
        } else {
            names.join("\n")
        }
    );
}

/// What:
///  The sentence of a destroy every ask answered with a holder until the act's own bound passed.
/// Why:
///  The pool's word is what a person acts on,
///  and the count of asks and the time they took are what say the bound was spent rather than that
///  one refusal was read as the last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theDestroyStillMetAHolderSentence(clone, said, asks, waitedMilliseconds): string
/// ```
pub(super) fn the_destroy_still_met_a_holder_sentence(
    clone: &str,
    said: &str,
    asks: u32,
    waited_milliseconds: u128,
) -> String {
    return format!(
        "the destroy of the clone `{clone}` answered a holder each time this removal asked `holder-still-holds`: the pool said `{said}` to each of {asks} requests made within {waited_milliseconds} ms after the last holder left, and the clone still answers. The clone stands with what this run proved about it, and the plan records the request its head word names. Ways forward: run the wrapper's own holder scan to find what still holds the clone, release it, and run the removal again, which adopts the plan and destroys nothing twice; a mount's last reference can be released a moment after the task that held it goes, which is what the act's own bound is for."
    );
}
