//! What:
//!     The sentences a run prints when a connection gave up or broke off.
//! Why:
//!     Each sentence tells a person whether the command may have started,
//!     whether it may still run in the guest,
//!     and what the transport said.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // connection-gave-up.ts: the four gave-up and broke-off sentences
//! ```

/// What:
///     Builds the sentence naming a connection that gave up before any record
///     reached the caller.
/// Why:
///     The guest runner never answered,
///     so the command probably did not
///     start,
///     though it may still run in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noRecordSentence({ fullName, giveUpMs, sshWords }): string
/// ```
pub fn no_record_sentence(
    full_name: &str,
    give_up_ms: f64,
    ssh_words: &str,
) -> String {
    // What: SSH's own words when it wrote any, prefixed with its label.
    // Why: an empty answer adds nothing to the sentence.
    let said = if ssh_words.is_empty() {
        String::new()
    } else {
        format!("; SSH said: {ssh_words}")
    };
    return format!(
        "mvm: no connection to {full_name} carried a record for {give_up_ms}ms{said}; the guest runner never answered, so the command probably did not start, though if the guest runner did begin it may still be running there"
    );
}

/// What:
///     Builds the sentence naming a connection that gave up after the command
///     had already started in the guest.
/// Why:
///     The command may still be running in the guest,
///     so the person must not
///     assume it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionLostSentence({ fullName, giveUpMs, sshWords }): string
/// ```
pub fn connection_lost_sentence(
    full_name: &str,
    give_up_ms: f64,
    ssh_words: &str,
) -> String {
    // What: SSH's own words when it wrote any, prefixed with its label.
    // Why: an empty answer adds nothing to the sentence.
    let said = if ssh_words.is_empty() {
        String::new()
    } else {
        format!("; SSH said: {ssh_words}")
    };
    return format!(
        "mvm: no record came from {full_name} for {give_up_ms}ms after the command started{said}; the command may still be running in the guest"
    );
}

/// What:
///     Builds the sentence naming a connection that broke off while its machine
///     still ran,
///     for a provider that does not reconnect.
/// Why:
///     The run cannot read the command's output or status,
///     yet the command may
///     still run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionBrokeWhileRunningSentence({ fullName }): string
/// ```
pub fn connection_broke_while_running_sentence(full_name: &str) -> String {
    return format!(
        "mvm: the connection to {full_name} broke off while its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest"
    );
}

/// What:
///     Builds the sentence naming a connection that broke off when the provider
///     could not be asked whether its machine still runs.
/// Why:
///     The provider's own word says who could not be asked,
///     which the provider
///     side hands in so this crate names no provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionBrokeAmazonUnansweredSentence({ fullName }): string
/// ```
pub fn connection_broke_unanswered_sentence(
    full_name: &str,
    provider_word: &str,
) -> String {
    return format!(
        "mvm: the connection to {full_name} broke off and {provider_word} could not be asked whether its machine still runs, so the run cannot read the command's output or exit status any more; the command may still be running in the guest"
    );
}
