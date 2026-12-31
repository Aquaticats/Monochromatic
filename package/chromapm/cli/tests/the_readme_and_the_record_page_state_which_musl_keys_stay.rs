//! What:
//! The check that `README.md` and the record page beside it say the same thing
//! about the `musl` rows a lock already holds.
//! Why:
//! Both texts promised that the next lock step leaves every such pre-rule row out,
//! which no pin bears out,
//! while `resolve_origin` keeps an exact request the lock already holds with every row it holds
//! (`src/toolchain/update_resolve.rs`),
//! and `github:ggml-org/llama.cpp@b9829` is such a request:
//! its two `musl` keys point at `llama-b9829-bin-ubuntu-arm64.tar.gz` and `llama-b9829-bin-ubuntu-x64.tar.gz`,
//! and no `update` removes them.
//! A person on a `musl` machine reads those sentences before installing,
//! so a text that drops the exception promises an install that places a program which cannot start,
//! and one text that keeps it while the other drops it leaves the two documents disagreeing about the rule.
//! Both texts also had to say which resolver the guard belongs to:
//! only the `github:` resolver reaches the chooser's guard
//! (`src/toolchain/update_github_assets.rs`),
//! while the Zig resolver and the Android SDK and conda resolvers key a `musl` platform to the glibc platform's file
//! (`src/toolchain/update_go_zig.rs`,
//! `src/toolchain/update_android_conda.rs`),
//! so their rows are written by those resolvers and no `update` takes them out.
//! The guard is also the session's pick with the owner's veto open,
//! and a text that states it as an answer of the owner says more than the record does.
//! This file reads both documents the crate ships
//! (`include_str!`,
//! so the check reads the files a person opens and not a copy of a sentence),
//! and it fails when either text loses the scope of the rule,
//! loses what the other three resolvers do with a `musl` platform,
//! loses the exception,
//! loses the rule for a floating request,
//! or promises again that a pin's rows go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const text of [readme, record]) {
//!   expect(text).toContain(THE_SCOPED_RULE);
//!   expect(text).toContain(THE_OTHER_RESOLVERS);
//!   expect(text).not.toContain(THE_UNSCOPED_RULE);
//!   expect(text).toContain(THE_VETO_OPEN);
//!   expect(text).toContain(THE_EXCEPTION);
//!   expect(text).toContain(THE_FLOATING_RULE);
//!   expect(text).toContain(THE_PIN);
//!   for (const promise of THE_DROPPED_PROMISE) expect(text).not.toContain(promise);
//! }
//! ```
//!
use monochromatic_empty_home as _;

/// What:
/// The clause both documents carry for the rule itself,
/// written so that the requests it is about are the requests that reach the guard.
/// Why:
/// The guard is the `github:` resolver's own,
/// and the same rule written without the scope reads as every resolver's rule,
/// which is false of the three that write a row for each of the four Linux platforms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SCOPED_RULE = 'A `github:` request gives a `musl` platform a row only where the release names a `musl` build'
/// ```
const THE_SCOPED_RULE: &str =
    "A `github:` request gives a `musl` platform a row only where the release names a `musl` build";

/// What:
/// The clause both documents carry for what the other three resolvers do with a `musl` platform.
/// Why:
/// A reader who is told the rule belongs to the `github:` resolver alone has to be told where
/// the `musl` keys of the Zig resolver and of the Android SDK and conda entries then come from,
/// or the rule reads as leaving them out too,
/// which no `update` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_OTHER_RESOLVERS = "the Zig resolver and the Android SDK and conda resolvers give a `musl` platform the glibc platform's file"
/// ```
const THE_OTHER_RESOLVERS: &str = "the Zig resolver and the Android SDK and conda resolvers give a `musl` platform the glibc platform's file";

/// What:
/// The wording both documents carried while the rule named no resolver.
/// Why:
/// It is the sentence this control exists to keep out:
/// a reader takes it and the exception after it for every resolver's rule,
/// and the three resolvers that write a row for all four Linux platforms do not apply the exception.
/// Its word order is why the scoped sentence cannot carry it by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_UNSCOPED_RULE = 'the four Linux platforms resolve to the same files'
/// ```
const THE_UNSCOPED_RULE: &str = "the four Linux platforms resolve to the same files";

/// What:
/// The clause both documents carry to leave the guard the session's pick rather than the owner's.
/// Why:
/// The coordinating session chose the guard with the owner's veto open,
/// so a text without this clause turns a choice of one session into an answer of the owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VETO_OPEN = 'it is not an answer of the owner'
/// ```
const THE_VETO_OPEN: &str = "it is not an answer of the owner";

