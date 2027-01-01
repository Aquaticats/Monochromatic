//! What:
//!     The plain lines a `run-commit` prints at its start about what it starts
//!     from and at its end about what it kept,
//!     or why it kept nothing.
//! Why:
//!     A person reads whether the next run starts from a prepared machine and
//!     why a template was or was not kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-kept-template-line.ts: runCommitStartLine and runCommitEndLine
//! ```

/// What:
///     What one run knows about the template it saved or did not save.
/// Why:
///     The end line says what was kept or why nothing was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitTemplateState = { saved: boolean; noKeepReason?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RunCommitTemplateState {
    /// Whether this run saved a template.
    pub saved: bool,
    /// Why this run kept nothing,
    /// when it knows a reason of its own.
    pub no_keep_reason: Option<String>,
}

/// What:
///     The words a provider side hands in for the two kept lines.
/// Why:
///     This crate knows no provider,
///     so the backend word,
///     the lifetime of its
///     kept template and its reason for keeping none come as arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptTemplateWords = { providerKind: string; keptTemplateLifetime?: string; noKeptTemplateReason?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KeptTemplateWords<'a> {
    /// Provider word the run names.
    pub provider_kind: &'a str,
    /// Plain words saying how long a kept template stands,
    /// for this template
    /// name,
    /// when the provider keeps one.
    pub kept_template_lifetime: Option<&'a str>,
    /// Why this provider keeps no template for a name,
    /// when it keeps none.
    pub no_kept_template_reason: Option<&'a str>,
}

/// What:
///     The line one run prints when its machine starts.
/// Why:
///     It says whether the machine starts from a prepared machine kept by an
///     earlier run,
///     or from nothing and why none stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitStartLine({ port, templateName, templatePresent }): string
/// ```
pub fn run_commit_start_line(
    words: &KeptTemplateWords<'_>,
    template_name: &str,
    template_present: bool,
) -> String {
    let provider_kind = words.provider_kind;
    if template_present {
        // What: the lifetime word, or the default remove command when none came.
        // Why: a person needs to know when the template goes or how to remove it.
        let lifetime = words.kept_template_lifetime.map_or_else(
            || {
                return format!(
                    "it stays until you remove it with `mvm --backend {provider_kind} remove-template {template_name}`"
                );
            },
            |held| return String::from(held),
        );
        return format!(
            "mvm: starts from the prepared machine kept for {template_name} on the {provider_kind} provider; {lifetime}"
        );
    }
    // What: why no template stands, with a plain default when the provider gave none.
    // Why: a person reads why this run starts from nothing.
    let reason = words
        .no_kept_template_reason
        .unwrap_or("no template for this name is kept there yet");
    return format!(
        "mvm: starts from nothing on the {provider_kind} provider, because {reason}"
    );
}

/// What:
///     The line one run prints when its machine is gone.
/// Why:
///     It says what was kept for the next run and until when,
///     or nothing kept
///     and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitEndLine({ port, templateName, templateState }): string
/// ```
pub fn run_commit_end_line(
    words: &KeptTemplateWords<'_>,
    template_name: &str,
    template_state: &RunCommitTemplateState,
) -> String {
    let provider_kind = words.provider_kind;
    if template_state.saved {
        // What: the lifetime word, or the default remove command when none came.
        // Why: a person needs to know when the kept template goes or how to remove it.
        let lifetime = words.kept_template_lifetime.map_or_else(
            || {
                return format!(
                    "it stays until you remove it with `mvm --backend {provider_kind} remove-template {template_name}`"
                );
            },
            |held| return String::from(held),
        );
        return format!(
            "mvm: kept the template {template_name} on the {provider_kind} provider for the next run of this name; it holds the machine as this command left it, and the next run resets the checkout to the pushed commit; {lifetime}"
        );
    }
    // What: why nothing was kept: this run's reason, else the provider's, else
    // the default for a run that ended before saving.
    // Why: a person reads why the next run starts from nothing.
    let reason = template_state
        .no_keep_reason
        .as_deref()
        .or(words.no_kept_template_reason)
        .unwrap_or("the run ended before it could save a template");
    return format!(
        "mvm: kept nothing from this run on the {provider_kind} provider, because {reason}"
    );
}
