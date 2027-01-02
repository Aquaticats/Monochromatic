//! What:
//!     The sentence a one-shot run prints when its destroy did not confirm
//!     that the machine it made is gone.
//! Why:
//!     A rented machine that stands still bills,
//!     and the sentence names the
//!     machine,
//!     the command that lists machines and the command that ends it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // machine-may-still-stand.ts: machineMayStillStandSentence
//! ```

/// What:
///     The sentence a one-shot run prints on standard error when its destroy
///     could not confirm the machine gone.
/// Why:
///     It names the label as the provider knows it,
///     the listing command and the
///     destroy command,
///     because those are the three things a person needs.
///     The prefix the label carries and the backend word come in as arguments
///     so this crate names no provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineMayStillStandSentence({ kind, name }): string
/// ```
pub fn machine_may_still_stand_sentence(
    provider_kind: &str,
    name: &str,
    machine_prefix: &str,
) -> String {
    // What: the machine's label as the provider knows it.
    // Why: a person matches the label against the backend's listing.
    let label = format!("{machine_prefix}{name}");
    return format!(
        "mvm: the destroy of {label} did not confirm it gone, so the machine may still stand, and still bill if it was rented; run `mvm --backend {provider_kind} list` to see the machines this backend holds, and `mvm --backend {provider_kind} destroy {name}` to end it"
    );
}