/// What:
/// The clause both documents carry for the rows an exact request keeps.
/// Why:
/// A pin such as `github:ggml-org/llama.cpp@b9829` is the state the rule exists to keep out of a lock,
/// so the exception is the one sentence a later edit is most likely to drop from one text alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_EXCEPTION = 'an exact request the lock already holds keeps every row it holds'
/// ```
const THE_EXCEPTION: &str = "an exact request the lock already holds keeps every row it holds";

/// What:
/// The clause both documents carry for the rows a floating request still holds.
/// Why:
/// The promise the two texts made was true for these rows alone,
/// and a text that drops the clause leaves the reader unable to tell which rows the rule still reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FLOATING_RULE = "and a floating request's keys go on the next `update` that resolves that request"
/// ```
const THE_FLOATING_RULE: &str =
    "and a floating request's keys go on the next `update` that resolves that request";

/// What:
/// The pin both documents name,
/// with the two keys it keeps.
/// Why:
/// Naming the request and its keys is what lets a person check the sentence against the lock;
/// an exception stated in the abstract leaves "which row is this about" unanswered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PIN = '`github:ggml-org/llama.cpp@b9829` keeps both of its `musl` keys'
/// ```
const THE_PIN: &str = "`github:ggml-org/llama.cpp@b9829` keeps both of its `musl` keys";

/// What:
/// The two wordings that promised every pre-rule row would go.
/// Why:
/// They are the sentences this control exists to keep out:
/// each one is false for the pin,
/// and a later round that puts either back makes a `musl` install that cannot start look settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DROPPED_PROMISE = ['the next `update` leaves each of them out', 'the next lock step leaves each of them out the same way']
/// ```
const THE_DROPPED_PROMISE: [&str; 2] = [
    "the next `update` leaves each of them out",
    "the next lock step leaves each of them out the same way",
];

/// What:
/// The clause the README carries for the live `update` that read the whole plan's requests.
/// Why:
/// The README's earlier wording said some requests were checked and named none of them,
/// so a reader could not tell which ones the sentence was about;
/// this clause says which ones,
/// because the daily lock step resolved the whole plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIVE_UPDATE_CLAIM_IN_THE_README = 'A live `update` has run over the whole plan since the `musl` guard shipped'
/// ```
const THE_LIVE_UPDATE_CLAIM_IN_THE_README: &str =
    "A live `update` has run over the whole plan since the `musl` guard shipped";

/// What:
/// The wording the README held while the claim stood over every request in the list.
/// Why:
/// A green run of this control has to mean the claim is limited,
/// so the old wording is asserted absent rather than left to a reader to notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_OLD_LIVE_UPDATE_CLAIM = 'each checked by a live `update`'
/// ```
const THE_OLD_LIVE_UPDATE_CLAIM: &str = "each checked by a live `update`";

/// What:
/// Whether one document carries one clause,
/// answered as the line a failure prints.
/// Why:
/// Both documents are checked the same way,
/// so one helper keeps the two failure messages from naming the clause differently,
/// and the message names the document and the clause a person has to write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missing(document: string, text: string, clause: string): string | undefined {
///   return text.includes(clause) ? undefined : `${document} states ${clause}`;
/// }
/// ```
fn missing(
    document: &str,
    text: &str,
    clause: &str,
) -> Option<String> {
    if text.contains(clause) {
        return None;
    }
    return Some(format!("`{document}` states `{clause}`"));
}

/// What:
/// The two shipped documents state the scope of the rule,
/// what the other three resolvers do,
/// the exception,
/// the floating rule,
/// the pin and the veto,
/// and neither holds a wording that names no resolver or promises the pin's rows go.
/// Why:
/// The two texts are what a person reads before installing on a `musl` machine,
/// and the exception is the one fact that decides whether that install places a program which starts;
/// the promise that every pre-rule row goes is false,
/// so it may stand in neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findings = []
/// for (const [document, text] of [['README.md', readme], ['doc/what-a-platform...', record]]) {
///   for (const clause of [THE_SCOPED_RULE, THE_OTHER_RESOLVERS, THE_VETO_OPEN, THE_EXCEPTION, THE_FLOATING_RULE, THE_PIN])
///     findings.push(...[missing(document, text, clause)].filter(Boolean))
///   for (const promise of THE_DROPPED_PROMISE)
///     if (text.includes(promise)) findings.push(`${document} still promises \`${promise}\``)
///   if (text.includes(THE_UNSCOPED_RULE)) findings.push(`${document} still says \`${THE_UNSCOPED_RULE}\``)
/// }
/// expect(findings).toEqual([])
/// ```
#[test]
fn the_readme_and_the_record_page_state_the_scope_of_the_rule_and_the_exception_for_a_pin() {
    // What:
    // the README the crate ships and the record page beside it,
    // compiled into this test binary so the control reads the files themselves.
    // Why:
    // A sentence copied into a control proves nothing about the documents a person opens,
    // and the two texts are what drifted apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readme = readFileSync('../README.md', 'utf8'); const record = readFileSync('../doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md', 'utf8');
    // ```
    let readme: &str = include_str!("../README.md");
    let record: &str =
        include_str!("../doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md");
    // What: each document with the name a failure prints, so both are read by one loop.
    // Why: The exception is the same fact in both texts, and a loop is what keeps the two checks identical.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const documents: [string, string][] = [['README.md', readme], ['doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md', record]]
    // ```
    let documents: [(&str, &str); 2] = [
        ("README.md", readme),
        (
            "doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md",
            record,
        ),
    ];
    // What: the list of failures, one line per document and clause, so one run reports every one.
    // Why: Two texts can lose two different clauses, and stopping at the first would hide the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: string[] = []
    // ```
    let mut findings: Vec<String> = Vec::new();
    for (document, text) in documents {
        // What: each clause the two documents have to state, checked by the same helper.
        // Why: One loop over both documents keeps the two texts from drifting apart on the scope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const clause of [THE_SCOPED_RULE, THE_OTHER_RESOLVERS, THE_VETO_OPEN, THE_EXCEPTION, THE_FLOATING_RULE, THE_PIN]) findings.push(...[missing(document, text, clause)].filter(Boolean))
        // ```
        for clause in [
            THE_SCOPED_RULE,
            THE_OTHER_RESOLVERS,
            THE_VETO_OPEN,
            THE_EXCEPTION,
            THE_FLOATING_RULE,
            THE_PIN,
        ] {
            // What: the line the helper prints for a clause this document does not carry.
            // Why: An `Option` here is how the helper says "stated" or "missing".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const finding = missing(document, text, clause); if (finding) findings.push(finding)
            // ```
            if let Some(finding) = missing(document, text, clause) {
                findings.push(finding);
            }
        }
        // What: the promise wordings, which may stand in neither document.
        // Why: Each one is false for the pin, so a text that puts one back makes a `musl` install that cannot start look settled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const promise of THE_DROPPED_PROMISE) if (text.includes(promise)) findings.push(`${document} still promises \`${promise}\``)
        // ```
        for promise in THE_DROPPED_PROMISE {
            if text.contains(promise) {
                // What: the line this document is reported with when it still promises the pin's rows go.
                // Why: The message names the document, so a red run says which file to edit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // findings.push(`${document} still promises \`${promise}\`, which is false for a pin`)
                // ```
                findings.push(format!(
                    "`{document}` still promises `{promise}`, which is false for a pin"
                ));
            }
        }
        // What: the wording that names no resolver, which may stand in neither document.
        // Why: It reads as every resolver's rule, and the three resolvers that write all four Linux rows do not apply the guard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (text.includes(THE_UNSCOPED_RULE)) findings.push(`${document} still says \`${THE_UNSCOPED_RULE}\``)
        // ```
        if text.contains(THE_UNSCOPED_RULE) {
            // What: the line this document is reported with when the rule names no resolver again.
            // Why: The message carries the clause and the document, so the red run says what to scope.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // findings.push(`${document} still says \`${THE_UNSCOPED_RULE}\`, which names no resolver`)
            // ```
            findings.push(format!(
                "`{document}` still says `{THE_UNSCOPED_RULE}`, which names no resolver"
            ));
        }
    }
    // What: the README's live-`update` claim is limited, and its old wording is gone.
    // Why: The claim covers the tools a run did check, so a reader has to be told which ones,
    //  and the old wording is the sentence that claimed it for every request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readme).toContain(THE_LIVE_UPDATE_CLAIM_IN_THE_README); expect(readme).not.toContain(THE_OLD_LIVE_UPDATE_CLAIM)
    // ```
    if let Some(finding) = missing("README.md", readme, THE_LIVE_UPDATE_CLAIM_IN_THE_README) {
        findings.push(finding);
    }
    if readme.contains(THE_OLD_LIVE_UPDATE_CLAIM) {
        findings.push(format!(
            "`README.md` still says `{THE_OLD_LIVE_UPDATE_CLAIM}` over every request in the list"
        ));
    }
    // What: `assert!` stops the test with every line that failed, and passes when the list is empty.
    // Why: A reader of the red run needs the document and the clause in one message, not one failure per run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(findings).toEqual([])
    // ```
    assert!(
        findings.is_empty(),
        "the two documents do not state the same `musl` account:\n{}",
        findings.join("\n")
    );
}
